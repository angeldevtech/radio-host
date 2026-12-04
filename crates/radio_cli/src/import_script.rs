use std::collections::BTreeSet;
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

use radio_core::model::{Segment, SongFile, SongTrack, Station, Turn};
use radio_core::track_key::track_key;
use radio_core::validate::{Content, Diagnostic, Severity, Source, validate};
use radio_core::writer::{ScriptTrack, TextScript, parse_text_scripts};
use serde_json::{Value, json};
use tempfile::NamedTempFile;

use crate::app::{
    Result, has_errors, new_segment_id, report_diagnostics, stage_json, timestamp, write_json,
};
use crate::{input, writer};

#[derive(clap::Args)]
pub(crate) struct Options {
    /// UTF-8 text or a .json object or array of script objects.
    file: PathBuf,
    #[arg(long, default_value = "content")]
    content: PathBuf,
    /// Station for a JSON or single-script text file.
    #[arg(long)]
    station: Option<String>,
    /// Override docs/review/song-queue.json for numbered track headers.
    #[arg(long)]
    queue: Option<PathBuf>,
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
    let raw = fs::read_to_string(&options.file)
        .map_err(|error| format!("{}: {error}", options.file.display()))?;
    let input = raw.trim_start_matches('\u{feff}').trim();
    if !is_json(&options.file)
        && input
            .lines()
            .next()
            .is_some_and(|line| line.trim() == "---")
    {
        return import_batch(input, &options, &mut content, diagnostics, json_output);
    }
    import_single_destination(
        input,
        &root,
        &options,
        &mut content,
        diagnostics,
        json_output,
    )
}

