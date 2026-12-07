//! Applies the current post-processing to clips that are already cached.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::cache::{Cache, Keys};
use crate::{
    Entry, PIPELINE_VERSION, Result, SilenceOptions, SilenceStats, audio, engine_id, moss,
    post_process, read_source, silence,
};

const BACKUP: &str = "index.pre-retouch.json";

pub struct RetouchOptions {
    pub cache: PathBuf,
    pub ffmpeg: PathBuf,
    pub silence: SilenceOptions,
    pub gpu_lock: PathBuf,
    /// Run even while a render holds the GPU lock.
    pub force: bool,
}

#[derive(Serialize)]
pub struct RetouchReport {
    pub ok: bool,
    pub pipeline_version: u32,
    pub silence: SilenceOptions,
    pub before: Totals,
    pub after: Totals,
    pub clips: Vec<RetouchClip>,
}

#[derive(Default, Serialize)]
pub struct Totals {
    pub clips: usize,
    pub leading_over_1s: usize,
    pub internal_over_1500ms: usize,
    pub duration_ms: usize,
}

impl Totals {
    fn add(&mut self, stats: SilenceStats) {
        self.clips += 1;
        self.leading_over_1s += usize::from(stats.leading_ms > 1_000);
        self.internal_over_1500ms += usize::from(stats.max_internal_ms > 1_500);
        self.duration_ms += stats.duration_ms;
    }
}

