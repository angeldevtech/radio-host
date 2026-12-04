use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::model::{SongFile, Turn};

use super::numbered_facts;

pub enum ScriptTrack<'a> {
    Key(&'a str),
    Queue(usize),
}

pub struct TextScript<'a> {
    pub line: usize,
    pub track: ScriptTrack<'a>,
    pub station: &'a str,
    kind: &'a str,
    placement: Option<&'a str>,
    payoff: Option<&'a str>,
    facts: Option<&'a str>,
    turns: Vec<Turn>,
}

impl TextScript<'_> {
    pub fn into_fields(self, song: &SongFile) -> Result<Value, String> {
        let mut script = json!({ "kind": self.kind });
        if self.kind == "dialogue" {
            script["turns"] = json!(self.turns);
        } else {
            let [turn] = self.turns.as_slice() else {
                return Err("single-host scripts need exactly one spoken line".into());
            };
            script["persona"] = json!(turn.persona);
            script["text"] = json!(turn.text);
        }
        if let Some(placement) = self.placement {
            script["placement"] = json!(placement);
        }
        if let Some(payoff) = self.payoff {
            script["tags"] = json!([format!("payoff:{payoff}")]);
        }
        if let Some(numbers) = self.facts {
            let facts = numbered_facts(Some(song), self.station);
            let references = comma_list(numbers)
                .map(|number| {
                    let index = positive_number(number).and_then(|number| number.checked_sub(1));
                    index
                        .and_then(|index| facts.get(index))
                        .map(|entry| &entry.reference)
                        .ok_or_else(|| {
                            format!("unknown fact {number:?} for this track and station")
                        })
                })
                .collect::<Result<Vec<_>, _>>()?;
            script["uses_facts"] = json!(references);
        }
        Ok(script)
    }
}

pub fn parse_text_scripts(input: &str) -> Result<Vec<TextScript<'_>>, String> {
    let mut scripts = Vec::new();
    let mut block: Vec<_> = Vec::new();
    let mut start = None;
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line == "---" {
            if let Some(start) = start {
                scripts.push(parse_block(start, &block)?);
                block.clear();
            }
            start = Some(index + 1);
        } else if !line.is_empty() {
            if start.is_none() {
                return Err(format!(
                    "line {}: expected '---' to begin a script",
                    index + 1
                ));
            }
            block.push((index + 1, line));
        }
    }
    let start = start.ok_or("expected at least one script")?;
    scripts.push(parse_block(start, &block)?);
    Ok(scripts)
}

fn parse_block<'a>(start: usize, lines: &[(usize, &'a str)]) -> Result<TextScript<'a>, String> {
    let mut headers = BTreeMap::new();
    let mut turns = Vec::new();
    for &(line_number, line) in lines {
        let (field, value) = line
            .split_once(':')
            .ok_or_else(|| format!("line {line_number}: expected a header or 'h1: text' turn"))?;
        let (field, value) = (field.trim(), value.trim());
        if value.is_empty() {
            return Err(format!("line {line_number}: {field} needs a value"));
        }
        match field {
            "h1" | "h2" | "h3" => turns.push((field, value)),
            "track" | "queue" | "station" | "kind" | "placement" | "payoff" | "uses_facts"
            | "hosts" => {
                if !turns.is_empty() || headers.insert(field, value).is_some() {
                    return Err(format!(
                        "line {line_number}: {field} must appear once before the spoken lines"
                    ));
                }
            }
            _ => {
                return Err(format!(
                    "line {line_number}: unknown field or host {field:?}"
                ));
            }
        }
    }
    let required = |field| {
        headers
            .get(field)
            .copied()
            .ok_or_else(|| format!("line {start}: missing {field} header"))
    };
    let track = match (headers.get("track"), headers.get("queue")) {
        (Some(key), None) => ScriptTrack::Key(key),
        (None, Some(index)) => ScriptTrack::Queue(
            positive_number(index)
                .ok_or_else(|| format!("line {start}: queue must be a one-based track index"))?,
        ),
        _ => {
            return Err(format!(
                "line {start}: supply exactly one of track or queue"
            ));
        }
    };
    let station = required("station")?;
    let kind = required("kind")?;
    let hosts: Vec<_> = comma_list(required("hosts")?).collect();
    let mut seen = Vec::new();
    for &(host, _) in &turns {
        if !seen.contains(&host) {
            seen.push(host);
        }
    }
    if hosts != seen {
        return Err(format!(
            "line {start}: hosts must list the speakers in order of first appearance"
        ));
    }
    let turns = turns
        .into_iter()
        .map(|(host, text)| Turn {
            persona: format!("{station}_{host}"),
            text: text.to_owned(),
        })
        .collect();
    Ok(TextScript {
        line: start,
        track,
        station,
        kind,
        placement: headers.get("placement").copied(),
        payoff: headers.get("payoff").copied(),
        facts: headers.get("uses_facts").copied(),
        turns,
    })
}

fn positive_number(input: &str) -> Option<usize> {
    input.parse().ok().filter(|number| *number > 0)
}

fn comma_list(value: &str) -> impl Iterator<Item = &str> {
    value.split(',').map(str::trim)
}
