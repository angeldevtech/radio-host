//! Generic station inventory and deterministic authoring assignments.

mod lint;
mod schema;

pub use lint::lint;
pub use schema::{BaselineConfig, FitQuota, Seed, SeedSpec, TopicBank, valid_key, validate};

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::Serialize;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::model::{Kind, Segment, SegmentFits, Status, Targets};
use crate::validate::{Content, Source};

fn is_editorial(pool: &str) -> bool {
    matches!(pool, "bit" | "dialogue")
}

fn kind_and_slot(pool: &str) -> (Kind, Option<String>) {
    match pool {
        "station_id" => (Kind::StationId, None),
        "bit" => (Kind::Bit, None),
        "dialogue" => (Kind::Dialogue, Some(pool.to_owned())),
        slot => (Kind::Generic, Some(slot.to_owned())),
    }
}

fn pool_for(segment: &Segment) -> Option<&str> {
    if !segment.targets.tracks.is_empty() {
        return None;
    }
    match segment.kind {
        Kind::StationId => Some("station_id"),
        Kind::Bit => Some("bit"),
        Kind::Dialogue => Some("dialogue"),
        Kind::Generic => segment
            .targets
            .slot
            .as_deref()
            .filter(|slot| !is_editorial(slot) && *slot != "station_id"),
        _ => None,
    }
}

fn clips<'a>(
    content: &'a Content,
    station: &'a str,
) -> impl Iterator<Item = (&'a str, &'a Segment)> {
    content.generic_sources().flat_map(move |source| {
        source.data.iter().filter_map(move |segment| {
            (segment.station == station && pool_for(segment).is_some())
                .then_some((source.file.as_str(), segment))
        })
    })
}

fn active(segment: &Segment, now: OffsetDateTime) -> bool {
    matches!(segment.status, Status::Draft | Status::Approved)
        && segment.expires_at.as_deref().is_none_or(|expires_at| {
            OffsetDateTime::parse(expires_at, &Rfc3339).is_ok_and(|date| date > now)
        })
}

fn tag<'a>(segment: &'a Segment, prefix: &str) -> Option<&'a str> {
    segment.tags.iter().find_map(|tag| tag.strip_prefix(prefix))
}

#[derive(Debug, Serialize)]
pub struct Progress {
    pub target: u32,
    pub draft: u32,
    pub approved: u32,
    pub missing: u32,
    pub approval_gap: u32,
}

impl Progress {
    fn new(target: u32) -> Self {
        Self {
            target,
            draft: 0,
            approved: 0,
            missing: target,
            approval_gap: target,
        }
    }

    fn add(&mut self, approved: bool) {
        self.approved += u32::from(approved);
        self.draft += u32::from(!approved);
        self.missing = self.missing.saturating_sub(1);
        self.approval_gap = self.target.saturating_sub(self.approved);
    }

    pub fn written(&self) -> u32 {
        self.approved + self.draft
    }
}

fn progress_map(targets: &BTreeMap<String, u32>) -> BTreeMap<String, Progress> {
    targets
        .iter()
        .map(|(key, &target)| (key.clone(), Progress::new(target)))
        .collect()
}

#[derive(Debug, Serialize)]
pub struct FitProgress {
    pub bucket: String,
    #[serde(skip)]
    pub quota: FitQuota,
    #[serde(flatten)]
    pub progress: Progress,
}

#[derive(Debug, Serialize)]
pub struct StatusReport {
    pub station: String,
    pub kinds: BTreeMap<Kind, Progress>,
    pub pools: BTreeMap<String, Progress>,
    pub formats: BTreeMap<String, BTreeMap<String, Progress>>,
    pub topics: BTreeMap<String, Progress>,
    pub fits: Vec<FitProgress>,
    pub unbudgeted_pools: BTreeMap<String, u32>,
    pub unbudgeted_fits: u32,
    pub unclassified_editorial: u32,
    pub available_seeds: BTreeMap<String, usize>,
    pub writing_complete: bool,
    pub approval_complete: bool,
}

