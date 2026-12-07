use std::{io, process::Stdio, str::FromStr};

use crate::{file_name::FileName, op_bin, op_item::OpItem};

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
    pub fn field(&self) -> &str {
        &self.field
    }

    /// The file's name in 1Password, or `None` if the field doesn't exist yet (but the item does).
    pub fn file_name(&self) -> io::Result<Option<FileName>> {
        match self.read_attribute("type") {
            Ok(file_kind) if file_kind == "file" => {
                let name = self.read_attribute("name")?;
                name.parse().map(Some).map_err(io::Error::other)
            }
            Ok(other_kind) => {
                let msg = format!("field {:?} is a {other_kind} field, not a file", self.field);
                Err(io::Error::other(msg))
            }
            // Only a missing field is recoverable; report any other failure (e.g. network).
            Err(read_err) => {
                if self.item_has_field()? {
                    Err(read_err)
                } else {
                    Ok(None)
                }
            }
        }
    }

    /// The field's `attribute` (e.g. `type` or `name`). On failure, the error holds `op`'s message
    /// instead of it being printed, since the caller may recover (e.g. if the field doesn't exist
    /// yet).
    fn read_attribute(&self, attribute: &str) -> io::Result<String> {
        let uri = format!("{}?attribute={attribute}", self.uri);
        op_bin::run_with_stderr(&["read", "--no-newline", &uri], Stdio::piped())
    }

    /// Whether the ref's item has the field, per `op item get`. Fails (with `op`'s error printed)
    /// if the item can't be fetched, e.g. because it doesn't exist.
    fn item_has_field(&self) -> io::Result<bool> {
        let item = OpItem::get(&self.vault, &self.item)?;
        Ok(item.has_field(self.section.as_deref(), &self.field))
    }

    /// Uses `--out-file` rather than stdout, which `op` (2.30.3) corrupts for non-UTF-8 files:
    /// invalid bytes come out as U+FFFD. `--out-file` also creates the file as 0600.
    pub fn read_to(&self, path: &str) -> io::Result<()> {
        op_bin::run(&["read", "--out-file", path, &self.uri])?;
        Ok(())
    }

    pub fn write_from(&self, path: &str) -> io::Result<()> {
        let Self { item, vault, .. } = self;
        let assignment = &self.file_assignment(path);
        op_bin::run(&["item", "edit", item, "--vault", vault, assignment])?;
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
