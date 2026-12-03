use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use radio_core::model::{Segment, SongFile, SongTrack, Turn};
use radio_core::track_key::track_key;
use radio_core::validate::{Diagnostic, Severity, Source, validate};
use serde_json::{Value, json};

use crate::app::{Result, has_errors, new_segment_id, report_diagnostics, timestamp, write_json};
use crate::input;

#[derive(clap::Args)]
pub(crate) struct Options {
    /// A UTF-8 script or a .json object or array of script objects.
    file: PathBuf,
    #[arg(long, default_value = "content")]
    content: PathBuf,
    #[arg(long)]
    station: String,
    /// Append to the song with this existing track key.
    #[arg(long)]
    track: Option<String>,
    /// Artist credit, in order. Repeat for more artists.
    #[arg(long, requires = "title", conflicts_with = "track")]
    artist: Vec<String>,
    /// Title for a song to find or create from artist and title.
    #[arg(long, requires = "artist", conflicts_with = "track")]
    title: Option<String>,
    /// Segment kind. Required for plain text.
    #[arg(long)]
    kind: Option<String>,
    /// Speaker for a single-host script.
    #[arg(long)]
    persona: Option<String>,
    /// Generic slot, such as next_up.
    #[arg(long)]
    slot: Option<String>,
    /// Track dialogue placement: intro, outro, or any.
    #[arg(long)]
    placement: Option<String>,
    #[arg(long, default_value = "import")]
    created_by: String,
}

pub(crate) fn run(options: Options, json_output: bool) -> Result<u8> {
    let root = options.content.canonicalize()?;
    let _lock = lock_import(&root)?;
    let (mut content, mut diagnostics) = input::read_content(&root)?;
    if has_errors(&diagnostics) {
        return report_diagnostics(&mut diagnostics, json_output, None);
    }
    let Some(station) = content
        .stations
        .iter()
        .find(|source| source.data.id == options.station)
    else {
        return invalid_input(
            &options.file,
            format!("unknown station {}", options.station),
            json_output,
        );
    };
    let new_track = options.title.as_ref().map(|title| SongTrack {
        key: track_key(&options.artist, title),
        key_metadata: None,
        artists: options.artist.clone(),
        title: title.clone(),
        album: None,
        year: None,
        recording_mbid: None,
    });
    if new_track.as_ref().is_some_and(|track| {
        track.title.trim().is_empty() || track.artists.iter().any(|artist| artist.trim().is_empty())
    }) {
        return invalid_input(
            &options.file,
            "artist and title must be nonblank",
            json_output,
        );
    }
    let track = options
        .track
        .as_deref()
        .or(new_track.as_ref().map(|track| track.key.as_str()));
    let existing = track.and_then(|key| {
        content
            .songs
            .iter()
            .position(|source| source.data.track.key == key)
    });
    if options.track.is_some() && existing.is_none() {
        return invalid_input(
            &options.file,
            "unknown track; supply artist and title to create a song file",
            json_output,
        );
    }
    let input = fs::read_to_string(&options.file)
        .map_err(|error| format!("{}: {error}", options.file.display()))?;
    let created_at = timestamp()?;
    let segments = match parse_scripts(&input, &options, &station.data.lang, track, &created_at) {
        Ok(segments) => segments,
        Err(error) => return invalid_input(&options.file, error, json_output),
    };
    let ids: Vec<_> = segments.iter().map(|segment| segment.id.clone()).collect();
    let destination = if let Some(index) = existing {
        let song = &mut content.songs[index];
        song.data.segments.extend(segments);
        Destination::Song(index)
    } else if let Some(track) = new_track {
        let digest = track
            .key
            .strip_prefix("meta-v1:")
            .expect("track_key generates a meta-v1 key");
        let path = root
            .join("songs")
            .join(&digest[..2])
            .join(format!("{digest}.json"));
        check_new_file(&path)?;
        let song = SongFile { track, segments };
        content
            .songs
            .push(Source::new(path.display().to_string(), song));
        Destination::Song(content.songs.len() - 1)
    } else {
        let path = root
            .join("generic")
            .join(&options.station)
            .join(format!("{}.json", ids[0]));
        check_new_file(&path)?;
        content.add_generic(Source::new(path.display().to_string(), segments));
        Destination::Generic(content.standalone.len() - 1)
    };

    diagnostics.extend(validate(&content));
    if has_errors(&diagnostics) {
        return report_diagnostics(&mut diagnostics, json_output, None);
    }
    let path = match destination {
        Destination::Song(index) => save(&content.songs[index])?,
        Destination::Generic(index) => save(&content.standalone[index])?,
    };
    if json_output {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "ok": true, "ids": ids, "path": path, "diagnostics": diagnostics
            }))?
        );
    } else {
        report_diagnostics(&mut diagnostics, false, None)?;
        println!("Imported {} draft(s) into {}", ids.len(), path);
    }
    Ok(0)
}

