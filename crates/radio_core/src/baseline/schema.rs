use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::model::SegmentFits;
use crate::track_classification::{GenreFamily, TempoBand};
use crate::validate::{Content, Diagnostic, Severity};

use super::{Topic, clips, is_editorial, pool_for};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaselineConfig {
    pub schema_version: u32,
    pub station: String,
    pub lang: String,
    pub hosts: [String; 3],
    pub pools: BTreeMap<String, u32>,
    pub formats: BTreeMap<String, BTreeMap<String, u32>>,
    pub topics: BTreeMap<String, u32>,
    pub deny_topics: Vec<String>,
    pub fits: Vec<FitQuota>,
    pub fitted_pools: Vec<String>,
    pub flavors: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FitQuota {
    pub genre_family: Option<GenreFamily>,
    pub tempo: Option<TempoBand>,
    pub target: u32,
}

fn label(value: impl Serialize) -> String {
    serde_json::to_value(value)
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned()
}

impl FitQuota {
    pub fn neutral(self) -> bool {
        self.genre_family.is_none() && self.tempo.is_none()
    }

    pub fn bucket(self) -> String {
        if self.neutral() {
            return "neutral".to_owned();
        }
        let genre = self.genre_family.map_or_else(|| "*".to_owned(), label);
        let tempo = self.tempo.map_or_else(|| "*".to_owned(), label);
        format!("{genre}/{tempo}")
    }

    pub fn constraints(self) -> Option<SegmentFits> {
        (!self.neutral()).then(|| SegmentFits {
            genre_families: self.genre_family.map(|value| vec![value]),
            tempo: self.tempo.map(|value| vec![value]),
            ..SegmentFits::default()
        })
    }

    pub fn matches(self, fits: Option<&SegmentFits>) -> bool {
        let Some(fits) = fits else {
            return self.neutral();
        };
        !self.neutral()
            && single_value(fits.genre_families.as_deref(), self.genre_family)
            && single_value(fits.tempo.as_deref(), self.tempo)
    }
}

fn single_value<T: Eq>(values: Option<&[T]>, expected: Option<T>) -> bool {
    match (values, expected) {
        (None, None) => true,
        (Some([value]), Some(expected)) => *value == expected,
        _ => false,
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TopicBank {
    pub schema_version: u32,
    pub angles: BTreeMap<String, String>,
    pub categories: BTreeMap<String, BTreeMap<String, Seed>>,
}

/// A premise: either a bare prompt or a prompt with station, angle and expiry limits.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Seed {
    Prompt(String),
    Detailed(SeedSpec),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedSpec {
    pub prompt: String,
    #[serde(default)]
    pub stations: Option<Vec<String>>,
    #[serde(default)]
    pub angles: Option<Vec<String>>,
    #[serde(default)]
    pub expires_at: Option<String>,
}

impl Seed {
    pub fn prompt(&self) -> &str {
        match self {
            Self::Prompt(prompt) => prompt,
            Self::Detailed(spec) => &spec.prompt,
        }
    }

    fn spec(&self) -> Option<&SeedSpec> {
        match self {
            Self::Prompt(_) => None,
            Self::Detailed(spec) => Some(spec),
        }
    }

    pub fn expires_at(&self) -> Option<&str> {
        self.spec()?.expires_at.as_deref()
    }

    pub fn suits(&self, station: &str) -> bool {
        self.spec()
            .and_then(|spec| spec.stations.as_ref())
            .is_none_or(|stations| stations.iter().any(|value| value == station))
    }

    pub fn allows(&self, angle: &str) -> bool {
        self.spec()
            .and_then(|spec| spec.angles.as_ref())
            .is_none_or(|angles| angles.iter().any(|value| value == angle))
    }

    /// Without a clock every seed counts. An unparsable expiry never counts.
    pub fn live(&self, now: Option<OffsetDateTime>) -> bool {
        match (self.expires_at(), now) {
            (Some(expires_at), Some(now)) => parse_time(expires_at).is_some_and(|date| date > now),
            _ => true,
        }
    }

    fn valid(&self, angles: &BTreeMap<String, String>) -> bool {
        let list = |values: &Option<Vec<String>>, check: &dyn Fn(&String) -> bool| {
            values.as_ref().is_none_or(|values| {
                !values.is_empty()
                    && values.iter().all(check)
                    && values.iter().collect::<BTreeSet<_>>().len() == values.len()
            })
        };
        !self.prompt().trim().is_empty()
            && self.spec().is_none_or(|spec| {
                list(&spec.stations, &|value| valid_key(value))
                    && list(&spec.angles, &|value| angles.contains_key(value))
                    && spec
                        .expires_at
                        .as_deref()
                        .is_none_or(|value| parse_time(value).is_some())
            })
    }
}

fn parse_time(value: &str) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(value, &Rfc3339).ok()
}

impl TopicBank {
    /// Seed IDs a station may use. `now` drops expired premises when given.
    pub(super) fn seed_ids<'a>(
        &'a self,
        category: &str,
        station: &'a str,
        now: Option<OffsetDateTime>,
    ) -> impl Iterator<Item = String> + 'a {
        self.categories
            .get(category)
            .into_iter()
            .flat_map(move |seeds| {
                seeds
                    .iter()
                    .filter(move |(_, seed)| seed.suits(station) && seed.live(now))
                    .flat_map(move |(key, seed)| {
                        self.angles
                            .keys()
                            .filter(move |angle| seed.allows(angle))
                            .map(move |angle| format!("{key}/{angle}"))
                    })
            })
    }

    pub(super) fn topics_for(
        &self,
        category: &str,
        station: &str,
        now: Option<OffsetDateTime>,
    ) -> Vec<Topic> {
        let Some(seeds) = self.categories.get(category) else {
            return Vec::new();
        };
        let order =
            |key| *blake3::hash(format!("{station}/{category}/{key}").as_bytes()).as_bytes();
        let mut angles: Vec<_> = self.angles.iter().collect();
        angles.sort_by_key(|(key, _)| order(key.as_str()));
        let mut seeds: Vec<_> = seeds
            .iter()
            .filter(|(_, seed)| seed.suits(station) && seed.live(now))
            .map(|(key, seed)| {
                let allowed: Vec<_> = angles
                    .iter()
                    .filter(|(angle, _)| seed.allows(angle))
                    .collect();
                (key, seed, allowed)
            })
            .collect();
        seeds.sort_by_key(|(key, _, _)| order(key.as_str()));
        let rounds = seeds.iter().map(|(_, _, allowed)| allowed.len()).max();
        (0..rounds.unwrap_or(0))
            .flat_map(|round| {
                seeds
                    .iter()
                    .enumerate()
                    .filter(move |(_, (_, _, allowed))| round < allowed.len())
                    .map(move |(index, (key, seed, allowed))| {
                        let (angle_id, angle) = allowed[(round + index) % allowed.len()];
                        Topic {
                            category: category.to_owned(),
                            seed_id: format!("{key}/{angle_id}"),
                            premise: seed.prompt().to_owned(),
                            angle: (*angle).clone(),
                            expires_at: seed.expires_at().map(str::to_owned),
                        }
                    })
            })
            .collect()
    }

    pub(super) fn includes(&self, category: &str, station: &str, id: &str) -> bool {
        id.split_once('/').is_some_and(|(key, angle)| {
            self.angles.contains_key(angle)
                && self
                    .categories
                    .get(category)
                    .and_then(|seeds| seeds.get(key))
                    .is_some_and(|seed| seed.suits(station) && seed.allows(angle))
        })
    }
}

