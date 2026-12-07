use std::{fs, io, path::Path};

use crate::op_ref::OpRef;

/// A file fetched from 1Password into a temp dir, named as it is in 1Password.
pub struct OpFile<'a> {
    pub fileref: &'a OpRef,
    pub path: String,
    /// `None` if the field doesn't exist yet (so no file was fetched).
    original: Option<Vec<u8>>,
}

impl<'a> OpFile<'a> {
    /// Fetches the file, or if the field doesn't exist yet, leaves its path (named after the
    /// field) for CMD to create.
    pub fn fetch(fileref: &'a OpRef, dir: &Path) -> io::Result<Self> {
        let (path, original) = match fileref.file_name()? {
            Some(name) => {
                let path = temp_path(dir, &name)?;
                fileref.read_to(&path)?;
                let original = fs::read(&path)?;
                (path, Some(original))
            }
            None => {
                eprintln!(
                    "op-with-file: field {:?} doesn't exist yet",
                    fileref.field()
                );
                (temp_path(dir, fileref.field())?, None)
            }
        };
        Ok(OpFile {
            fileref,
            path,
            original,
        })
    }

    /// Writes the file back if it was modified, or created for a new field.
    pub fn write_back_if_modified(&self) -> io::Result<()> {
        let current = match fs::read(&self.path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound && self.original.is_none() => {
                return Ok(());
            }
            result => result?,
        };
        if Some(&current) != self.original.as_ref() {
            self.fileref.write_from(&self.path)?;
        }
        Ok(())
    }
}

/// The path for file `name` in `dir`, provided it's a plain file name that can't escape `dir`.
fn temp_path(dir: &Path, name: &str) -> io::Result<String> {
    if Path::new(name).file_name() != Some(name.as_ref()) {
        let msg = format!("unsafe file name: {name:?}");
        return Err(io::Error::other(msg));
    }
    let path = dir.join(name).into_os_string().into_string();
    path.map_err(|p| io::Error::other(format!("non-UTF-8 temp path: {p:?}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_path_rejects_names_that_escape_dir() {
        let dir = Path::new("/tmp/d");
        for name in ["f", "f.json", ".hidden", "...", "a b", "a\\b"] {
            assert_eq!(temp_path(dir, name).unwrap(), format!("/tmp/d/{name}"));
        }
        for name in ["", ".", "..", "/", "a/b", "/a", "a/", "../a", "./a", "a/.."] {
            assert!(temp_path(dir, name).is_err(), "{name:?}");
        }
    }
}
