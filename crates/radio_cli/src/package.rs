use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use radio_core::catalog::{self, Clip, Scope};
use radio_core::model::Kind;
use radio_core::render_cache::RenderCacheIndex;
use radio_core::validate::validate;

use crate::app::{Result, has_errors, report_diagnostics, timestamp, write_json};
use crate::input;

#[derive(clap::Args)]
pub(crate) struct Options {
    #[arg(long)]
    out: PathBuf,
    /// Include non-low-confidence drafts in a demo bundle.
    #[arg(long)]
    include_drafts: bool,
    /// Limit the bundle to this station. Repeat to select multiple stations.
    #[arg(long)]
    station: Vec<String>,
    /// Limit song segments to a manifest file or a playlist folder name in library/.
    #[arg(long)]
    tracks_from: Option<PathBuf>,
    /// Restrict the manifest supplied in --tracks-from to this playlist.
    #[arg(long, requires = "tracks_from")]
    playlist: Option<String>,
    /// Include only ID and digest pairs that passed this QC report.
    #[arg(long)]
    qc_report: Option<PathBuf>,
    /// Omit news from a bundle of station and song segments.
    #[arg(long)]
    exclude_news: bool,
    #[arg(long, default_value = "content")]
    content: PathBuf,
    #[arg(long, default_value = "out/cache")]
    cache: PathBuf,
}

pub(crate) fn run(options: &Options, json: bool) -> Result<u8> {
    let (content, mut diagnostics) = input::read_content(&options.content)?;
    diagnostics.extend(validate(&content));
    let mut manifest_path = Path::new("library");
    let mut playlist = options.playlist.as_deref();
    if let Some(filter) = &options.tracks_from {
        if filter.is_file()
            || filter
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        {
            manifest_path = filter;
        } else {
            if playlist.is_some() {
                return Err("--playlist requires a manifest file in --tracks-from".into());
            }
            playlist = Some(
                filter
                    .file_name()
                    .and_then(|name| name.to_str())
                    .ok_or("expected a playlist folder name")?,
            );
        }
    }
    let mut tracks = Vec::new();
    if options.tracks_from.is_some() || manifest_path.try_exists()? {
        let (manifests, library_diagnostics) = input::read_manifests(manifest_path)?;
        diagnostics.extend(library_diagnostics);
        tracks.extend(manifests.into_iter().flat_map(|manifest| manifest.tracks));
    }
    if has_errors(&diagnostics) {
        return report_diagnostics(&mut diagnostics, json, None);
    }
    for station in &options.station {
        if !content
            .stations
            .iter()
            .any(|source| source.data.id == *station)
        {
            return Err(format!("unknown station {station}").into());
        }
    }

    let selection = catalog::select(
        &content,
        &tracks,
        Scope {
            stations: &options.station,
            include_drafts: options.include_drafts,
            restrict_tracks: options.tracks_from.is_some(),
            playlist,
        },
    );

    let index_path = options.cache.join("index.json");
    let index: RenderCacheIndex = match fs::read(&index_path) {
        Ok(data) => serde_json::from_slice(&data)
            .map_err(|error| format!("{}: {error}", index_path.display()))?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
        Err(error) => return Err(format!("{}: {error}", index_path.display()).into()),
    };
    let qc_passed = options
        .qc_report
        .as_ref()
        .map(|path| {
            #[derive(serde::Deserialize)]
            struct Report {
                clips: Vec<Checked>,
            }

            #[derive(serde::Deserialize)]
            struct Checked {
                id: String,
                sha256: String,
                reasons: Vec<String>,
            }

            let report: Report = serde_json::from_slice(&fs::read(path)?)?;
            Ok::<BTreeMap<_, _>, Box<dyn std::error::Error>>(
                report
                    .clips
                    .into_iter()
                    .filter(|clip| clip.reasons.is_empty())
                    .map(|clip| (clip.id, clip.sha256))
                    .collect(),
            )
        })
        .transpose()?;
    let clip_dir = options.out.join("clips");
    fs::create_dir_all(&clip_dir)?;
    let mut missing = Vec::new();
    let mut clips = BTreeMap::new();
    let mut written = BTreeSet::new();
    let mut clip_bytes = 0;
    for segment in selection.segments() {
        if options.exclude_news && segment.kind == Kind::News {
            continue;
        }
        let Some(entry) = index.get(&segment.id) else {
            missing.push(segment.id.as_str());
            continue;
        };
        if qc_passed
            .as_ref()
            .is_some_and(|passed| passed.get(&segment.id) != Some(&entry.sha256))
        {
            missing.push(segment.id.as_str());
            continue;
        }
        let path = entry
            .clip_file(&options.cache)
            .ok_or_else(|| format!("{}: invalid cache clip path", segment.id))?;
        let audio = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                missing.push(segment.id.as_str());
                continue;
            }
            Err(error) => return Err(format!("{}: {error}", path.display()).into()),
        };
        let digest = entry.verify_clip(&audio).ok_or_else(|| {
            format!(
                "{}: invalid clip size, SHA-256 or duration in the cache index",
                path.display()
            )
        })?;
        let hash = format!("sha256:{digest}");
        if written.insert(digest.clone()) {
            clip_bytes += entry.bytes;
            let path = clip_dir.join(format!("{digest}.ogg"));
            if !fs::read(&path).is_ok_and(|bytes| bytes == audio) {
                let mut temp = tempfile::NamedTempFile::new_in(&clip_dir)?;
                temp.write_all(&audio)?;
                temp.as_file().sync_all()?;
                temp.persist(path)?;
            }
        }
        clips.insert(
            segment.id.clone(),
            Clip {
                hash,
                bytes: entry.bytes,
                duration_ms: entry.duration_ms,
            },
        );
    }
    missing.sort_unstable();

    let generated_at = timestamp()?;
    let catalog = catalog::build(generated_at.clone(), generated_at, selection, &clips);
    let output = options.out.join("catalog.json");
    write_json(&output, &catalog)?;
    if qc_passed.is_some() {
        for file in fs::read_dir(&clip_dir)? {
            let file = file?;
            let name = file.file_name();
            if let Some(digest) = name.to_str().and_then(|name| name.strip_suffix(".ogg"))
                && digest.len() == 64
                && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
                && !written.contains(digest)
                && file.file_type()?.is_file()
            {
                fs::remove_file(file.path())?;
            }
        }
    }
    let bundle_bytes = clip_bytes + fs::metadata(&output)?.len();

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "ok": true,
                "catalog": output,
                "segments": catalog.segments.len(),
                "clips": written.len(),
                "bundle_bytes": bundle_bytes,
                "missing_clips": missing,
                "diagnostics": diagnostics,
            }))?
        );
    } else {
        println!(
            "Wrote {} segments and {} clips to {}",
            catalog.segments.len(),
            written.len(),
            options.out.display()
        );
        for id in missing {
            eprintln!("warning: {id} has no rendered clip");
        }
    }
    Ok(0)
}
