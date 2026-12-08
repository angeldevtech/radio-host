use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};

use radio_core::render_cache::RenderCacheIndex;

use crate::{Entry, PIPELINE_VERSION, Result, audio, audio::Encoded, sha256};

/// What a new index entry is published under.
pub(crate) struct Keys {
    pub render: String,
    pub source: String,
    pub engine: String,
}

pub(crate) struct Cache<'a> {
    root: &'a Path,
    index: RenderCacheIndex,
    _lock: File,
}

impl<'a> Cache<'a> {
    pub fn open(root: &'a Path) -> Result<Self> {
        fs::create_dir_all(root.join("clips"))?;
        fs::create_dir_all(root.join("sources"))?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join(".render.lock"))?;
        lock.try_lock().map_err(|error| {
            format!(
                "{}: cannot lock cache for rendering: {error}",
                root.display()
            )
        })?;
        let index = match fs::read(root.join("index.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|error| format!("{}: {error}", root.join("index.json").display()))?,
            Err(error) if error.kind() == ErrorKind::NotFound => BTreeMap::new(),
            Err(error) => return Err(error.into()),
        };
        Ok(Self {
            root,
            index,
            _lock: lock,
        })
    }

    pub fn index(&self) -> &RenderCacheIndex {
        &self.index
    }

    /// The path of an entry's clip, if the file matches the index.
    pub fn clip_path(&self, entry: &Entry) -> Result<PathBuf> {
        entry
            .clip_file(self.root)
            .filter(|path| fs::read(path).is_ok_and(|bytes| entry.verify_clip(&bytes).is_some()))
            .ok_or_else(|| "cached clip is missing or does not match the index".into())
    }

    /// An entry needs no new post-processing if the requested engine made it,
    /// or if this pipeline retouched it and there is no source to redo it from.
    pub fn is_current(&self, entry: &Entry, engine: &str) -> bool {
        entry.engine == engine
            || entry.pipeline_version >= Some(PIPELINE_VERSION)
                && !self.source_path(entry.source_key()).exists()
    }

    /// A usable clip of this synthesis, preferring one that is current.
    pub fn find(&self, id: &str, source_key: &str, engine: &str) -> Option<Entry> {
        let usable = |entry: &&Entry| {
            entry.source_key() == source_key
                && entry.loudness_lufs.is_finite()
                && entry.true_peak_dbtp.is_finite()
                && entry.true_peak_dbtp <= -1.0
                && self.clip_path(entry).is_ok()
        };
        if let Some(entry) = self.index.get(id).filter(usable)
            && entry.engine == engine
            && entry.qc_passed
        {
            return Some(entry.clone());
        }
        self.index
            .values()
            .filter(usable)
            .max_by_key(|entry| (entry.engine == engine, entry.qc_passed))
            .cloned()
    }

    pub fn associate(&mut self, id: &str, entry: &Entry) -> Result<()> {
        if self.index.get(id).is_some_and(|current| {
            current.render_key == entry.render_key
                && current.sha256 == entry.sha256
                && current.draft == entry.draft
                && current.qc_passed == entry.qc_passed
        }) {
            return Ok(());
        }
        self.replace(vec![(id.to_owned(), entry.clone())])
    }

    /// Point several segments at new entries with a single index write.
    pub fn replace(&mut self, updates: Vec<(String, Entry)>) -> Result<()> {
        self.index.extend(updates);
        self.save_index()
    }

    pub fn invalidate(&mut self, id: &str) -> Result<()> {
        if self.index.remove(id).is_some() {
            self.save_index()?;
        }
        Ok(())
    }

    pub fn invalidate_many(&mut self, ids: &[String]) -> Result<()> {
        self.index.retain(|id, _| ids.binary_search(id).is_err());
        self.save_index()
    }

    /// Keep the first copy of the index from before clips were rewritten.
    pub fn back_up_index(&self, name: &str) -> Result<()> {
        let backup = self.root.join(name);
        if !backup.exists() {
            fs::copy(self.root.join("index.json"), backup)?;
        }
        Ok(())
    }

    fn save_index(&self) -> Result<()> {
        let mut temp = tempfile::NamedTempFile::new_in(self.root)?;
        serde_json::to_writer_pretty(temp.as_file_mut(), &self.index)?;
        writeln!(temp)?;
        publish(temp, &self.root.join("index.json"))
    }

    pub fn source_path(&self, source_key: &str) -> PathBuf {
        self.root.join("sources").join(format!("{source_key}.wav"))
    }

    /// Keep the synthesized audio, so later post-processing needs no synthesis.
    pub fn save_source(&self, source_key: &str, samples: &[f32]) -> Result<()> {
        let mut temp = tempfile::NamedTempFile::new_in(self.root.join("sources"))?;
        audio::write_source(BufWriter::new(temp.as_file_mut()), samples)?;
        publish(temp, &self.source_path(source_key))
    }

    /// Publish the clip file and return the entry that describes it.
    pub fn publish_clip(&self, keys: Keys, clip: Encoded) -> Result<Entry> {
        let sha256 = sha256(&clip.bytes);
        let clip_path = PathBuf::from(format!("clips/{sha256}.ogg"));
        let mut temp = tempfile::NamedTempFile::new_in(self.root.join("clips"))?;
        temp.write_all(&clip.bytes)?;
        publish(temp, &self.root.join(&clip_path))?;
        Ok(Entry {
            render_key: keys.render,
            clip_path,
            duration_ms: clip.duration_ms,
            bytes: clip.bytes.len() as u64,
            sha256,
            engine: keys.engine,
            source_key: Some(keys.source),
            pipeline_version: Some(PIPELINE_VERSION),
            loudness_lufs: clip.loudness_lufs,
            true_peak_dbtp: clip.true_peak_dbtp,
            draft: false,
            qc_passed: false,
        })
    }

    pub fn save_rejected(&self, clip: &Encoded) -> Result<PathBuf> {
        self.save_rejected_audio(&clip.bytes, "ogg")
    }

    pub fn save_rejected_wav(&self, bytes: &[u8]) -> Result<PathBuf> {
        self.save_rejected_audio(bytes, "wav")
    }

    fn save_rejected_audio(&self, bytes: &[u8], extension: &str) -> Result<PathBuf> {
        let dir = self.root.join("rejected");
        fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{}.{extension}", sha256(bytes)));
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        temp.write_all(bytes)?;
        publish(temp, &path)?;
        Ok(path)
    }

    pub fn store(&mut self, id: &str, keys: Keys, clip: Encoded, draft: bool) -> Result<Entry> {
        let mut entry = self.publish_clip(keys, clip)?;
        entry.draft = draft;
        entry.qc_passed = true;
        self.associate(id, &entry)?;
        Ok(entry)
    }
}

pub(crate) fn publish(temp: tempfile::NamedTempFile, destination: &Path) -> Result<()> {
    temp.as_file().sync_all()?;
    temp.persist(destination)
        .map_err(|error| format!("{}: {}", destination.display(), error.error))?;
    Ok(())
}
