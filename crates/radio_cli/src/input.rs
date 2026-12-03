use std::{fs, path::Path};

use radio_core::model::{LibraryManifest, Segment, SongFile, SongTrack};
use radio_core::validate::{Content, Diagnostic, Severity, Source, validate_manifest};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::value::RawValue;
use walkdir::WalkDir;

use crate::app::Result;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSong {
    track: SongTrack,
    segments: Vec<Box<RawValue>>,
}

fn parse<T: DeserializeOwned>(
    file: &str,
    data: &[u8],
    segment_id: Option<String>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<T> {
    match serde_json::from_slice(data) {
        Ok(value) => Some(value),
        Err(error) => {
            diagnostics.push(Diagnostic {
                file: file.to_owned(),
                segment_id,
                code: "invalid_schema",
                message: error.to_string(),
                severity: Severity::Error,
            });
            None
        }
    }
}

fn read_segments(
    file: &str,
    raw: Vec<Box<RawValue>>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<Segment> {
    raw.into_iter()
        .filter_map(|item| {
            #[derive(Deserialize)]
            struct Identity {
                id: Option<String>,
            }
            let segment_id = serde_json::from_str::<Identity>(item.get())
                .ok()
                .and_then(|value| value.id);
            parse(file, item.get().as_bytes(), segment_id, diagnostics)
        })
        .collect()
}

pub fn read_content(root: &Path) -> Result<(Content, Vec<Diagnostic>)> {
    if !root.is_dir() {
        return Err(format!("{}: expected a readable content directory", root.display()).into());
    }
    let mut content = Content::default();
    let mut diagnostics = Vec::new();
    for entry in WalkDir::new(root).sort_by_file_name() {
        let entry = entry?;
        let path = entry.path();
        if !entry.file_type().is_file()
            || path.extension().and_then(|ext| ext.to_str()) != Some("json")
        {
            continue;
        }
        let relative = path.strip_prefix(root)?;
        if relative == Path::new("coverage.json") {
            continue;
        }
        let file = path.display().to_string();
        let data = fs::read(path).map_err(|error| format!("{file}: {error}"))?;
        let mut components = relative.iter();
        let directly_in_group = components.clone().count() == 2;
        match components.next().and_then(|part| part.to_str()) {
            Some("identity") if directly_in_group => {
                if let Some(value) = parse(&file, &data, None, &mut diagnostics) {
                    content.identities.push(Source::new(file, value));
                }
            }
            Some("tag-corrections") if directly_in_group => {
                if let Some(value) = parse(&file, &data, None, &mut diagnostics) {
                    content.tag_corrections.push(Source::new(file, value));
                }
            }
            Some("station") if relative == Path::new("station/news-interests.json") => {
                if let Some(value) = parse(&file, &data, None, &mut diagnostics) {
                    content.news_interests.push(Source::new(file, value));
                }
            }
            Some("station") if relative == Path::new("station/baseline-topics.json") => {
                if let Some(value) = parse(&file, &data, None, &mut diagnostics) {
                    content.baseline_topics.push(Source::new(file, value));
                }
            }
            Some("station") if path.file_name().is_some_and(|name| name == "baseline.json") => {
                if let Some(value) = parse::<radio_core::baseline::BaselineConfig>(
                    &file,
                    &data,
                    None,
                    &mut diagnostics,
                ) {
                    let expected = Path::new("station")
                        .join(&value.station)
                        .join("baseline.json");
                    if relative != expected {
                        diagnostics.push(Diagnostic {
                            file: file.clone(),
                            segment_id: None,
                            code: "baseline_path",
                            message: "expected station/<station>/baseline.json".to_owned(),
                            severity: Severity::Error,
                        });
                    }
                    content.baselines.push(Source::new(file, value));
                }
            }
            Some("station") if path.file_name().is_some_and(|name| name == "station.json") => {
                if let Some(value) = parse(&file, &data, None, &mut diagnostics) {
                    content.stations.push(Source::new(file, value));
                }
            }
            Some("personas") => {
                if let Some(value) = parse(&file, &data, None, &mut diagnostics) {
                    content.personas.push(Source::new(file, value));
                }
            }
            Some("songs") => {
                if let Some(RawSong { track, segments }) =
                    parse(&file, &data, None, &mut diagnostics)
                {
                    let segments = read_segments(&file, segments, &mut diagnostics);
                    content
                        .songs
                        .push(Source::new(file, SongFile { track, segments }));
                }
            }
            Some(group @ ("generic" | "news")) => {
                if let Some(raw) = parse(&file, &data, None, &mut diagnostics) {
                    let segments = read_segments(&file, raw, &mut diagnostics);
                    if group == "generic" {
                        let station = components.next().and_then(|part| part.to_str());
                        for segment in &segments {
                            if station != Some(segment.station.as_str()) {
                                diagnostics.push(Diagnostic {
                                    file: file.clone(),
                                    segment_id: Some(segment.id.clone()),
                                    code: "generic_path",
                                    message: "generic segment must be under generic/<station>/"
                                        .to_owned(),
                                    severity: Severity::Error,
                                });
                            }
                        }
                        content.add_generic(Source::new(file, segments));
                    } else {
                        content.standalone.push(Source::new(file, segments));
                    }
                }
            }
            _ => diagnostics.push(Diagnostic {
                file,
                segment_id: None,
                code: "unexpected_content_file",
                message: "JSON file is outside the recognized content tree".to_owned(),
                severity: Severity::Error,
            }),
        }
    }
    Ok((content, diagnostics))
}

pub fn read_manifests(root: &Path) -> Result<(Vec<LibraryManifest>, Vec<Diagnostic>)> {
    if root.is_file() {
        let mut manifests = Vec::new();
        let mut diagnostics = Vec::new();
        read_manifest(root, &mut manifests, &mut diagnostics)?;
        return Ok((manifests, diagnostics));
    }
    if !root.is_dir() {
        return Err(format!("{}: expected a readable library directory", root.display()).into());
    }
    let mut manifests = Vec::new();
    let mut diagnostics = Vec::new();
    for entry in WalkDir::new(root)
        .min_depth(1)
        .max_depth(1)
        .sort_by_file_name()
    {
        let entry = entry?;
        let path = entry.path();
        if !entry.file_type().is_file()
            || path.extension().and_then(|ext| ext.to_str()) != Some("json")
        {
            continue;
        }
        read_manifest(path, &mut manifests, &mut diagnostics)?;
    }
    Ok((manifests, diagnostics))
}

fn read_manifest(
    path: &Path,
    manifests: &mut Vec<LibraryManifest>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<()> {
    let file = path.display().to_string();
    let data = fs::read(path).map_err(|error| format!("{file}: {error}"))?;
    if let Some(manifest) = parse(&file, &data, None, diagnostics) {
        diagnostics.extend(validate_manifest(&manifest, &file));
        manifests.push(manifest);
    }
    Ok(())
}
