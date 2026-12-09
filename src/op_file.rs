use std::{fs, fs::Permissions, io, os::unix::fs::PermissionsExt};

use tempfile::TempDir;

use crate::{file_name::FileName, op_ref::OpRef};

/// A file fetched from 1Password into its own temp dir, named as it is in 1Password. The dir is
/// deleted when this is dropped.
pub struct OpFile<'a> {
    pub fileref: &'a OpRef,
    pub path: String,
    initial_contents: Option<Vec<u8>>,
    /// TempDir ref stored to extend its lifetime
    #[allow(dead_code)]
    tmpdir: TempDir,
}

impl<'a> OpFile<'a> {
    /// Fetches the file, or if the field doesn't exist yet, leaves its path (named after the
    /// field) for CMD to create.
    pub fn fetch(fileref: &'a OpRef) -> io::Result<Self> {
        let (name, exists) = match fileref.file_name()? {
            Some(name) => (name, true),
            None => {
                let field = fileref.field();
                eprintln!("op-with-file: field {field:?} doesn't exist yet");
                (field.parse::<FileName>().map_err(io::Error::other)?, false)
            }
        };
        let tmpdir = private_tmpdir()?;
        let dir = tmpdir.path().to_str();
        let dir = dir.ok_or_else(|| io::Error::other("non-UTF-8 temp dir"))?;
        let path = format!("{dir}/{name}");
        let initial_contents = if exists {
            fileref.read_to(&path)?;
            Some(fs::read(&path)?)
        } else {
            None
        };
        Ok(OpFile {
            fileref,
            path,
            initial_contents,
            tmpdir,
        })
    }

    /// Writes the file back if it was modified, or created for a new field.
    pub fn write_back_if_modified(&self) -> io::Result<()> {
        let current_contents = match fs::read(&self.path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound && self.initial_contents.is_none() => {
                return Ok(());
            }
            result => result?,
        };
        if Some(&current_contents) != self.initial_contents.as_ref() {
            self.fileref.write_from(&self.path)?;
        }
        Ok(())
    }
}

/// A new private temp dir, deleted on drop.
fn private_tmpdir() -> io::Result<TempDir> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("op-with-file-");
    builder.permissions(Permissions::from_mode(0o700));
    builder.tempdir()
}