#[derive(Serialize)]
pub struct RetouchClip {
    /// Segments that play this clip.
    pub ids: Vec<String>,
    /// `retouched` (from the lossy clip), `reprocessed` (from the source WAV),
    /// `marked` (nothing to cut), `skipped` (already current) or `failed`.
    pub status: &'static str,
    /// Measured on the decoded clip.
    pub before: Option<SilenceStats>,
    pub after: Option<SilenceStats>,
    pub loudness_lufs: f64,
    pub true_peak_dbtp: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub fn retouch(options: &RetouchOptions) -> Result<RetouchReport> {
    options.silence.validate()?;
    if !options.force && moss::gpu_lock_held(&options.gpu_lock)? {
        return Err(format!(
            "{}: a render holds the GPU lock; wait for it to end or pass --force",
            options.gpu_lock.display()
        )
        .into());
    }
    let index = options.cache.join("index.json");
    fs::metadata(&index).map_err(|error| format!("{}: {error}", index.display()))?;
    let mut cache = Cache::open(&options.cache)?;
    let scratch = tempfile::tempdir_in(&options.cache)?;

    let mut groups: BTreeMap<(String, String), (Entry, Vec<String>)> = BTreeMap::new();
    for (id, entry) in cache.index() {
        groups
            .entry((entry.sha256.clone(), entry.source_key().to_owned()))
            .or_insert_with(|| (entry.clone(), Vec::new()))
            .1
            .push(id.clone());
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    groups.sort_by(|a, b| a.1.cmp(&b.1));

    let engine = engine_id(options.silence);
    let mut before = Totals::default();
    let mut after = Totals::default();
    let mut clips = Vec::with_capacity(groups.len());
    for (entry, ids) in groups {
        let mut clip = RetouchClip {
            ids,
            status: "failed",
            before: None,
            after: None,
            loudness_lufs: entry.loudness_lufs,
            true_peak_dbtp: entry.true_peak_dbtp,
            error: None,
        };
        if let Err(error) = process(
            &mut cache,
            options,
            &engine,
            &entry,
            &mut clip,
            scratch.path(),
        ) {
            eprintln!("{}: {error}", clip.ids.join(","));
            clip.after = clip.before;
            clip.error = Some(error.to_string());
        }
        if let (Some(old), Some(new)) = (clip.before, clip.after) {
            before.add(old);
            after.add(new);
        }
        clips.push(clip);
    }
    Ok(RetouchReport {
        ok: clips.iter().all(|clip| clip.error.is_none()),
        pipeline_version: PIPELINE_VERSION,
        silence: options.silence,
        before,
        after,
        clips,
    })
}

fn process(
    cache: &mut Cache<'_>,
    options: &RetouchOptions,
    engine: &str,
    entry: &Entry,
    clip: &mut RetouchClip,
    scratch: &Path,
) -> Result<()> {
    let old = audio::decode(&options.ffmpeg, &cache.clip_path(entry)?)?;
    let old_stats = silence::stats(&old, options.silence);
    clip.before = Some(old_stats);
    if cache.is_current(entry, engine) {
        clip.status = "skipped";
        clip.after = Some(old_stats);
        return Ok(());
    }
    let source_key = entry.source_key().to_owned();
    let source = cache.source_path(&source_key);
    let (samples, status) = if source.exists() {
        (read_source(&source)?, "reprocessed")
    } else if silence::trim(&old, options.silence).len() == old.len() {
        // Re-encoding would only add a lossy generation.
        let mut marked = entry.clone();
        marked.engine = engine.to_owned();
        marked.source_key = Some(source_key);
        marked.pipeline_version = Some(PIPELINE_VERSION);
        publish(cache, &clip.ids, marked)?;
        clip.status = "marked";
        clip.after = Some(old_stats);
        return Ok(());
    } else {
        (old, "retouched")
    };
    let (encoded, _) = post_process(&samples, options.silence, &options.ffmpeg, scratch, None)?;
    // The index keeps the old render key: only `radio render`, which has the
    // script and the voice, can compute the new one.
    let new = cache.publish_clip(
        Keys {
            render: entry.render_key.clone(),
            source: source_key,
            engine: engine.to_owned(),
        },
        encoded,
    )?;
    let stats = silence::stats(
        &audio::decode(&options.ffmpeg, &cache.clip_path(&new)?)?,
        options.silence,
    );
    let (loudness_lufs, true_peak_dbtp) = (new.loudness_lufs, new.true_peak_dbtp);
    publish(cache, &clip.ids, new)?;
    clip.loudness_lufs = loudness_lufs;
    clip.true_peak_dbtp = true_peak_dbtp;
    clip.status = status;
    clip.after = Some(stats);
    Ok(())
}

fn publish(cache: &mut Cache<'_>, ids: &[String], entry: Entry) -> Result<()> {
    cache.back_up_index(BACKUP)?;
    let updates = ids
        .iter()
        .map(|id| {
            let mut entry = entry.clone();
            entry.draft = cache.index()[id].draft;
            (id.clone(), entry)
        })
        .collect();
    cache.replace(updates)
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;
    use crate::silence::tests::{silence as quiet, tone};

    #[test]
    fn retouches_a_cached_clip_once_and_respects_a_live_render() {
        if Command::new("ffmpeg").arg("-version").output().is_err() {
            eprintln!("skipped: ffmpeg is not on PATH");
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let ffmpeg = Path::new("ffmpeg");
        let signal = [
            quiet(2_500),
            tone(1_500, 0.3),
            quiet(2_000),
            tone(1_500, 0.3),
            quiet(1_000),
        ]
        .concat();
        let old = {
            let mut cache = Cache::open(dir.path()).unwrap();
            let clip = audio::encode(&signal, ffmpeg, dir.path()).unwrap();
            let mut entry = cache
                .publish_clip(
                    Keys {
                        render: "old-key".into(),
                        source: "old-key".into(),
                        engine: "old-engine".into(),
                    },
                    clip,
                )
                .unwrap();
            // The shape that the first pipeline wrote.
            entry.source_key = None;
            entry.pipeline_version = None;
            cache.associate("seg_a", &entry).unwrap();
            let mut draft = entry.clone();
            draft.draft = true;
            cache.associate("seg_b", &draft).unwrap();
            entry
        };

        let mut options = RetouchOptions {
            cache: dir.path().to_owned(),
            ffmpeg: ffmpeg.to_owned(),
            silence: SilenceOptions::default(),
            gpu_lock: dir.path().join(".gpu.lock"),
            force: false,
        };
        let live = fs::File::create(&options.gpu_lock).unwrap();
        live.lock().unwrap();
        assert!(retouch(&options).is_err());
        options.force = true;
        let report = retouch(&options).unwrap();
        drop(live);

        assert!(report.ok);
        assert_eq!(report.clips[0].status, "retouched");
        assert_eq!(report.before.leading_over_1s, 1);
        assert_eq!(report.before.internal_over_1500ms, 1);
        let after = report.clips[0].after.unwrap();
        assert!(after.leading_ms <= 80 && after.trailing_ms <= 80);
        assert!((330..=370).contains(&after.max_internal_ms));
        assert!(report.clips[0].true_peak_dbtp <= -1.0);

        let new = {
            let cache = Cache::open(dir.path()).unwrap();
            let entry = cache.index()["seg_a"].clone();
            cache.clip_path(&entry).unwrap();
            assert!(!entry.draft);
            assert!(cache.index()["seg_b"].draft);
            assert_eq!(cache.index()["seg_b"].sha256, entry.sha256);
            entry
        };
        assert_ne!(new.sha256, old.sha256);
        assert!(new.duration_ms < old.duration_ms - 3_500);
        assert_eq!(new.pipeline_version, Some(PIPELINE_VERSION));
        assert_eq!(new.source_key(), "old-key");
        assert!(dir.path().join(BACKUP).exists());

        // A leftover lock file without an OS lock does not block.
        options.force = false;
        let again = retouch(&options).unwrap();
        assert_eq!(again.clips[0].status, "skipped");
        let cache = Cache::open(dir.path()).unwrap();
        assert_eq!(cache.index()["seg_a"].sha256, new.sha256);
    }
}
