mod audio;
mod cache;
mod moss;
mod retouch;
mod selection;
mod silence;

use std::collections::BTreeMap;
use std::error::Error;
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use radio_core::{model::Segment, render_cache, validate::Content};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub use moss::MossOptions;
pub use radio_core::render_cache::RenderCacheEntry as Entry;
pub use retouch::{RetouchClip, RetouchOptions, RetouchReport, Totals, retouch};
pub use selection::Selection;
pub use silence::{SilenceOptions, SilenceStats};

use selection::{Turn, Voice, VoiceConfig, normalize};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;
const MODEL_ENGINE: &str = "moss-tts-8b-v1.5-q8_0-openmoss-v0.3.0";
/// Version of the post-processing. Bump it when the audio it produces changes.
pub const PIPELINE_VERSION: u32 = 2;
const MODEL_REVISION: &str = "56eb386ffa40eff94265c1e00f4eabc80f9ca9bd";
const PAUSE_MS: usize = 300;
const TURN_GAP_MS: usize = 320;
const SEED: u32 = 4101;

pub struct Options {
    pub content: PathBuf,
    pub selection: Selection,
    pub cache: PathBuf,
    pub voices: PathBuf,
    pub ffmpeg: PathBuf,
    pub moss: MossOptions,
    pub clip_timeout: Duration,
    pub legacy_takes: Option<PathBuf>,
    pub silence: SilenceOptions,
}

#[derive(Serialize)]
pub struct Report {
    pub ok: bool,
    pub elapsed_s: f64,
    pub clips: Vec<ClipReport>,
}

