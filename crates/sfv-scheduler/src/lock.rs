use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use fs2::FileExt;

use crate::SchedulerError;

/// Cross-process advisory OS file lock preventing concurrent desktop and CLI scans.
#[derive(Debug)]
pub struct ScanLock {
    file: File,
    path: PathBuf,
}

impl ScanLock {
    pub fn try_acquire(path: &Path) -> Result<Self, SchedulerError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(path)?;

        match file.try_lock_exclusive() {
            Ok(()) => {
                // Best-effort diagnostic PID marker while holding exclusive lock.
                let _ = file.set_len(0);
                let _ = writeln!(file, "pid={}", std::process::id());
                Ok(Self {
                    file,
                    path: path.to_path_buf(),
                })
            }
            Err(err) if is_lock_contended(&err) => {
                Err(SchedulerError::LockHeld(path.display().to_string()))
            }
            Err(err) => Err(SchedulerError::Io(err)),
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for ScanLock {
    fn drop(&mut self) {
        // Best-effort unlock via fs2 before closing the underlying file descriptor.
        let _ = FileExt::unlock(&self.file);
    }
}

fn is_lock_contended(err: &std::io::Error) -> bool {
    if err.kind() == std::io::ErrorKind::WouldBlock
        || err.kind() == fs2::lock_contended_error().kind()
    {
        return true;
    }
    matches!(err.raw_os_error(), Some(32 | 33))
}
