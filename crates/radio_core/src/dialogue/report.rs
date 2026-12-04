use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::model::{DialoguePlacement, Kind, Segment, Status};
use crate::validate::{Content, DELIVERY_TAGS};
use crate::writer::WriterTrack;

use super::PAYOFFS;

#[derive(Serialize)]
pub struct StationReport<'a> {
    pub dialogues: usize,
    pub tracks: BTreeMap<&'a str, usize>,
    pub placement: BTreeMap<&'static str, Share>,
    pub three_host: Share,
    pub pairs: BTreeMap<String, Share>,
    pub closers: BTreeMap<&'a str, Share>,
    pub payoffs: BTreeMap<&'a str, Share>,
    pub untagged: Share,
    pub pause: Share,
    pub closer_pause: Share,
    pub spoken_chars: Option<[usize; 2]>,
    pub violations: Vec<QuotaViolation>,
}

#[derive(Clone, Copy, Serialize)]
pub struct Share {
    pub count: usize,
    pub percent: f64,
}

#[derive(Serialize)]
pub struct QuotaViolation {
    pub metric: String,
    pub share: Share,
    pub limit_percent: usize,
    pub minimum: bool,
}

pub fn dialogue_report<'a>(
    content: &'a Content,
    tracks: &[&WriterTrack<'a>],
) -> BTreeMap<&'a str, StationReport<'a>> {
    content
        .stations
        .iter()
        .map(|station| {
            let id = station.data.id.as_str();
            let hosts: BTreeSet<_> = content
                .personas
                .iter()
                .filter(|host| host.data.station == id)
                .map(|host| host.data.id.as_str())
                .collect();
            (id, summarize_station(id, hosts, tracks))
        })
        .collect()
}

fn summarize_station<'a>(
    station: &str,
    hosts: BTreeSet<&'a str>,
    tracks: &[&WriterTrack<'a>],
) -> StationReport<'a> {
    let mut tally = Tally::new(hosts);
    let counts = tracks
        .iter()
        .map(|track| {
            let before = tally.dialogues;
            for segment in track.song.into_iter().flat_map(|song| &song.segments) {
                if segment.kind == Kind::Dialogue
                    && segment.station == station
                    && segment.targets.tracks.as_slice() == [track.track_key]
                    && matches!(segment.status, Status::Draft | Status::Approved)
                {
                    tally.add(segment);
                }
            }
            (track.track_key, tally.dialogues - before)
        })
        .collect();
    tally.report(counts)
}

struct Tally<'a> {
    dialogues: usize,
    placement: BTreeMap<&'static str, usize>,
    three_host: usize,
    pairs: BTreeMap<String, usize>,
    closers: BTreeMap<&'a str, usize>,
    payoffs: BTreeMap<&'a str, usize>,
    untagged: usize,
    pause: usize,
    closer_pause: usize,
    spoken_chars: Option<[usize; 2]>,
}

impl<'a> Tally<'a> {
    fn new(hosts: BTreeSet<&'a str>) -> Self {
        let hosts: Vec<_> = hosts.into_iter().collect();
        let mut pairs = BTreeMap::new();
        for (index, host) in hosts.iter().enumerate() {
            for other in &hosts[index + 1..] {
                pairs.insert(format!("{host}+{other}"), 0);
            }
        }
        Self {
            dialogues: 0,
            placement: ["intro", "outro", "any"]
                .into_iter()
                .map(|key| (key, 0))
                .collect(),
            three_host: 0,
            pairs,
            closers: hosts.into_iter().map(|host| (host, 0)).collect(),
            payoffs: PAYOFFS.into_iter().map(|shape| (shape, 0)).collect(),
            untagged: 0,
            pause: 0,
            closer_pause: 0,
            spoken_chars: None,
        }
    }

    fn add(&mut self, segment: &'a Segment) {
        self.dialogues += 1;
        let placement = match segment.placement.unwrap_or(DialoguePlacement::Any) {
            DialoguePlacement::Intro => "intro",
            DialoguePlacement::Outro => "outro",
            DialoguePlacement::Any => "any",
        };
        *self.placement.entry(placement).or_default() += 1;
        let turns = segment.turns.as_deref().unwrap_or_default();
        let speakers: BTreeSet<_> = turns.iter().map(|turn| turn.persona.as_str()).collect();
        self.three_host += usize::from(speakers.len() == 3);
        if let [first, second] = speakers.into_iter().collect::<Vec<_>>().as_slice() {
            *self.pairs.entry(format!("{first}+{second}")).or_default() += 1;
        }
        if let Some(closer) = turns.last() {
            *self.closers.entry(&closer.persona).or_default() += 1;
            self.closer_pause += usize::from(closer.text.contains("[pause]"));
        }
        let payoffs: BTreeSet<_> = segment
            .tags
            .iter()
            .filter_map(|tag| tag.strip_prefix("payoff:"))
            .collect();
        self.untagged += usize::from(payoffs.is_empty());
        for payoff in payoffs {
            *self.payoffs.entry(payoff).or_default() += 1;
        }
        self.pause += usize::from(turns.iter().any(|turn| turn.text.contains("[pause]")));
        let length = turns
            .iter()
            .map(|turn| {
                DELIVERY_TAGS
                    .iter()
                    .fold(turn.text.clone(), |text, tag| text.replace(tag, ""))
                    .trim()
                    .chars()
                    .count()
            })
            .sum();
        let [min, max] = self.spoken_chars.get_or_insert([length, length]);
        *min = (*min).min(length);
        *max = (*max).max(length);
    }

    fn report(self, tracks: BTreeMap<&'a str, usize>) -> StationReport<'a> {
        let total = self.dialogues;
        let share = |count| Share {
            count,
            percent: if total == 0 {
                0.0
            } else {
                100.0 * count as f64 / total as f64
            },
        };
        let mut violations = Vec::new();
        let mut check = |metric, count, limit_percent, minimum| {
            let threshold = limit_percent * total;
            let observed = count * 100;
            if if minimum {
                observed < threshold
            } else {
                observed > threshold
            } {
                violations.push(QuotaViolation {
                    metric,
                    share: share(count),
                    limit_percent,
                    minimum,
                });
            }
        };
        check("three_host".into(), self.three_host, 50, false);
        check("pause".into(), self.pause, 33, false);
        for (pair, &count) in &self.pairs {
            check(format!("pair:{pair}"), count, 10, true);
        }
        for (host, &count) in &self.closers {
            check(format!("closer:{host}"), count, 45, false);
        }
        for (payoff, &count) in &self.payoffs {
            check(format!("payoff:{payoff}"), count, 15, false);
        }
        StationReport {
            dialogues: total,
            tracks,
            placement: self
                .placement
                .into_iter()
                .map(|(key, count)| (key, share(count)))
                .collect(),
            three_host: share(self.three_host),
            pairs: self
                .pairs
                .into_iter()
                .map(|(key, count)| (key, share(count)))
                .collect(),
            closers: self
                .closers
                .into_iter()
                .map(|(key, count)| (key, share(count)))
                .collect(),
            payoffs: self
                .payoffs
                .into_iter()
                .map(|(key, count)| (key, share(count)))
                .collect(),
            untagged: share(self.untagged),
            pause: share(self.pause),
            closer_pause: share(self.closer_pause),
            spoken_chars: self.spoken_chars,
            violations,
        }
    }
}
