use std::{
    io,
    process::{Command, Stdio},
    str::FromStr,
};

/// A 1Password secret reference `op://vault/item/[section/]field`, minus any `?query`
/// (we always read the file's name, then its content).
#[derive(Debug, PartialEq)]
pub struct OpRef {
    uri: String,
    vault: String,
    item: String,
    section: Option<String>,
    field: String,
}

impl FromStr for OpRef {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let invalid = || format!("invalid ref (expected op://vault/item/[section/]field): {s}");
        let uri = s.split('?').next().unwrap();
        let parts: Vec<&str> = uri
            .strip_prefix("op://")
            .ok_or_else(invalid)?
            .split('/')
            .collect();
        if parts.iter().any(|part| part.is_empty()) {
            Err(invalid())?
        }
        // The only characters 1Password allows in refs; anything else must be referenced by ID.
        let is_allowed = |c: char| c.is_ascii_alphanumeric() || "-_. ".contains(c);
        for part in &parts {
            if let Some(c) = part.chars().find(|&c| !is_allowed(c)) {
                Err(format!(
                    "invalid character '{c}' in \"{part}\" in ref {s}: 1Password refs only allow \
                     letters, digits, '-', '_', '.' and spaces (use the ID instead)"
                ))?
            }
        }
        let (vault, item, section, field) = match parts[..] {
            [vault, item, field] => (vault, item, None, field),
            [vault, item, section, field] => (vault, item, Some(section), field),
            _ => Err(invalid())?,
        };
        Ok(OpRef {
            uri: uri.into(),
            vault: vault.into(),
            item: item.into(),
            section: section.map(Into::into),
            field: field.into(),
        })
    }
}

impl OpRef {
    /// The file's name in 1Password.
    pub fn read_name(&self) -> io::Result<String> {
        op(&[
            "read",
            "--no-newline",
            &format!("{}?attribute=name", self.uri),
        ])
    }

    pub fn read_to(&self, path: &str) -> io::Result<()> {
        op(&["read", "--out-file", path, &self.uri])?;
        Ok(())
    }

    pub fn write_from(&self, path: &str) -> io::Result<()> {
        let assignment = self.file_assignment(path);
        op(&[
            "item",
            "edit",
            &self.item,
            "--vault",
            &self.vault,
            &assignment,
        ])?;
        Ok(())
    }

    /// The `op item edit` assignment `[section.]field[file]=path`. Of the characters a ref allows,
    /// only `.` needs escaping in assignment names.
    fn file_assignment(&self, path: &str) -> String {
        let escape = |name: &str| name.replace('.', "\\.");
        let section = self
            .section
            .as_deref()
            .map(|s| escape(s) + ".")
            .unwrap_or_default();
        format!("{section}{}[file]={path}", escape(&self.field))
    }
}

/// Runs `op` (leaving stdin/stderr attached for prompts and errors) and returns its stdout.
fn op(args: &[&str]) -> io::Result<String> {
    let output = Command::new("op")
        .args(args)
        .stdin(Stdio::inherit())
        .stderr(Stdio::inherit())
        .output()?;
    if !output.status.success() {
        let msg = format!("`op {}` failed", args[..2].join(" "));
        return Err(io::Error::other(msg));
    }
    String::from_utf8(output.stdout).map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let r: OpRef = "op://My Vault/item-1/sec.1/f_2.json?attribute=name"
            .parse()
            .unwrap();
        assert_eq!(r.uri, "op://My Vault/item-1/sec.1/f_2.json");
        assert_eq!((&*r.vault, &*r.item), ("My Vault", "item-1"));
        assert_eq!(
            (r.section.as_deref(), &*r.field),
            (Some("sec.1"), "f_2.json")
        );

        let r: OpRef = "op://V/I/f".parse().unwrap();
        assert_eq!((r.section, &*r.field), (None, "f"));
    }

    #[test]
    fn rejects_invalid() {
        for s in [
            "nope",
            "op://V/I",
            "op://V/I/a/b/c",
            "op://V//f",
            "op://V/I/f=x",
            "op://V/I/f\\x",
            "op://V/I/café",
        ] {
            assert!(s.parse::<OpRef>().is_err(), "{s:?}");
        }
    }

    #[test]
    fn invalid_character_error_names_character_and_part() {
        let err = "op://V/I/café".parse::<OpRef>().unwrap_err();
        assert!(
            err.starts_with(r#"invalid character 'é' in "café""#),
            "{err}"
        );
    }

    #[test]
    fn file_assignment_escapes_dots() {
        let r: OpRef = "op://V/I/sec.1/f.json".parse().unwrap();
        assert_eq!(
            r.file_assignment("/tmp/f.json"),
            "sec\\.1.f\\.json[file]=/tmp/f.json"
        );
        let r: OpRef = "op://V/I/f".parse().unwrap();
        assert_eq!(r.file_assignment("/tmp/f"), "f[file]=/tmp/f");
    }
}