pub fn valid_key(value: &str) -> bool {
    value
        .as_bytes()
        .first()
        .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
}

fn valid_labels(values: &BTreeMap<String, String>) -> bool {
    !values.is_empty()
        && values
            .iter()
            .all(|(key, text)| valid_key(key) && !text.trim().is_empty())
}

fn valid_quotas(values: &BTreeMap<String, u32>) -> bool {
    !values.is_empty()
        && values
            .iter()
            .all(|(key, &target)| valid_key(key) && target > 0)
}

fn total(quotas: &BTreeMap<String, u32>) -> u64 {
    quotas.values().copied().map(u64::from).sum()
}

fn config_errors(config: &BaselineConfig, bank: Option<&TopicBank>) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if config.schema_version != 1 || !valid_key(&config.station) {
        errors.push("expected baseline version 1 and a valid station id");
    }
    let pools = total(&config.pools);
    if !valid_quotas(&config.pools)
        || pools > u64::from(u32::MAX)
        || !config.pools.contains_key("station_id")
    {
        errors.push(
            "pools need positive quotas including station_id and a total representable as u32",
        );
    }
    let editorial: BTreeMap<_, _> = config
        .pools
        .iter()
        .filter(|(pool, _)| is_editorial(pool))
        .collect();
    if config.formats.len() != editorial.len()
        || editorial.iter().any(|(pool, &target)| {
            !config.formats.get(*pool).is_some_and(|formats| {
                valid_quotas(formats) && total(formats) == u64::from(*target)
            })
        })
    {
        errors.push("each editorial pool needs format quotas adding up to its pool target");
    }
    if (!config.topics.is_empty() && !valid_quotas(&config.topics))
        || total(&config.topics)
            != editorial
                .values()
                .map(|&&target| u64::from(target))
                .sum::<u64>()
        || config
            .topics
            .keys()
            .any(|topic| config.deny_topics.contains(topic))
    {
        errors.push(
            "allowed topic quotas must add up to the editorial target and exclude denied topics",
        );
    }
    if config.topics.iter().any(|(key, &target)| {
        bank.is_none_or(|bank| bank.seed_ids(key, &config.station, None).count() < target as usize)
    }) {
        errors
            .push("the topic bank needs at least as many seeds per allowed category as its target");
    }
    let unique_fits: BTreeSet<_> = config.fits.iter().map(|fit| fit.bucket()).collect();
    let neutral = config
        .fits
        .iter()
        .find(|fit| fit.neutral())
        .map_or(0, |fit| u64::from(fit.target));
    let fitted_capacity: u64 = config
        .fitted_pools
        .iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|pool| config.pools.get(pool))
        .copied()
        .map(u64::from)
        .sum();
    if unique_fits.len() != config.fits.len()
        || config.fits.iter().any(|fit| fit.target == 0)
        || neutral * 2 <= pools
        || config
            .fits
            .iter()
            .map(|fit| u64::from(fit.target))
            .sum::<u64>()
            != pools
        || pools.saturating_sub(neutral) > fitted_capacity
        || config
            .fitted_pools
            .iter()
            .any(|pool| pool == "station_id" || !config.pools.contains_key(pool))
    {
        errors.push("fits quotas must be unique, add up to the pool total, stay mostly neutral and fit within the listed pools outside station_id");
    }
    if config.flavors.is_empty()
        || config.flavors.iter().any(|value| value.trim().is_empty())
        || !["politics", "religion", "tragedies", "defamation"]
            .iter()
            .all(|word| config.deny_topics.iter().any(|value| value == word))
    {
        errors.push("provide station flavor and deny politics, religion, tragedies and defamation");
    }
    errors
}