fn inventory(
    config: &BaselineConfig,
    bank: &TopicBank,
    content: &Content,
    now: OffsetDateTime,
) -> (StatusReport, BTreeSet<String>) {
    let mut report = StatusReport {
        station: config.station.clone(),
        kinds: BTreeMap::new(),
        pools: progress_map(&config.pools),
        formats: config
            .formats
            .iter()
            .map(|(key, targets)| (key.clone(), progress_map(targets)))
            .collect(),
        topics: progress_map(&config.topics),
        fits: config
            .fits
            .iter()
            .copied()
            .map(|quota| FitProgress {
                bucket: quota.bucket(),
                quota,
                progress: Progress::new(quota.target),
            })
            .collect(),
        unbudgeted_pools: BTreeMap::new(),
        unbudgeted_fits: 0,
        unclassified_editorial: 0,
        available_seeds: BTreeMap::new(),
        writing_complete: false,
        approval_complete: false,
    };
    for (pool, &target) in &config.pools {
        let kind = kind_and_slot(pool).0;
        let targets = report.kinds.entry(kind).or_insert_with(|| Progress::new(0));
        targets.target += target;
        targets.missing += target;
        targets.approval_gap += target;
    }
    let mut used = BTreeSet::new();
    for (_, segment) in clips(content, &config.station) {
        if let Some(id) = tag(segment, "seed:") {
            used.insert(id.to_owned());
        }
        if !segment.is_renderable(true) || !active(segment, now) {
            continue;
        }
        let pool = pool_for(segment).expect("baseline clip has a pool");
        let Some(progress) = report.pools.get_mut(pool) else {
            *report.unbudgeted_pools.entry(pool.to_owned()).or_default() += 1;
            continue;
        };
        let approved = segment.is_approved();
        progress.add(approved);
        report
            .kinds
            .get_mut(&segment.kind)
            .expect("budgeted kind")
            .add(approved);
        if let Some(row) = report
            .fits
            .iter_mut()
            .find(|row| row.quota.matches(segment.fits.as_ref()))
        {
            row.progress.add(approved);
        } else {
            report.unbudgeted_fits += 1;
        }
        if let Some(formats) = report.formats.get_mut(pool) {
            let format = tag(segment, "format:").and_then(|key| formats.get_mut(key));
            let topic = tag(segment, "topic:").and_then(|key| report.topics.get_mut(key));
            if let (Some(format), Some(topic)) = (format, topic) {
                format.add(approved);
                topic.add(approved);
            } else {
                report.unclassified_editorial += 1;
            }
        }
    }
    report.available_seeds = config
        .topics
        .keys()
        .map(|key| {
            let remaining = bank
                .seed_ids(key, &config.station, Some(now))
                .filter(|id| !used.contains(id))
                .count();
            (key.clone(), remaining)
        })
        .collect();
    let rows = || {
        report
            .pools
            .values()
            .chain(report.formats.values().flat_map(BTreeMap::values))
            .chain(report.topics.values())
            .chain(report.fits.iter().map(|row| &row.progress))
    };
    report.writing_complete = rows().all(|row| row.missing == 0);
    report.approval_complete = rows().all(|row| row.approval_gap == 0);
    (report, used)
}

pub fn status(
    config: &BaselineConfig,
    bank: &TopicBank,
    content: &Content,
    now: OffsetDateTime,
) -> StatusReport {
    inventory(config, bank, content, now).0
}

#[derive(Serialize)]
pub struct Chunk {
    pub station: String,
    pub lang: String,
    pub chunk: String,
    pub hosts: [String; 3],
    pub deny_topics: Vec<String>,
    pub blocked_topics: BTreeMap<String, u32>,
    pub blocked_editorial: bool,
    pub items: Vec<Assignment>,
}

