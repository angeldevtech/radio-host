use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use radio_core::approval::{self, Filters, Outcome};
use radio_core::model::{Kind, Segment, Status};
use radio_core::validate::validate;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::app::{Result, has_errors, report_diagnostics, stage_write};
use crate::content_edit::{self, Batch};
use crate::input;

#[derive(clap::Args)]
pub(crate) struct Options {
    #[arg(long, default_value = "content")]
    content: PathBuf,
    /// Select a station. Repeat to include more stations.
    #[arg(long, value_parser = nonempty)]
    station: Vec<String>,
    /// Select a segment kind. Repeat to include more kinds.
    #[arg(long, value_parser = parse_kind)]
    kind: Vec<Kind>,
    /// Limit selection to songs or generic files. All also includes news.
    #[arg(long, value_enum, default_value = "all")]
    scope: Scope,
    /// Include only IDs listed in this file, one per line.
    #[arg(long)]
    ids_file: Option<PathBuf>,
    /// Exclude IDs listed in this file, one per line.
    #[arg(long)]
    exclude_ids_file: Option<PathBuf>,
    /// Match the start of the segment's created_by field.
    #[arg(long, value_parser = nonempty)]
    created_by: Option<String>,
    /// Allow approval of every draft when no filter narrows the selection.
    #[arg(long)]
    all: bool,
    /// Report changes without writing them.
    #[arg(long)]
    dry_run: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum Scope {
    Songs,
    Generic,
    All,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
enum Group {
    Songs,
    Generic,
    News,
}

#[derive(Default, Serialize)]
struct Report {
    dry_run: bool,
    approved: usize,
    by_station: BTreeMap<String, usize>,
    by_kind: BTreeMap<Kind, usize>,
    by_scope: BTreeMap<Group, usize>,
    skipped_ids: BTreeSet<String>,
}

fn nonempty(value: &str) -> std::result::Result<String, &'static str> {
    if value.trim().is_empty() {
        return Err("expected a nonempty value");
    }
    Ok(value.to_owned())
}

fn parse_kind(value: &str) -> std::result::Result<Kind, serde_json::Error> {
    serde_json::from_value(serde_json::Value::String(value.to_owned()))
}

fn read_ids(path: &Path) -> Result<BTreeSet<String>> {
    let data = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(data
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}

pub(crate) fn run(options: Options, json: bool) -> Result<u8> {
    let filters = Filters {
        stations: options.station,
        kinds: options.kind,
        ids: options.ids_file.as_deref().map(read_ids).transpose()?,
        exclude_ids: options
            .exclude_ids_file
            .as_deref()
            .map(read_ids)
            .transpose()?
            .unwrap_or_default(),
        created_by: options.created_by,
    };
    if !options.all
        && options.scope == Scope::All
        && filters.stations.is_empty()
        && filters.kinds.is_empty()
        && filters.ids.is_none()
        && filters.exclude_ids.is_empty()
        && filters.created_by.is_none()
    {
        return Err("approve requires a selection filter or explicit --all".into());
    }

    let root = options.content.canonicalize()?;
    let _lock = (!options.dry_run)
        .then(|| content_edit::lock(&root))
        .transpose()?;
    let (mut content, mut diagnostics) = input::read_content(&root)?;
    let mut report = Report {
        dry_run: options.dry_run,
        ..Report::default()
    };
    let mut changed = BTreeMap::new();
    if options.scope != Scope::Generic {
        for source in &mut content.songs {
            let ids = select(
                &mut source.data.segments,
                Group::Songs,
                &filters,
                &mut report,
            );
            if !ids.is_empty() {
                changed.insert(PathBuf::from(&source.file), (Group::Songs, ids));
            }
        }
    }
    if options.scope != Scope::Songs {
        for source in &mut content.standalone {
            let group = if content.generic_files.contains(&source.file) {
                Group::Generic
            } else if options.scope == Scope::All {
                Group::News
            } else {
                continue;
            };
            let ids = select(&mut source.data, group, &filters, &mut report);
            if !ids.is_empty() {
                changed.insert(PathBuf::from(&source.file), (group, ids));
            }
        }
    }
    diagnostics.extend(validate(&content));
    if has_errors(&diagnostics) && !options.dry_run {
        return report_diagnostics(&mut diagnostics, json, None);
    }
    if !options.dry_run {
        let mut batch = Batch::new();
        for (path, (group, ids)) in &changed {
            let updated = update_file(path, *group, ids)?;
            batch.stage(path, updated)?;
        }
        batch.persist()?;
    }
    let valid = !has_errors(&diagnostics);
    if json {
        let mut output = serde_json::to_value(&report)?;
        output["ok"] = valid.into();
        if !valid {
            output["diagnostics"] = serde_json::to_value(&diagnostics)?;
        }
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        let action = if options.dry_run {
            "Would approve"
        } else {
            "Approved"
        };
        println!("{action} {} draft(s)", report.approved);
        for id in report.skipped_ids {
            println!("Skipped {id} (low confidence)");
        }
        if !valid {
            return report_diagnostics(&mut diagnostics, false, None);
        }
    }
    Ok(u8::from(!valid))
}

fn select(
    segments: &mut [Segment],
    group: Group,
    filters: &Filters,
    report: &mut Report,
) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for segment in segments {
        match approval::approve(segment, filters) {
            Outcome::Unselected => {}
            Outcome::SkippedLowConfidence => {
                report.skipped_ids.insert(segment.id.clone());
            }
            Outcome::Approved => {
                ids.insert(segment.id.clone());
                report.approved += 1;
                *report
                    .by_station
                    .entry(segment.station.clone())
                    .or_default() += 1;
                *report.by_kind.entry(segment.kind).or_default() += 1;
                *report.by_scope.entry(group).or_default() += 1;
            }
        }
    }
    ids
}

#[derive(Deserialize)]
struct RawSegment<'a> {
    id: String,
    #[serde(borrow)]
    status: &'a RawValue,
}

#[derive(Deserialize)]
struct RawSong<'a> {
    #[serde(borrow)]
    segments: Vec<RawSegment<'a>>,
}

fn update_file(
    path: &Path,
    group: Group,
    ids: &BTreeSet<String>,
) -> Result<tempfile::NamedTempFile> {
    let data = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let segments: Vec<RawSegment<'_>> = if group == Group::Songs {
        serde_json::from_str::<RawSong<'_>>(&data)?.segments
    } else {
        serde_json::from_str(&data)?
    };
    let mut spans = Vec::new();
    for segment in segments {
        let status = segment.status.get();
        if ids.contains(&segment.id) && serde_json::from_str::<Status>(status)? == Status::Draft {
            // Borrowed RawValue points into the original JSON, including its quotes.
            let start = status.as_ptr() as usize - data.as_ptr() as usize;
            spans.push(start..start + status.len());
        }
    }
    if spans.len() != ids.len() {
        return Err(format!(
            "{}: draft selection changed during approval",
            path.display()
        )
        .into());
    }
    let approved = serde_json::to_string(&Status::Approved)?;
    stage_write(path, |writer| {
        let mut cursor = 0;
        for span in spans {
            writer.write_all(&data.as_bytes()[cursor..span.start])?;
            writer.write_all(approved.as_bytes())?;
            cursor = span.end;
        }
        writer.write_all(&data.as_bytes()[cursor..])?;
        Ok(())
    })
}
