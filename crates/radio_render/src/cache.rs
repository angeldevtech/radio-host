use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use radio_core::render_cache::RenderCacheIndex;

use crate::{ENGINE, Entry, Result, audio::Encoded, sha256};

pub(crate) struct Cache<'a> {
    root: &'a Path,
    index: RenderCacheIndex,
    keys: BTreeMap<String, Entry>,
    _lock: File,
}

impl<'a> Cache<'a> {
    pub fn open(root: &'a Path) -> Result<Self> {
        fs::create_dir_all(root.join("clips"))?;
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
        let keys = index
            .values()
            .map(|entry: &Entry| (entry.render_key.clone(), entry.clone()))
            .collect();
        Ok(Self {
            root,
            index,
            keys,
            _lock: lock,
        })
    }

    pub fn hit(&self, key: &str) -> Option<&Entry> {
        let entry = self.keys.get(key)?;
        if entry.engine != ENGINE
            || !entry.loudness_lufs.is_finite()
            || !entry.true_peak_dbtp.is_finite()
            || entry.true_peak_dbtp > -1.0
        {
            return None;
        }
        let path = entry.clip_file(self.root)?;
        let bytes = fs::read(path).ok()?;
        entry.verify_clip(&bytes).map(|_| entry)
    }

    pub fn associate(&mut self, id: &str, entry: &Entry) -> Result<()> {
        if self.index.get(id).is_some_and(|current| {
            current.render_key == entry.render_key && current.sha256 == entry.sha256
        }) {
            return Ok(());
        }
        self.index.insert(id.to_owned(), entry.clone());
        self.keys.insert(entry.render_key.clone(), entry.clone());
        self.save_index()
    }

    pub fn invalidate(&mut self, id: &str) -> Result<()> {
        if self.index.remove(id).is_some() {
            self.save_index()?;
        }
        Ok(())
    }

    fn save_index(&self) -> Result<()> {
        let mut temp = tempfile::NamedTempFile::new_in(self.root)?;
        serde_json::to_writer_pretty(temp.as_file_mut(), &self.index)?;
        writeln!(temp)?;
        publish(temp, &self.root.join("index.json"))
    }

    pub fn store(&mut self, id: &str, key: String, clip: Encoded) -> Result<Entry> {
        let sha256 = sha256(&clip.bytes);
        let clip_path = PathBuf::from(format!("clips/{sha256}.ogg"));
        let path = self.root.join(&clip_path);
        let mut temp = tempfile::NamedTempFile::new_in(self.root.join("clips"))?;
        temp.write_all(&clip.bytes)?;
        publish(temp, &path)?;
        let entry = Entry {
            render_key: key,
            clip_path,
            duration_ms: clip.duration_ms,
            bytes: clip.bytes.len() as u64,
            sha256,
            engine: ENGINE.to_owned(),
            loudness_lufs: clip.loudness_lufs,
            true_peak_dbtp: clip.true_peak_dbtp,
        };
        self.associate(id, &entry)?;
        Ok(entry)
    }
}

fn publish(temp: tempfile::NamedTempFile, destination: &Path) -> Result<()> {
    temp.as_file().sync_all()?;
    temp.persist(destination)
        .map_err(|error| format!("{}: {}", destination.display(), error.error))?;
    Ok(())
}