#[derive(Serialize)]
pub struct Assignment {
    pub pool: String,
    pub kind: Kind,
    pub targets: Targets,
    pub hosts: Vec<String>,
    pub fits: Option<SegmentFits>,
    pub topic: Option<Topic>,
    pub tags: Vec<String>,
    pub flavor: String,
}

#[derive(Serialize)]
pub struct Topic {
    pub category: String,
    pub seed_id: String,
    pub premise: String,
    pub angle: String,
    /// Copy into the script's `expires_at` when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
}

fn priority(a: &Progress, b: &Progress) -> std::cmp::Ordering {
    let balance = |row: &Progress| i64::from(row.target) - i64::from(row.written());
    (i128::from(balance(a)) * i128::from(b.target))
        .cmp(&(i128::from(balance(b)) * i128::from(a.target)))
        .then(a.missing.cmp(&b.missing))
}

/// Assignments are a snapshot. The writer persists their tags when committing scripts.
pub fn next(
    config: &BaselineConfig,
    bank: &TopicBank,
    content: &Content,
    now: OffsetDateTime,
    size: usize,
) -> Chunk {
    let (mut report, used) = inventory(config, bank, content, now);
    let mut seeds: BTreeMap<_, VecDeque<_>> = config
        .topics
        .keys()
        .map(|category| {
            let items = bank
                .topics_for(category, &config.station, Some(now))
                .into_iter()
                .filter(|topic| !used.contains(&topic.seed_id))
                .collect();
            (category.clone(), items)
        })
        .collect();
    let blocked_topics = report
        .topics
        .iter()
        .filter_map(|(key, row)| {
            let short = (row.missing as usize).saturating_sub(seeds[key].len());
            (short != 0).then_some((key.clone(), short as u32))
        })
        .collect();
    let initial_gaps: BTreeMap<_, _> = report
        .pools
        .iter()
        .map(|(pool, row)| (pool.clone(), row.missing))
        .collect();
    let total_gap: i128 = initial_gaps.values().copied().map(i128::from).sum();
    let mut items = Vec::new();
    let mut blocked_editorial = false;
    for position in 1..=size {
        let topic = report
            .topics
            .iter()
            .filter(|(key, _)| !seeds[*key].is_empty())
            .max_by(|(_, a), (_, b)| priority(a, b))
            .map(|(key, row)| (key.clone(), row.missing));
        let fitted = report
            .fits
            .iter()
            .enumerate()
            .filter(|(_, row)| !row.quota.neutral() && row.progress.missing > 0)
            .max_by(|(_, a), (_, b)| priority(&a.progress, &b.progress))
            .map(|(index, _)| index);
        let editorial_needed = |pool: &str| {
            report.pools[pool].missing > 0
                || report.formats[pool].values().any(|row| row.missing > 0)
                || report.topics.values().any(|row| row.missing > 0)
        };
        let eligible = |pool: &str| !is_editorial(pool) || topic.is_some();
        blocked_editorial |= topic.is_none()
            && (report.formats.keys().any(|pool| editorial_needed(pool))
                || (fitted.is_some() && config.fitted_pools.iter().all(|pool| !eligible(pool))));
        // Spread each chunk across the remaining inventory in proportion to its gaps.
        let pool_priority = |pool: &str, remaining: u32| {
            let initial = initial_gaps[pool];
            i128::from(initial) * position as i128 - i128::from(initial - remaining) * total_gap
        };
        let pool = report
            .pools
            .iter()
            .filter(|(pool, row)| row.missing > 0 && eligible(pool))
            .max_by_key(|(pool, row)| pool_priority(pool, row.missing))
            .map(|(pool, _)| pool)
            .or_else(|| {
                report
                    .pools
                    .keys()
                    .find(|pool| eligible(pool) && is_editorial(pool) && editorial_needed(pool))
            })
            .or_else(|| fitted.and_then(|_| config.fitted_pools.iter().find(|pool| eligible(pool))))
            .or_else(|| {
                report
                    .fits
                    .iter()
                    .any(|row| row.quota.neutral() && row.progress.missing > 0)
                    .then(|| report.pools.keys().find(|pool| !is_editorial(pool)))
                    .flatten()
            });
        let Some(pool) = pool.cloned() else { break };
        let (kind, slot) = kind_and_slot(&pool);
        let order = report.pools[&pool].written() as usize;
        let hosts = if kind == Kind::Dialogue {
            // Rotate the opener and the partner. Every eighth exchange uses the full cast.
            let lead = order % 3;
            let partner = (lead + 1 + (order / 3) % 2) % 3;
            let mut hosts = vec![config.hosts[lead].clone(), config.hosts[partner].clone()];
            if order % 8 == 7 {
                hosts.push(config.hosts[3 - lead - partner].clone());
            }
            hosts
        } else {
            vec![config.hosts[order % 3].clone()]
        };
        let fit_index = fitted
            .filter(|_| config.fitted_pools.contains(&pool))
            .or_else(|| report.fits.iter().position(|row| row.quota.neutral()))
            .expect("config requires a neutral bucket");
        let fit = &mut report.fits[fit_index];
        let fits = fit.quota.constraints();
        fit.progress.add(false);

        let mut tags = Vec::new();
        let mut assignment_topic = None;
        if let Some(formats) = report.formats.get_mut(&pool) {
            let (key, _) = topic.expect("editorial pool requires an available topic");
            let topic = seeds.get_mut(&key).unwrap().pop_front().unwrap();
            let (format, row) = formats
                .iter_mut()
                .max_by(|(_, a), (_, b)| priority(a, b))
                .unwrap();
            tags = vec![
                format!("format:{format}"),
                format!("topic:{key}"),
                format!("seed:{}", topic.seed_id),
            ];
            row.add(false);
            report.topics.get_mut(&key).unwrap().add(false);
            assignment_topic = Some(topic);
        }
        let hash = blake3::hash(format!("{}/{pool}/{order}", config.station).as_bytes());
        let flavor = config.flavors[usize::from(hash.as_bytes()[0]) % config.flavors.len()].clone();
        report.pools.get_mut(&pool).unwrap().add(false);
        items.push(Assignment {
            pool,
            kind,
            targets: Targets {
                tracks: Vec::new(),
                slot,
            },
            hosts,
            fits,
            topic: assignment_topic,
            tags,
            flavor,
        });
    }
    let mut chunk_hash = blake3::Hasher::new();
    chunk_hash.update(config.station.as_bytes());
    chunk_hash.update(&serde_json::to_vec(&items).expect("serializable baseline assignments"));
    let chunk = chunk_hash.finalize().to_hex()[..12].to_owned();
    Chunk {
        station: config.station.clone(),
        lang: config.lang.clone(),
        chunk,
        hosts: config.hosts.clone(),
        deny_topics: config.deny_topics.clone(),
        blocked_topics,
        blocked_editorial,
        items,
    }
}

