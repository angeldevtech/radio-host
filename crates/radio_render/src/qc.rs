use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use radio_core::model::Segment;
use radio_core::validate::Content;
use serde::{Deserialize, Serialize};

use crate::cache::Cache;
use crate::selection::{Turn, station_turns};
use crate::{
    Result, SilenceOptions, SilenceStats, TURN_GAP_MS, audio, expected_clip_seconds, silence,
};

const QC_VERSION: u32 = 1;
const QUARANTINE_LOG: &str = "qc-quarantine.jsonl";
const QC_MIN_FACTOR: f64 = 0.50;
const QC_MAX_FACTOR: f64 = 2.20;
const EDGE_MARGIN_MS: usize = 20;
const DIALOGUE_MARGIN_MS: usize = 300;

pub struct QcOptions {
    pub cache: PathBuf,
    pub segments: Vec<String>,
    pub ffmpeg: PathBuf,
    pub silence: SilenceOptions,
    pub quarantine: bool,
    pub asr: Option<AsrOptions>,
    pub previous_report: Option<PathBuf>,
}

pub struct AsrOptions {
    pub python: PathBuf,
    pub worker: PathBuf,
    pub model: String,
    pub min_recall: f64,
    pub max_seconds: u64,
}

#[derive(Deserialize, Serialize)]
pub struct QcReport {
    pub ok: bool,
    #[serde(default)]
    version: u32,
    #[serde(default)]
    settings: SilenceOptions,
    #[serde(default)]
    pub reused: usize,
    pub asr_checked: usize,
    pub asr_pending: usize,
    pub quarantined: Vec<String>,
    pub clips: Vec<QcClip>,
}

