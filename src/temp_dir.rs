use std::{
    env, fs, io,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
};

/// A private (0700) temp dir, deleted on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn create() -> io::Result<Self> {
        let path = env::temp_dir().join(format!("op-with-file-{}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&path)?;
        Ok(TempDir(path))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
