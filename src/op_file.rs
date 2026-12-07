use std::{fs, io};

use crate::{op_ref::OpRef, temp_dir::TempDir};

/// A file fetched from 1Password into a temp dir, named as it is in 1Password.
pub struct OpFile<'a> {
    fileref: &'a OpRef,
    path: String,
    original: Vec<u8>,
}

impl<'a> OpFile<'a> {
    pub fn fetch(fileref: &'a OpRef, dir: &TempDir) -> io::Result<Self> {
        let name = fileref.read_name()?;
        if name.is_empty() || name == "." || name == ".." || name.contains('/') {
            let msg = format!("unsafe file name in 1Password: {name:?}");
            return Err(io::Error::other(msg));
        }
        let path = dir.path().join(&name).into_os_string().into_string();
        let path = path.map_err(|p| io::Error::other(format!("non-UTF-8 temp path: {p:?}")))?;
        fileref.read_to(&path)?;
        let original = fs::read(&path)?;
        Ok(OpFile {
            fileref,
            path,
            original,
        })
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn write_back_if_modified(&self) -> io::Result<()> {
        if fs::read(&self.path)? != self.original {
            self.fileref.write_from(&self.path)?;
        }
        Ok(())
    }
}
