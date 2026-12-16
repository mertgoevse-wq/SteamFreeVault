use std::path::{Path, PathBuf};

use directories::ProjectDirs;

use crate::error::CoreError;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub config_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub backups_dir: PathBuf,
    pub db_path: PathBuf,
    pub scan_lock_path: PathBuf,
    pub is_portable: bool,
}

impl AppPaths {
    pub fn resolve() -> Result<Self, CoreError> {
        if let Ok(custom_root) = std::env::var("SFV_DATA_DIR") {
            let root = PathBuf::from(custom_root);
            return Self::from_root(&root, false);
        }

        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                if exe_dir.join("portable.marker").exists() {
                    let portable_data = exe_dir.join("data");
                    return Self::from_root(&portable_data, true);
                }
            }
        }

        let proj_dirs = ProjectDirs::from("com", "SteamFreeVault", "SteamFreeVault")
            .ok_or_else(|| CoreError::DirectoryResolution("ProjectDirs unavailable".to_string()))?;

        let data_dir = proj_dirs.data_local_dir().to_path_buf();
        let config_dir = proj_dirs.config_dir().to_path_buf();
        let logs_dir = data_dir.join("logs");
        let backups_dir = data_dir.join("backups");
        let db_path = data_dir.join("steamfreevault.db");
        let scan_lock_path = data_dir.join("scan.lock");

        let paths = Self {
            data_dir,
            config_dir,
            logs_dir,
            backups_dir,
            db_path,
            scan_lock_path,
            is_portable: false,
        };
        paths.ensure_dirs()?;
        Ok(paths)
    }

    pub fn from_root(root: &Path, is_portable: bool) -> Result<Self, CoreError> {
        let paths = Self {
            data_dir: root.to_path_buf(),
            config_dir: root.join("config"),
            logs_dir: root.join("logs"),
            backups_dir: root.join("backups"),
            db_path: root.join("steamfreevault.db"),
            scan_lock_path: root.join("scan.lock"),
            is_portable,
        };
        paths.ensure_dirs()?;
        Ok(paths)
    }

    pub fn ensure_dirs(&self) -> Result<(), CoreError> {
        for dir in [
            &self.data_dir,
            &self.config_dir,
            &self.logs_dir,
            &self.backups_dir,
        ] {
            std::fs::create_dir_all(dir).map_err(|err| {
                CoreError::DirectoryResolution(format!("{}: {err}", dir.display()))
            })?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_root_creates_expected_subdirectories() {
        let tmp = tempfile::tempdir().unwrap();
        let paths = AppPaths::from_root(tmp.path(), true).unwrap();
        assert!(paths.is_portable);
        assert!(paths.data_dir.exists());
        assert!(paths.config_dir.exists());
        assert!(paths.logs_dir.exists());
        assert!(paths.backups_dir.exists());
        assert_eq!(paths.db_path, tmp.path().join("steamfreevault.db"));
    }
}