enum Destination {
    Song(usize),
    Generic(usize),
}

fn save<T: serde::Serialize>(source: &Source<T>) -> Result<&str> {
    write_json(Path::new(&source.file), &source.data)?;
    Ok(&source.file)
}

fn check_new_file(path: &Path) -> Result<()> {
    if path.try_exists()? {
        return Err(format!("{} already exists", path.display()).into());
    }
    Ok(())
}

// Keep the OS lock through validation and the atomic write so simultaneous
// imports cannot overwrite one another. Closing the file releases the lock.
fn lock_import(root: &Path) -> Result<File> {
    let mut hash = DefaultHasher::new();
    root.hash(&mut hash);
    let lock = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(std::env::temp_dir().join(format!("radio-import-{:016x}.lock", hash.finish())))?;
    lock.try_lock()
        .map_err(|error| format!("{}: import lock: {error}", root.display()))?;
    Ok(lock)
}

fn parse_scripts(
    input: &str,
    options: &Options,
    lang: &str,
    track: Option<&str>,
    created_at: &str,
) -> Result<Vec<Segment>> {
    let input = input.trim_start_matches('\u{feff}').trim();
    let scripts = if options
        .file
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
    {
        match serde_json::from_str(input)? {
            Value::Array(scripts) => scripts,
            script => vec![script],
        }
    } else {
        vec![plain_script(
            input,
            options
                .kind
                .as_deref()
                .ok_or("plain text requires --kind")?,
        )?]
    };
    if scripts.is_empty() {
        return Err("expected at least one script".into());
    }
    let tracks = json!(track.into_iter().collect::<Vec<_>>());
    scripts
        .into_iter()
        .enumerate()
        .map(|(index, script)| {
            prepare_script(script, options, lang, &tracks, created_at)
                .map_err(|error| format!("script {}: {error}", index + 1).into())
        })
        .collect()
}

fn plain_script(input: &str, kind: &str) -> Result<Value> {
    if kind != "dialogue" {
        return Ok(json!({ "text": input }));
    }

    let turns: Vec<Turn> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (persona, text) = line
                .split_once(':')
                .ok_or("each dialogue line must be 'persona: text'")?;
            Ok(Turn {
                persona: persona.trim().to_owned(),
                text: text.trim().to_owned(),
            })
        })
        .collect::<Result<_>>()?;
    Ok(json!({ "turns": turns }))
}

fn prepare_script(
    mut script: Value,
    options: &Options,
    lang: &str,
    tracks: &Value,
    created_at: &str,
) -> Result<Segment> {
    let fields = script.as_object_mut().ok_or("expected a script object")?;
    let station = fields
        .entry("station")
        .or_insert_with(|| json!(options.station));
    if *station != options.station {
        return Err("script station must match --station".into());
    }
    let targets = fields.entry("targets").or_insert_with(|| json!({}));
    let targets = targets.as_object_mut().ok_or("expected a targets object")?;
    if targets.entry("tracks").or_insert_with(|| tracks.clone()) != tracks {
        return Err("script tracks must match the destination".into());
    }
    if let Some(slot) = &options.slot {
        targets.entry("slot").or_insert_with(|| json!(slot));
    }
    for (field, default) in [
        ("kind", options.kind.as_deref()),
        ("persona", options.persona.as_deref()),
        ("placement", options.placement.as_deref()),
        ("lang", Some(lang)),
        ("confidence", Some("medium")),
    ] {
        if let Some(default) = default {
            fields.entry(field).or_insert_with(|| json!(default));
        }
    }
    fields.insert("id".into(), json!(new_segment_id()));
    fields.insert("created_at".into(), json!(created_at));
    fields.insert("created_by".into(), json!(options.created_by));
    fields.insert("status".into(), json!("draft"));
    Ok(serde_json::from_value(script)?)
}

fn invalid_input(file: &Path, error: impl ToString, json_output: bool) -> Result<u8> {
    report_diagnostics(
        &mut [Diagnostic {
            file: file.display().to_string(),
            segment_id: None,
            code: "invalid_script",
            message: error.to_string(),
            severity: Severity::Error,
        }],
        json_output,
        None,
    )
}