#[derive(Deserialize, Serialize)]
pub struct QcClip {
    pub id: String,
    pub sha256: String,
    #[serde(default)]
    script_sha256: String,
    pub path: Option<PathBuf>,
    pub expected_duration_s: Option<f64>,
    pub silence: Option<SilenceStats>,
    pub loudness_lufs: Option<f64>,
    pub true_peak_dbtp: Option<f64>,
    pub asr: Option<Transcript>,
    pub reasons: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Transcript {
    recall: f64,
    text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exact: Option<bool>,
}

#[derive(Serialize)]
struct AsrJob {
    id: String,
    path: PathBuf,
    text: String,
    lang: String,
    exact: bool,
}

fn silence_limits(dialogue: bool, settings: SilenceOptions) -> (usize, usize) {
    let edge = settings.edge_ms + EDGE_MARGIN_MS;
    let pause = if dialogue {
        TURN_GAP_MS + DIALOGUE_MARGIN_MS
    } else {
        1_200
    };
    (edge, pause)
}

pub(crate) fn can_trim_failure(
    stats: SilenceStats,
    turns: &[Turn<'_>],
    settings: SilenceOptions,
) -> bool {
    let (edge, pause) = silence_limits(turns.len() > 1, settings);
    stats.leading_ms != stats.duration_ms
        && (stats.leading_ms.max(stats.trailing_ms) > edge
            || stats.max_internal_ms > pause
            || stats.duration_ms as f64 / 1_000.0 > expected_clip_seconds(turns) * QC_MAX_FACTOR)
}

fn checks(
    stats: SilenceStats,
    levels: (f64, f64),
    expected: f64,
    dialogue: bool,
    settings: SilenceOptions,
) -> Vec<String> {
    let mut reasons = Vec::new();
    let duration = stats.duration_ms as f64 / 1_000.0;
    if !(expected * QC_MIN_FACTOR..=expected * QC_MAX_FACTOR).contains(&duration) {
        reasons.push(format!(
            "duration {duration:.2}s outside {:.2}..={:.2}s",
            expected * QC_MIN_FACTOR,
            expected * QC_MAX_FACTOR
        ));
    }
    if stats.leading_ms == stats.duration_ms {
        reasons.push("no audible speech".into());
    }
    let (edge, pause) = silence_limits(dialogue, settings);
    if stats.leading_ms.max(stats.trailing_ms) > edge {
        reasons.push(format!(
            "silence at edges {}/{} ms exceeds {edge} ms",
            stats.leading_ms, stats.trailing_ms
        ));
    }
    if stats.max_internal_ms > pause {
        reasons.push(format!(
            "internal pause {} ms exceeds {pause} ms",
            stats.max_internal_ms
        ));
    }
    let (lufs, peak) = levels;
    if !(-17.5..=-14.5).contains(&lufs) {
        reasons.push(format!("loudness {lufs:.2} LUFS outside -17.5..=-14.5"));
    }
    if !peak.is_finite() || peak > -1.0 {
        reasons.push(format!("true peak {peak:.2} dBTP exceeds -1.0 dBTP"));
    }
    reasons
}

pub(crate) fn check_encoded(
    clip: &audio::Encoded,
    stats: SilenceStats,
    turns: &[Turn<'_>],
    settings: SilenceOptions,
) -> Result<()> {
    let reasons = checks(
        stats,
        (clip.loudness_lufs, clip.true_peak_dbtp),
        expected_clip_seconds(turns),
        turns.len() > 1,
        settings,
    );
    if !reasons.is_empty() {
        return Err(format!("QC: {}", reasons.join(", ")).into());
    }
    Ok(())
}

pub fn quality_check(options: &QcOptions, content: &Content) -> Result<QcReport> {
    options.silence.validate()?;
    audio::verify_ffmpeg(&options.ffmpeg)?;
    let previous = previous_checks(options)?;
    let mut cache = Cache::open(&options.cache)?;
    let quarantines = QuarantineHistory::open(&options.cache)?;
    let scripts: BTreeMap<_, _> = content
        .songs
        .iter()
        .flat_map(|source| &source.data.segments)
        .chain(content.standalone.iter().flat_map(|source| &source.data))
        .map(|segment| (segment.id.as_str(), segment))
        .collect();
    let ids: Vec<_> = if options.segments.is_empty() {
        cache.index().keys().cloned().collect()
    } else {
        let mut seen = BTreeSet::new();
        options
            .segments
            .iter()
            .filter(|id| seen.insert(*id))
            .cloned()
            .collect()
    };
    let mut reused = 0;
    let mut jobs = Vec::new();
    let mut clips = Vec::new();
    for id in ids {
        let entry = cache.index().get(&id);
        let mut clip = QcClip {
            sha256: entry.map_or_else(String::new, |entry| entry.sha256.clone()),
            path: entry.and_then(|entry| entry.clip_file(&options.cache)),
            id,
            script_sha256: String::new(),
            expected_duration_s: None,
            silence: None,
            loudness_lufs: None,
            true_peak_dbtp: None,
            asr: None,
            reasons: Vec::new(),
        };
        let script = scripts.get(clip.id.as_str()).copied();
        let checked = previous.get(&clip.id);
        if quarantines.contains(&clip.sha256) {
            clip.reasons
                .push("audio digest was previously quarantined".into());
            clips.push(clip);
            continue;
        }
        match inspect(&mut clip, options, &cache, script, content, checked) {
            Ok(Some(job)) if options.asr.is_some() && clip.reasons.is_empty() => jobs.push(job),
            Ok(None) => reused += 1,
            Ok(Some(_)) => {}
            Err(error) => clip.reasons.push(error.to_string()),
        }
        clips.push(clip);
    }
    let mut asr_checked = 0;
    if let Some(asr) = &options.asr
        && !jobs.is_empty()
    {
        let mut results = transcribe(asr, &jobs, &options.cache)?;
        for clip in &mut clips {
            if let Some(result) = results.remove(&clip.id) {
                asr_checked += 1;
                if result.recall < asr.min_recall {
                    clip.reasons.push(format!(
                        "ASR recall {:.3} below {:.3}",
                        result.recall, asr.min_recall
                    ));
                }
                clip.asr = Some(result);
            }
        }
        if asr.max_seconds == 0 && asr_checked != jobs.len() {
            return Err("faster-whisper did not return a result for every requested clip".into());
        }
    }
    let quarantined = if options.quarantine {
        quarantine(&mut cache, &options.cache, &clips)?
    } else {
        Vec::new()
    };
    Ok(QcReport {
        ok: clips.iter().all(|clip| clip.reasons.is_empty()),
        version: QC_VERSION,
        settings: options.silence,
        reused,
        asr_checked,
        asr_pending: jobs.len() - asr_checked,
        quarantined,
        clips,
    })
}

fn inspect(
    clip: &mut QcClip,
    options: &QcOptions,
    cache: &Cache<'_>,
    script: Option<&Segment>,
    content: &Content,
    checked: Option<&QcClip>,
) -> Result<Option<AsrJob>> {
    let entry = cache
        .index()
        .get(&clip.id)
        .ok_or("segment has no cached clip")?;
    let script = script.ok_or("segment script is missing from content")?;
    let path = cache.clip_path(entry)?;
    let turns = station_turns(script, content)?;
    let expected = expected_clip_seconds(&turns);
    clip.expected_duration_s = Some(expected);
    let lines: Vec<_> = turns.iter().map(|turn| &turn.parts).collect();
    clip.script_sha256 = crate::sha256(&serde_json::to_vec(&lines)?);
    if let Some(checked) = checked
        && checked.sha256 == clip.sha256
        && checked.script_sha256 == clip.script_sha256
    {
        clip.silence = checked.silence;
        clip.loudness_lufs = checked.loudness_lufs;
        clip.true_peak_dbtp = checked.true_peak_dbtp;
        return Ok(None);
    }
    let samples = audio::decode(&options.ffmpeg, &path)?;
    let stats = silence::stats(&samples, options.silence);
    let levels = audio::measure_levels(&options.ffmpeg, &path)?;
    clip.silence = Some(stats);
    clip.loudness_lufs = levels.0.is_finite().then_some(levels.0);
    clip.true_peak_dbtp = levels.1.is_finite().then_some(levels.1);
    clip.reasons = checks(stats, levels, expected, turns.len() > 1, options.silence);
    Ok(Some(AsrJob {
        id: clip.id.clone(),
        path,
        text: turns
            .into_iter()
            .flat_map(|turn| turn.parts)
            .collect::<Vec<_>>()
            .join(" "),
        lang: base_language(&script.lang).to_owned(),
        exact: false,
    }))
}

pub(crate) fn base_language(lang: &str) -> &str {
    lang.split('-').next().unwrap_or(lang)
}

pub(crate) fn verify_short_read(
    asr: &AsrOptions,
    samples: &[f32],
    text: &str,
    lang: &str,
    scratch: &Path,
) -> Result<bool> {
    let mut wav = tempfile::Builder::new()
        .suffix(".wav")
        .tempfile_in(scratch)?;
    audio::write_source(wav.as_file_mut(), samples)?;
    let job = AsrJob {
        id: "turn".into(),
        path: wav.path().to_owned(),
        text: text.to_owned(),
        lang: base_language(lang).to_owned(),
        exact: true,
    };
    let results = transcribe(asr, &[job], scratch)?;
    Ok(results.get("turn").and_then(|result| result.exact) == Some(true))
}

fn previous_checks(options: &QcOptions) -> Result<BTreeMap<String, QcClip>> {
    let Some(path) = &options.previous_report else {
        return Ok(BTreeMap::new());
    };
    let report: QcReport = serde_json::from_reader(BufReader::new(fs::File::open(path)?))?;
    if report.version != QC_VERSION || report.settings != options.silence || options.asr.is_some() {
        return Ok(BTreeMap::new());
    }
    Ok(report
        .clips
        .into_iter()
        .filter(|clip| clip.reasons.is_empty())
        .map(|clip| (clip.id.clone(), clip))
        .collect())
}

#[derive(Default)]
pub(crate) struct QuarantineHistory {
    counts: BTreeMap<String, usize>,
    digests: BTreeSet<String>,
}

impl QuarantineHistory {
    pub fn open(root: &Path) -> Result<Self> {
        let mut history = Self::default();
        let file = match fs::File::open(root.join(QUARANTINE_LOG)) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(history),
            Err(error) => return Err(error.into()),
        };
        #[derive(Deserialize)]
        struct Quarantine {
            id: String,
            sha256: String,
        }
        for line in BufReader::new(file).lines() {
            if let Ok(entry) = serde_json::from_str::<Quarantine>(&line?) {
                *history.counts.entry(entry.id).or_default() += 1;
                history.digests.insert(entry.sha256);
            }
        }
        Ok(history)
    }

    pub fn count(&self, id: &str) -> usize {
        self.counts.get(id).copied().unwrap_or(0)
    }

    pub fn contains(&self, digest: &str) -> bool {
        self.digests.contains(digest)
    }
}

fn transcribe(
    asr: &AsrOptions,
    jobs: &[AsrJob],
    scratch: &Path,
) -> Result<BTreeMap<String, Transcript>> {
    let mut input = tempfile::tempfile_in(scratch)?;
    serde_json::to_writer(&mut input, jobs)?;
    std::io::Seek::rewind(&mut input)?;
    let output = Command::new(&asr.python)
        .arg(&asr.worker)
        .arg(&asr.model)
        .arg(asr.max_seconds.to_string())
        .env("PYTHONIOENCODING", "utf-8")
        .stdin(Stdio::from(input))
        .output()
        .map_err(|error| format!("{}: {error}", asr.python.display()))?;
    if !output.status.success() {
        return Err(format!(
            "faster-whisper: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

fn quarantine(cache: &mut Cache<'_>, root: &Path, clips: &[QcClip]) -> Result<Vec<String>> {
    let failures: Vec<_> = clips
        .iter()
        .filter(|clip| !clip.reasons.is_empty())
        .filter_map(|clip| cache.index().get(&clip.id).map(|entry| (clip, entry)))
        .collect();
    if failures.is_empty() {
        return Ok(Vec::new());
    }
    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join(QUARANTINE_LOG))?;
    let mut sources = BTreeSet::new();
    let mut digests = BTreeSet::new();
    for (clip, entry) in failures {
        serde_json::to_writer(&mut log, clip)?;
        writeln!(log)?;
        sources.insert(entry.source_key().to_owned());
        digests.insert(entry.sha256.clone());
    }
    log.sync_all()?;
    let mut quarantined = Vec::new();
    let mut affected_sources = sources.clone();
    for (id, entry) in cache.index() {
        if digests.contains(&entry.sha256) || sources.contains(entry.source_key()) {
            quarantined.push(id.clone());
            affected_sources.insert(entry.source_key().to_owned());
        }
    }
    for source in affected_sources {
        // Older cache keys are not necessarily hashes. Never interpret index data as a path.
        if source.len() == 64 && source.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            match fs::remove_file(cache.source_path(&source)) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
    }
    cache.invalidate_many(&quarantined)?;
    Ok(quarantined)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_edges_silence_loudness_peak_and_long_pauses() {
        let settings = SilenceOptions::default();
        let stats = SilenceStats {
            duration_ms: 4_000,
            leading_ms: 60,
            trailing_ms: 70,
            max_internal_ms: 800,
        };
        assert!(checks(stats, (-16.0, -1.0), 4.0, false, settings).is_empty());
        assert_eq!(checks(stats, (-16.0, -1.0), 4.0, true, settings).len(), 1);
        let silent = SilenceStats {
            leading_ms: 4_000,
            ..stats
        };
        assert_eq!(
            checks(silent, (f64::NEG_INFINITY, -0.1), 1.0, false, settings).len(),
            5
        );
    }
}