#[derive(Serialize)]
pub struct ClipReport {
    pub id: String,
    pub station: String,
    pub kind: radio_core::model::Kind,
    pub personas: Vec<String>,
    pub source: &'static str,
    pub elapsed_s: f64,
    pub rtf: Option<f64>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub entry: Option<Entry>,
    /// Silence before and after post-processing, for clips processed in this run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silence: Option<SilenceChange>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[derive(Clone, Copy, Serialize)]
pub struct SilenceChange {
    pub before: SilenceStats,
    pub after: SilenceStats,
}

/// The engine ID of finished clips: the model, the pipeline version, and the
/// silence settings when they are not the defaults.
fn engine_id(silence: SilenceOptions) -> String {
    let mut id = format!("{MODEL_ENGINE}-p{PIPELINE_VERSION}");
    if silence != SilenceOptions::default() {
        id.push_str(&format!(
            "-s{}.{}.{}.{}",
            silence.relative_db, silence.edge_ms, silence.pause_limit_ms, silence.pause_keep_ms
        ));
    }
    id
}

fn post_process(
    samples: &[f32],
    silence: SilenceOptions,
    ffmpeg: &Path,
    scratch: &Path,
) -> Result<(audio::Encoded, SilenceChange)> {
    let trimmed = silence::trim(samples, silence);
    let change = SilenceChange {
        before: silence::stats(samples, silence),
        after: silence::stats(&trimmed, silence),
    };
    Ok((audio::encode(&trimmed, ffmpeg, scratch)?, change))
}

pub fn run(options: &Options, content: &Content) -> Result<Report> {
    let started = Instant::now();
    options.silence.validate()?;
    let engine = engine_id(options.silence);
    // Synthesized audio keeps the ID of the first pipeline, so that changes to
    // the post-processing never invalidate it.
    let source_engine = format!("{MODEL_ENGINE}-p1");
    let segments = options.selection.select(&options.content, content)?;
    if segments.is_empty() {
        return Ok(Report {
            ok: true,
            elapsed_s: started.elapsed().as_secs_f64(),
            clips: Vec::new(),
        });
    }
    let prepared: Vec<_> = segments
        .into_iter()
        .map(|segment| {
            let station = content
                .stations
                .iter()
                .find(|source| source.data.id == segment.station)
                .ok_or_else(|| format!("{}: unknown station {}", segment.id, segment.station))?;
            Ok((segment, selection::turns(segment, &station.data.name)?))
        })
        .collect::<Result<_>>()?;
    let base = options.voices.parent().unwrap_or(Path::new("."));
    let configs: BTreeMap<String, VoiceConfig> = serde_json::from_slice(
        &fs::read(&options.voices)
            .map_err(|error| format!("{}: {error}", options.voices.display()))?,
    )
    .map_err(|error| format!("{}: {error}", options.voices.display()))?;
    let mut voices = BTreeMap::new();
    for (_, turns) in &prepared {
        for turn in turns {
            if let std::collections::btree_map::Entry::Vacant(entry) = voices.entry(turn.persona) {
                let config = configs
                    .get(turn.persona)
                    .ok_or_else(|| format!("missing voice config for {}", turn.persona))?;
                entry.insert(config.load(base)?);
            }
        }
    }
    let legacy = options
        .legacy_takes
        .as_deref()
        .map(Legacy::open)
        .transpose()?;
    let mut cache = cache::Cache::open(&options.cache)?;
    let mut moss = moss::Moss::new(&options.moss, options.cache.join("moss.log"));
    let work = tempfile::tempdir_in(&options.cache)?;
    let mut clips = Vec::with_capacity(prepared.len());
    for (segment, turns) in prepared {
        let dialogue = segment.turns.is_some();
        let keys = cache::Keys {
            render: render_key(&turns, &voices, dialogue, &engine)?,
            source: render_key(&turns, &voices, dialogue, &source_engine)?,
            engine: engine.clone(),
        };
        let mut report = ClipReport {
            id: segment.id.clone(),
            station: segment.station.clone(),
            kind: segment.kind,
            personas: turns.iter().map(|turn| turn.persona.to_owned()).collect(),
            source: "cache",
            elapsed_s: 0.0,
            rtf: None,
            entry: None,
            silence: None,
            notes: Vec::new(),
        };
        let start = Instant::now();
        let existing = cache.find(&keys.source, &engine);
        let source_path = cache.source_path(&keys.source);
        if let Some(entry) = existing
            .as_ref()
            .filter(|entry| cache.is_current(entry, &engine))
        {
            let mut entry = entry.clone();
            entry.source_key = Some(keys.source);
            if entry.engine == engine {
                entry.render_key = keys.render;
            }
            cache.associate(&segment.id, &entry)?;
            report.entry = Some(entry);
        } else {
            let mut samples = None;
            if source_path.exists() {
                match read_source(&source_path) {
                    Ok(audio) => {
                        report.source = "source";
                        samples = Some(audio);
                    }
                    Err(error) => report.notes.push(format!("cached source skipped: {error}")),
                }
            }
            // A clip from an earlier pipeline is post-processed again, not
            // synthesized again.
            if samples.is_none()
                && let Some(entry) = &existing
            {
                match cache
                    .clip_path(entry)
                    .and_then(|path| audio::decode(&options.ffmpeg, &path))
                {
                    Ok(audio) => {
                        report.source = "retouch";
                        samples = Some(audio);
                    }
                    Err(error) => report.notes.push(format!("cached clip skipped: {error}")),
                }
            }
            if samples.is_none() {
                cache.invalidate(&segment.id)?;
                if let Some(legacy) = &legacy
                    && let Some(path) = legacy.find(segment, &turns, &voices)
                {
                    match read_source(&path).and_then(|audio| {
                        check_duration(&audio, &turns[0].parts[0])?;
                        Ok(audio)
                    }) {
                        Ok(audio) => {
                            report.source = "legacy";
                            samples = Some(audio);
                        }
                        Err(error) => report.notes.push(format!("legacy take skipped: {error}")),
                    }
                }
            }
            if samples.is_none() {
                report.source = "moss";
                for attempt in 1..=2 {
                    moss.ready()?;
                    let synthesis = Instant::now();
                    match synthesize(&mut moss, &turns, &voices, attempt, options.clip_timeout) {
                        Ok(audio) => {
                            report.rtf = Some(
                                synthesis.elapsed().as_secs_f64() * audio::SOURCE_RATE as f64
                                    / audio.len() as f64,
                            );
                            samples = Some(audio);
                            break;
                        }
                        Err(error) => {
                            let note = format!("attempt {attempt}: {error}");
                            eprintln!("{}: {note}", segment.id);
                            report.notes.push(note);
                            if error.is::<ureq::Error>() {
                                moss.reset();
                            }
                        }
                    }
                }
            }
            if let Some(samples) = samples {
                // A decoded clip is not a source: it is already lossy.
                if matches!(report.source, "moss" | "legacy") {
                    cache.save_source(&keys.source, &samples)?;
                }
                match post_process(&samples, options.silence, &options.ffmpeg, work.path()) {
                    Ok((clip, change)) => {
                        report.silence = Some(change);
                        report.entry = Some(cache.store(&segment.id, keys, clip)?);
                    }
                    Err(error) => {
                        // A take that cannot be processed must not be reused.
                        if matches!(report.source, "moss" | "legacy") {
                            fs::remove_file(&source_path)?;
                        }
                        report.notes.push(format!("post-processing: {error}"));
                    }
                }
            }
            if let Some(entry) = &report.entry {
                eprintln!(
                    "{}: {} completed ({} ms)",
                    segment.id, report.source, entry.duration_ms
                );
            } else {
                eprintln!("{}: failed ({})", segment.id, report.notes.join("; "));
            }
        }
        report.elapsed_s = start.elapsed().as_secs_f64();
        clips.push(report);
    }
    Ok(Report {
        ok: clips.iter().all(|clip| clip.entry.is_some()),
        elapsed_s: started.elapsed().as_secs_f64(),
        clips,
    })
}

fn render_key(
    turns: &[Turn<'_>],
    voices: &BTreeMap<&str, Voice>,
    dialogue: bool,
    engine: &str,
) -> Result<String> {
    let refs: Vec<_> = turns
        .iter()
        .map(|turn| -> Result<String> {
            let voice = &voices[turn.persona];
            if voice.continuation {
                Ok(sha256(&serde_json::to_vec(&(
                    &voice.wav_hash,
                    &voice.text,
                ))?))
            } else {
                Ok(voice.wav_hash.clone())
            }
        })
        .collect::<Result<_>>()?;
    if dialogue {
        let ref_hash = sha256(&serde_json::to_vec(&refs)?);
        let turns: Vec<_> = turns
            .iter()
            .map(|turn| radio_core::model::Turn {
                persona: turn.persona.to_owned(),
                text: turn.text.clone(),
            })
            .collect();
        Ok(render_cache::render_key(
            "",
            Some(&turns),
            None,
            engine,
            &ref_hash,
        ))
    } else {
        let turn = &turns[0];
        Ok(render_cache::render_key(
            &turn.text,
            None,
            Some(turn.persona),
            engine,
            &refs[0],
        ))
    }
}

fn read_source(path: &Path) -> Result<Vec<f32>> {
    let file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    audio::read_wav(BufReader::new(file))
}

fn synthesize(
    moss: &mut moss::Moss<'_>,
    turns: &[Turn<'_>],
    voices: &BTreeMap<&str, Voice>,
    attempt: u32,
    timeout: Duration,
) -> Result<Vec<f32>> {
    let deadline = Instant::now() + timeout;
    let mut samples = Vec::new();
    for (i, turn) in turns.iter().enumerate() {
        if i > 0 {
            append_gap(&mut samples, TURN_GAP_MS);
        }
        for (j, line) in turn.parts.iter().enumerate() {
            if j > 0 {
                append_gap(&mut samples, PAUSE_MS);
            }
            if !line.is_empty() {
                let remaining = deadline
                    .checked_duration_since(Instant::now())
                    .ok_or("clip synthesis timed out")?;
                let speech =
                    moss.generate(line, &voices[turn.persona], SEED + attempt - 1, remaining)?;
                check_duration(&speech, line)?;
                samples.extend(speech);
            }
        }
    }
    Ok(samples)
}

fn append_gap(samples: &mut Vec<f32>, ms: usize) {
    samples.resize(samples.len() + ms * audio::SOURCE_RATE / 1_000, 0.0);
}

fn check_duration(samples: &[f32], text: &str) -> Result<()> {
    let expected = (text.chars().count() as f64 / 15.0).max(1.0);
    let seconds = samples.len() as f64 / audio::SOURCE_RATE as f64;
    if seconds > 2.5 * expected {
        return Err(format!("runaway duration {seconds:.2}s (expected ~{expected:.2}s)").into());
    }
    if seconds < 0.35 * expected {
        return Err(
            format!("possible truncation at {seconds:.2}s (expected ~{expected:.2}s)").into(),
        );
    }
    Ok(())
}

#[derive(Deserialize)]
struct Take {
    host: String,
    segment_id: String,
    take: String,
    text: String,
}

struct Legacy<'a> {
    root: &'a Path,
    ref_hash: String,
    takes: BTreeMap<String, Take>,
}

impl<'a> Legacy<'a> {
    fn open(root: &'a Path) -> Result<Self> {
        #[derive(Deserialize)]
        struct Metrics {
            revision: String,
            references: BTreeMap<String, Vec<Reference>>,
        }
        #[derive(Deserialize)]
        struct Reference {
            sha256: String,
        }
        let metrics_path = root.join("moss/metrics.json");
        let metrics: Metrics = serde_json::from_slice(
            &fs::read(&metrics_path)
                .map_err(|error| format!("{}: {error}", metrics_path.display()))?,
        )
        .map_err(|error| format!("{}: {error}", metrics_path.display()))?;
        let Some([reference]) = metrics.references.get("es_h1").map(Vec::as_slice) else {
            return Err(format!(
                "{}: expected a single es_h1 reference",
                metrics_path.display()
            )
            .into());
        };
        if metrics.revision != MODEL_REVISION {
            return Err(format!(
                "{}: unsupported legacy model revision",
                metrics_path.display()
            )
            .into());
        }

        let manifest = root.join("takes.json");
        let takes: Vec<Take> = serde_json::from_slice(
            &fs::read(&manifest).map_err(|error| format!("{}: {error}", manifest.display()))?,
        )
        .map_err(|error| format!("{}: {error}", manifest.display()))?;
        Ok(Self {
            root,
            ref_hash: reference.sha256.clone(),
            takes: takes
                .into_iter()
                .map(|take| (take.segment_id.clone(), take))
                .collect(),
        })
    }

    fn find(
        &self,
        segment: &Segment,
        turns: &[Turn<'_>],
        voices: &BTreeMap<&str, Voice>,
    ) -> Option<PathBuf> {
        let [turn] = turns else { return None };
        let [_] = turn.parts.as_slice() else {
            return None;
        };
        let take = self.takes.get(&segment.id)?;
        let spoken = &turn.text;
        if turn.persona != "es_h1"
            || take.host != turn.persona
            || voices[turn.persona].continuation
            || voices[turn.persona].wav_hash != self.ref_hash
            || normalize(spoken) != normalize(&take.text)
        {
            return None;
        }
        let id = segment.id.strip_prefix("seg_")?.to_ascii_lowercase();
        if id != take.take || id.len() != 26 || !id.bytes().all(|byte| byte.is_ascii_alphanumeric())
        {
            return None;
        }
        Some(
            self.root
                .join("moss")
                .join("es_h1")
                .join(format!("{id}.wav")),
        )
    }
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
