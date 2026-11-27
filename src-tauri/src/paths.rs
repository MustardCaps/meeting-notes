use serde::Serialize;
use std::io;
use std::path::{Component, Path, PathBuf};

/// Layout of the app data directory (Tauri's app data dir for the bundle identifier).
///
/// ```text
/// <root>/
///   app.db
///   audio/YYYY/MM/
///   attachments/
///   models/
///   temp/
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPaths {
    pub root: PathBuf,
    pub db: PathBuf,
    pub audio: PathBuf,
    pub attachments: PathBuf,
    pub models: PathBuf,
    pub temp: PathBuf,
}

impl DataPaths {
    pub fn from_root(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Self {
            db: root.join("app.db"),
            audio: root.join("audio"),
            attachments: root.join("attachments"),
            models: root.join("models"),
            temp: root.join("temp"),
            root,
        }
    }

    pub fn ensure_dirs(&self) -> io::Result<()> {
        for dir in [
            &self.root,
            &self.audio,
            &self.attachments,
            &self.models,
            &self.temp,
        ] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }

    /// Deletes a file given by a path relative to `root`. Missing files are ignored.
    /// Rejects absolute paths and `..` so a bad DB value cannot delete anything outside the data dir.
    pub fn remove_relative(&self, relative: &str) -> io::Result<()> {
        let rel = Path::new(relative);
        let safe = rel.components().all(|c| matches!(c, Component::Normal(_)));
        if !safe {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("refusing to delete unsafe path: {relative}"),
            ));
        }
        match std::fs::remove_file(self.root.join(rel)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lays_out_expected_children() {
        let p = DataPaths::from_root("/x/y");
        assert_eq!(p.db, PathBuf::from("/x/y/app.db"));
        assert_eq!(p.audio, PathBuf::from("/x/y/audio"));
        assert_eq!(p.attachments, PathBuf::from("/x/y/attachments"));
        assert_eq!(p.models, PathBuf::from("/x/y/models"));
        assert_eq!(p.temp, PathBuf::from("/x/y/temp"));
    }

    #[test]
    fn creates_dirs_and_refuses_unsafe_removal() {
        let dir = tempfile::tempdir().unwrap();
        let p = DataPaths::from_root(dir.path().join("data"));
        p.ensure_dirs().unwrap();
        assert!(p.temp.is_dir());

        std::fs::write(p.attachments.join("a.png"), b"x").unwrap();
        p.remove_relative("attachments/a.png").unwrap();
        assert!(!p.attachments.join("a.png").exists());

        // Missing file is fine.
        p.remove_relative("attachments/missing.png").unwrap();

        assert!(p.remove_relative("../escape.txt").is_err());
        assert!(p.remove_relative("/etc/passwd").is_err());
    }
}