fn import_single_destination(
    input: &str,
    root: &Path,
    options: &Options,
    content: &mut Content,
    mut diagnostics: Vec<Diagnostic>,
    json_output: bool,
) -> Result<u8> {
    let Some(station_id) = options.station.as_deref() else {
        return Err("plain text without headers and JSON require --station".into());
    };
    let Some(station) = content
        .stations
        .iter()
        .find(|source| source.data.id == station_id)
    else {
        return invalid_input(
            &options.file,
            format!("unknown station {station_id}"),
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
    let created_at = timestamp()?;
    let segments = match parse_scripts(input, options, &station.data, track, &created_at) {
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
            .join(station_id)
            .join(format!("{}.json", ids[0]));
        check_new_file(&path)?;
        content.add_generic(Source::new(path.display().to_string(), segments));
        Destination::Generic(content.standalone.len() - 1)
    };

    diagnostics.extend(validate_import(content, &ids));
    if has_errors(&diagnostics) {
        return report_diagnostics(&mut diagnostics, json_output, None);
    }
    let path = match destination {
        Destination::Song(index) => save(&content.songs[index])?,
        Destination::Generic(index) => save(&content.standalone[index])?,
    };
    report_import(&ids, &[path], &mut diagnostics, json_output)
}

fn import_batch(
    input: &str,
    options: &Options,
    content: &mut Content,
    mut diagnostics: Vec<Diagnostic>,
    json_output: bool,
) -> Result<u8> {
    if options.station.is_some()
        || options.track.is_some()
        || options.title.is_some()
        || options.kind.is_some()
        || options.persona.is_some()
        || options.slot.is_some()
        || options.placement.is_some()
    {
        return Err(
            "header scripts supply their own track, station, kind and speaker fields".into(),
        );
    }
    let scripts = match parse_text_scripts(input) {
        Ok(scripts) => scripts,
        Err(error) => return invalid_input(&options.file, error, json_output),
    };
    let needs_queue = scripts
        .iter()
        .any(|script| matches!(script.track, ScriptTrack::Queue(_)));
    let queue = writer::load_queue(options.queue.as_deref(), needs_queue)?;
    let mut ids = Vec::new();
    let mut changed = BTreeSet::new();
    let created_at = timestamp()?;
    for script in scripts {
        let line = script.line;
        let result = prepare_batch_script(content, &queue, script, options, &created_at);
        let (index, segment) = match result {
            Ok(result) => result,
            Err(error) => {
                return invalid_input(&options.file, format!("line {line}: {error}"), json_output);
            }
        };
        ids.push(segment.id.clone());
        changed.insert(index);
        content.songs[index].data.segments.push(segment);
    }
    diagnostics.extend(validate_import(content, &ids));
    if has_errors(&diagnostics) {
        return report_diagnostics(&mut diagnostics, json_output, None);
    }
    let songs: Vec<_> = changed
        .into_iter()
        .map(|index| &content.songs[index])
        .collect();
    save_batch(&songs)?;
    let paths: Vec<_> = songs.iter().map(|song| song.file.as_str()).collect();
    report_import(&ids, &paths, &mut diagnostics, json_output)
}

fn prepare_batch_script(
    content: &Content,
    queue: &radio_core::writer::SongQueue,
    script: TextScript<'_>,
    options: &Options,
    created_at: &str,
) -> Result<(usize, Segment)> {
    let key = match script.track {
        ScriptTrack::Key(key) => key,
        ScriptTrack::Queue(index) => queue
            .tracks
            .get(index - 1)
            .ok_or_else(|| format!("queue index {index} is out of range"))?
            .track_key
            .as_str(),
    };
    let (index, source) = content
        .songs
        .iter()
        .enumerate()
        .find(|(_, source)| source.data.track.key == key)
        .ok_or_else(|| format!("no song file for {key}"))?;
    let station = content
        .stations
        .iter()
        .find(|source| source.data.id == script.station)
        .ok_or_else(|| format!("unknown station {:?}", script.station))?;
    let fields = script.into_fields(&source.data)?;
    let segment = prepare_script(fields, options, &station.data, Some(key), created_at)?;
    Ok((index, segment))
}

fn validate_import(content: &Content, ids: &[String]) -> Vec<Diagnostic> {
    let mut diagnostics = validate(content);
    for diagnostic in &mut diagnostics {
        // A separate validation run still reports these errors. The importer
        // can append clean drafts while the owner reviews older scripts.
        if diagnostic.code == "vetoed_phrase"
            && diagnostic
                .segment_id
                .as_ref()
                .is_some_and(|id| !ids.contains(id))
        {
            diagnostic.severity = Severity::Warning;
        }
    }
    diagnostics
}

fn report_import(
    ids: &[String],
    paths: &[&str],
    diagnostics: &mut [Diagnostic],
    json_output: bool,
) -> Result<u8> {
    if json_output {
        let mut report =
            json!({ "ok": true, "ids": ids, "paths": paths, "diagnostics": diagnostics });
        if let [path] = paths {
            report["path"] = json!(path);
        }
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        report_diagnostics(diagnostics, false, None)?;
        println!("Imported {} draft(s) into {}", ids.len(), paths.join(", "));
    }
    Ok(0)
}

fn save_batch(songs: &[&Source<SongFile>]) -> Result<()> {
    let mut staged = Vec::new();
    for song in songs {
        let path = Path::new(&song.file);
        let updated = stage_json(path, &song.data)?;
        let mut original = NamedTempFile::new_in(path.parent().ok_or("song file needs a parent")?)?;
        io::copy(&mut File::open(path)?, original.as_file_mut())?;
        original.as_file().sync_all()?;
        staged.push((path, updated, original));
    }
    let mut replaced: Vec<(&Path, NamedTempFile)> = Vec::new();
    for (path, updated, original) in staged {
        if let Err(error) = updated.persist(path) {
            let mut message = format!("{}: {}", path.display(), error.error);
            for (path, original) in replaced.into_iter().rev() {
                if let Err(error) = original.persist(path) {
                    let backup = error
                        .file
                        .keep()
                        .map(|(_, path)| path)
                        .map_err(|error| error.error);
                    message.push_str(&format!(
                        "; could not restore {}: {}",
                        path.display(),
                        error.error
                    ));
                    match backup {
                        Ok(backup) => {
                            message.push_str(&format!(" (original at {})", backup.display()))
                        }
                        Err(error) => {
                            message.push_str(&format!(" (could not keep backup: {error})"))
                        }
                    }
                }
            }
            return Err(message.into());
        }
        replaced.push((path, original));
    }
    Ok(())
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
    station: &Station,
    track: Option<&str>,
    created_at: &str,
) -> Result<Vec<Segment>> {
    let scripts = if is_json(&options.file) {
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
    scripts
        .into_iter()
        .enumerate()
        .map(|(index, script)| {
            prepare_script(script, options, station, track, created_at)
                .map_err(|error| format!("script {}: {error}", index + 1).into())
        })
        .collect()
}

fn is_json(file: &Path) -> bool {
    file.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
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
    station: &Station,
    track: Option<&str>,
    created_at: &str,
) -> Result<Segment> {
    let fields = script.as_object_mut().ok_or("expected a script object")?;
    let script_station = fields.entry("station").or_insert_with(|| json!(station.id));
    if *script_station != station.id {
        return Err("script station must match --station".into());
    }
    let targets = fields.entry("targets").or_insert_with(|| json!({}));
    let targets = targets.as_object_mut().ok_or("expected a targets object")?;
    let tracks = json!(track.into_iter().collect::<Vec<_>>());
    if *targets.entry("tracks").or_insert_with(|| tracks.clone()) != tracks {
        return Err("script tracks must match the destination".into());
    }
    if let Some(slot) = &options.slot {
        targets.entry("slot").or_insert_with(|| json!(slot));
    }
    for (field, default) in [
        ("kind", options.kind.as_deref()),
        ("persona", options.persona.as_deref()),
        ("placement", options.placement.as_deref()),
        ("lang", Some(station.lang.as_str())),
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