pub fn configuration<'a>(
    content: &'a Content,
    station: &str,
) -> Option<(&'a Source<BaselineConfig>, &'a TopicBank)> {
    let config = content
        .baselines
        .iter()
        .find(|source| source.data.station == station)?;
    Some((config, &content.baseline_topics.first()?.data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Confidence;
    use time::macros::datetime;

    #[test]
    fn seeds_respect_station_angle_and_expiry_limits() {
        let bank: TopicBank = serde_json::from_value(serde_json::json!({
            "schema_version": 1,
            "angles": { "ranking": "Rank it.", "roast": "Roast a co-host." },
            "categories": { "sports": {
                "open": "Anything goes",
                "es-only": { "prompt": "Only es", "stations": ["es"] },
                "ranked": { "prompt": "Ranking only", "angles": ["ranking"] },
                "dated": { "prompt": "Dated", "expires_at": "2027-01-01T00:00:00Z" }
            } }
        }))
        .unwrap();
        let before = datetime!(2026-12-02 18:00 UTC);
        let after = datetime!(2027-01-02 00:00 UTC);
        let ids = |station, now| {
            bank.topics_for("sports", station, now)
                .into_iter()
                .map(|topic| topic.seed_id)
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(ids("es", Some(before)).len(), 7);
        assert_eq!(ids("en", Some(before)).len(), 5);
        assert!(!ids("en", Some(before)).contains("es-only/ranking"));
        assert!(!ids("es", Some(before)).contains("ranked/roast"));
        assert!(ids("es", Some(before)).contains("dated/roast"));
        assert!(!ids("es", Some(after)).contains("dated/roast"));
        assert_eq!(bank.seed_ids("sports", "es", None).count(), 7);
        assert_eq!(bank.seed_ids("sports", "en", Some(after)).count(), 3);
        let dated = bank
            .topics_for("sports", "en", Some(before))
            .into_iter()
            .find(|topic| topic.seed_id.starts_with("dated/"))
            .unwrap();
        assert_eq!(dated.expires_at.as_deref(), Some("2027-01-01T00:00:00Z"));
        assert!(bank.includes("sports", "es", "es-only/roast"));
        assert!(!bank.includes("sports", "en", "es-only/roast"));
        assert!(!bank.includes("sports", "en", "ranked/roast"));
    }

    #[test]
    fn both_stations_fill_every_quota_over_successive_chunks() {
        let now = datetime!(2026-12-02 18:00 UTC);
        for (baseline, station) in [
            (
                include_str!("../../../content/station/es/baseline.json"),
                include_str!("../../../content/station/es/station.json"),
            ),
            (
                include_str!("../../../content/station/en/baseline.json"),
                include_str!("../../../content/station/en/station.json"),
            ),
        ] {
            let bank = serde_json::from_str(include_str!(
                "../../../content/station/baseline-topics.json"
            ))
            .unwrap();
            let config: BaselineConfig = serde_json::from_str(baseline).unwrap();
            assert!(config.topics.contains_key("adult_life"));
            let mut content = Content::default();
            let mut used = BTreeSet::new();
            let mut written = 0;
            for index in 0..30 {
                let chunk = next(&config, &bank, &content, now, 60);
                assert!(chunk.blocked_topics.is_empty());
                assert!(!chunk.blocked_editorial);
                if chunk.items.is_empty() {
                    break;
                }
                let mut segments = Vec::new();
                for item in chunk.items {
                    if let Some(topic) = item.topic {
                        assert!(used.insert(topic.seed_id));
                    }
                    written += 1;
                    segments.push(Segment {
                        id: written.to_string(),
                        kind: item.kind,
                        station: config.station.clone(),
                        persona: None,
                        lang: config.lang.clone(),
                        text: None,
                        turns: None,
                        targets: item.targets,
                        placement: None,
                        uses_facts: Vec::new(),
                        fits: item.fits,
                        facts: Vec::new(),
                        confidence: Confidence::High,
                        status: Status::Draft,
                        expires_at: None,
                        max_plays: None,
                        tags: item.tags,
                        created_at: String::new(),
                        created_by: String::new(),
                        supersedes: None,
                    });
                }
                content.add_generic(Source::new(format!("chunk-{index}"), segments));
            }
            let report = status(&config, &bank, &content, now);
            assert!(report.writing_complete, "{report:#?}");
            assert!(!report.approval_complete);
            assert_eq!(written, 1_710);
            assert_eq!(used.len(), 1_250);

            content.stations.push(Source::new(
                "station.json".to_owned(),
                serde_json::from_str(station).unwrap(),
            ));
            content
                .baselines
                .push(Source::new("baseline.json".to_owned(), config));
            content
                .baseline_topics
                .push(Source::new("baseline-topics.json".to_owned(), bank));
            let diagnostics = validate(&content);
            assert!(diagnostics.is_empty(), "{diagnostics:#?}");
        }
    }
}
