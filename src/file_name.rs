use std::{fmt, path::Path, str::FromStr};

/// A plain file name: one non-empty path component other than `.` or `..`, so it can be safely
/// joined to a directory without escaping it.
#[derive(Debug, PartialEq)]
pub struct FileName(String);

impl FromStr for FileName {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, String> {
        if Path::new(name).file_name() != Some(name.as_ref()) {
            Err(format!("unsafe file name: {name:?}"))?
        }
        Ok(FileName(name.into()))
    }
}

impl fmt::Display for FileName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_names_that_could_escape_a_dir() {
        for name in ["f", "f.json", ".hidden", "...", "a b", "a\\b"] {
            assert_eq!(name.parse::<FileName>().unwrap().to_string(), name);
        }
        for name in ["", ".", "..", "/", "a/b", "/a", "a/", "../a", "./a", "a/.."] {
            assert!(name.parse::<FileName>().is_err(), "{name:?}");
        }
    }
}
