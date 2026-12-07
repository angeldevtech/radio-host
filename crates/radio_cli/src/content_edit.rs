use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::Path;

use tempfile::NamedTempFile;

use crate::app::Result;

pub(crate) struct Batch<'a> {
    files: Vec<(&'a Path, NamedTempFile, NamedTempFile)>,
}

impl<'a> Batch<'a> {
    pub(crate) fn new() -> Self {
        Self { files: Vec::new() }
    }

    pub(crate) fn stage(&mut self, path: &'a Path, updated: NamedTempFile) -> Result<()> {
        let mut original =
            NamedTempFile::new_in(path.parent().ok_or("content file needs a parent")?)?;
        io::copy(&mut File::open(path)?, original.as_file_mut())?;
        original.as_file().sync_all()?;
        self.files.push((path, updated, original));
        Ok(())
    }

    pub(crate) fn persist(self) -> Result<()> {
        let mut replaced: Vec<(&Path, NamedTempFile)> = Vec::new();
        for (path, updated, original) in self.files {
            if let Err(error) = updated.persist(path) {
                let mut message = format!("{}: {}", path.display(), error.error);
                for (path, original) in replaced.into_iter().rev() {
                    if let Err(error) = original.persist(path) {
                        let backup = error
                            .file
                            .keep()
                            .map(|(_, path)| path)
                            .map_err(|error| error.error);
                        message.push_str(&format!(
                            "; could not restore {}: {}",
                            path.display(),
                            error.error
                        ));
                        match backup {
                            Ok(backup) => {
                                message.push_str(&format!(" (original at {})", backup.display()))
                            }
                            Err(error) => {
                                message.push_str(&format!(" (could not keep backup: {error})"))
                            }
                        }
                    }
                }
                return Err(message.into());
            }
            replaced.push((path, original));
        }
        Ok(())
    }
}

// Keep the OS lock through validation and the atomic write so simultaneous
// CLI content edits cannot overwrite one another. Closing the file releases the lock.
pub(crate) fn lock(root: &Path) -> Result<File> {
    let mut hash = DefaultHasher::new();
    root.hash(&mut hash);
    let lock = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(std::env::temp_dir().join(format!("radio-import-{:016x}.lock", hash.finish())))?;
    lock.try_lock()
        .map_err(|error| format!("{}: content lock: {error}", root.display()))?;
    Ok(lock)
}