pub fn validate(content: &Content) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut emit = |file: &str, segment: Option<&str>, code: &'static str, message: &str| {
        diagnostics.push(Diagnostic {
            file: file.to_owned(),
            segment_id: segment.map(str::to_owned),
            code,
            message: message.to_owned(),
            severity: Severity::Error,
        });
    };
    for source in &content.baseline_topics {
        let bank = &source.data;
        let mut unique = BTreeSet::new();
        if content.baseline_topics.len() > 1
            || bank.schema_version != 1
            || !valid_labels(&bank.angles)
            || bank.categories.is_empty()
            || bank.categories.iter().any(|(category, seeds)| {
                !valid_key(category)
                    || seeds.is_empty()
                    || !seeds
                        .iter()
                        .all(|(key, seed)| valid_key(key) && seed.valid(&bank.angles))
                    || !seeds.keys().all(|key| unique.insert(key))
            })
        {
            emit(
                &source.file,
                None,
                "baseline_topic_bank",
                "expected one version 1 topic bank with valid categories, angles and globally unique seed keys; seed stations, angles and expiry must be valid",
            );
        }
    }
    let bank = content.baseline_topics.first().map(|source| &source.data);
    let mut seen_stations = BTreeSet::new();
    for source in &content.baselines {
        let config = &source.data;
        if !seen_stations.insert(&config.station)
            || bank.is_none()
            || !content.stations.iter().any(|station| {
                station.data.id == config.station
                    && station.data.lang.eq_ignore_ascii_case(&config.lang)
            })
        {
            emit(
                &source.file,
                None,
                "baseline_config",
                "expected one baseline config per station, with a matching station.json language and a shared topic bank",
            );
        }
        for message in config_errors(config, bank) {
            emit(&source.file, None, "baseline_config", message);
        }
        let mut seen_seeds = BTreeMap::new();
        for (file, segment) in clips(content, &config.station) {
            let values = |prefix: &str| {
                segment
                    .tags
                    .iter()
                    .filter_map(|tag| tag.strip_prefix(prefix))
                    .collect::<Vec<_>>()
            };
            let (format, category, seed) = (values("format:"), values("topic:"), values("seed:"));
            if format.is_empty() && category.is_empty() && seed.is_empty() {
                continue;
            }
            let valid = match (format.as_slice(), category.as_slice(), seed.as_slice()) {
                ([format], [category], [seed]) => {
                    let pool = pool_for(segment).expect("baseline clip has a pool");
                    let correct = config
                        .formats
                        .get(pool)
                        .is_some_and(|quotas| quotas.contains_key(*format))
                        && config.topics.contains_key(*category)
                        && bank.is_some_and(|bank| bank.includes(category, &config.station, seed));
                    if correct && let Some(previous) = seen_seeds.insert(*seed, &segment.id) {
                        emit(
                            file,
                            Some(&segment.id),
                            "baseline_duplicate_seed",
                            &format!("seed {seed} already used by {previous}"),
                        );
                    }
                    correct
                }
                _ => false,
            };
            if !valid {
                emit(
                    file,
                    Some(&segment.id),
                    "baseline_tags",
                    "use one valid format:, topic: and seed: tag together on a generic bit or dialogue",
                );
            }
        }
    }
    diagnostics
}
