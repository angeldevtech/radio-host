use std::collections::BTreeMap;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use radio_core::model::{Kind, Segment};
use serde::{Deserialize, Serialize};

use crate::{ClipReport, Result, cache::publish};

#[derive(Deserialize, Serialize)]
struct Failure {
    id: String,
    station: String,
    kind: Kind,
    reason: String,
    attempts: usize,
    text_excerpt: String,
}

pub(crate) struct Ledger {
    path: PathBuf,
    failures: BTreeMap<String, Failure>,
}

impl Ledger {
    pub fn open(cache: &Path) -> Result<Self> {
        let path = cache.parent().unwrap_or(cache).join("render-failures.json");
        let failures = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<Vec<Failure>>(&bytes)?
                .into_iter()
                .map(|failure| (failure.id.clone(), failure))
                .collect(),
            Err(error) if error.kind() == ErrorKind::NotFound => BTreeMap::new(),
            Err(error) => return Err(error.into()),
        };
        Ok(Self { path, failures })
    }

    pub fn contains(&self, id: &str) -> bool {
        self.failures.contains_key(id)
    }

    pub fn attempts_for(&self, id: &str) -> usize {
        self.failures.get(id).map_or(0, |failure| failure.attempts)
    }

    pub fn record(&mut self, segment: &Segment, report: &ClipReport) -> Result<()> {
        let text = segment.text.clone().unwrap_or_else(|| {
            segment
                .turns
                .iter()
                .flatten()
                .map(|turn| turn.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        });
        self.failures.insert(
            segment.id.clone(),
            Failure {
                id: segment.id.clone(),
                station: segment.station.clone(),
                kind: segment.kind,
                reason: report.notes.join("; "),
                attempts: self.attempts_for(&segment.id) + report.attempts,
                text_excerpt: text.chars().take(160).collect(),
            },
        );
        self.save()
    }

    pub fn clear(&mut self, id: &str) -> Result<()> {
        if self.failures.remove(id).is_some() {
            self.save()?;
        }
        Ok(())
    }

    fn save(&self) -> Result<()> {
        let mut temp = tempfile::NamedTempFile::new_in(
            self.path
                .parent()
                .filter(|path| !path.as_os_str().is_empty())
                .unwrap_or(Path::new(".")),
        )?;
        serde_json::to_writer_pretty(
            temp.as_file_mut(),
            &self.failures.values().collect::<Vec<_>>(),
        )?;
        writeln!(temp)?;
        publish(temp, &self.path)
    }
}
