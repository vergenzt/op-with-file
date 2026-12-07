use std::io;

use serde::Deserialize;

use crate::op_bin;

/// The parts of an item (from `op item get --format json`) needed to find a field.
#[derive(Deserialize)]
pub struct OpItem {
    #[serde(default)]
    fields: Vec<Field>,
    #[serde(default)]
    files: Vec<Field>,
}

/// A field (with a `label`) or file (with a `name`).
#[derive(Deserialize)]
struct Field {
    id: String,
    #[serde(alias = "name")]
    label: Option<String>,
    section: Option<Section>,
}

#[derive(Deserialize)]
struct Section {
    id: String,
    label: Option<String>,
}

impl OpItem {
    /// Fails (with `op`'s error printed) if the item can't be fetched, e.g. because it doesn't
    /// exist.
    pub fn get(vault: &str, item: &str) -> io::Result<Self> {
        let json = op_bin::run(&["item", "get", item, "--vault", vault, "--format=json"])?;
        serde_json::from_str(&json).map_err(io::Error::other)
    }

    /// Whether any of the item's fields or files is `field`, matched as `op read` does: by
    /// label/name or ID, case-insensitively, in `section` (by label or ID) if given, else in any
    /// section.
    pub fn has_field(&self, section: Option<&str>, field: &str) -> bool {
        let is = |name: &str, id: &str, label: Option<&str>| {
            id.eq_ignore_ascii_case(name) || label.is_some_and(|l| l.eq_ignore_ascii_case(name))
        };
        self.fields.iter().chain(&self.files).any(|f| {
            is(field, &f.id, f.label.as_deref())
                && section.is_none_or(|want| {
                    f.section
                        .as_ref()
                        .is_some_and(|s| is(want, &s.id, s.label.as_deref()))
                })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_fields_and_files_like_op_read() {
        // Shaped like `op item get --format json` output (values omitted).
        let item: OpItem = serde_json::from_str(
            r#"{
                "fields": [{"id": "username", "type": "STRING", "label": "username"}],
                "files": [
                    {"id": "fileid1", "name": "f1", "section": {"id": "Section_a"}},
                    {"id": "fileid2", "name": "f.2", "section": {"id": "Section_b", "label": "sec.1"}}
                ]
            }"#,
        )
        .unwrap();
        for (section, field) in [
            (None, "username"),
            (None, "USERNAME"),
            (None, "f1"),
            (None, "F1"),
            (None, "fileid1"),
            (Some("Section_a"), "f1"),
            (None, "f.2"),
            (Some("SEC.1"), "F.2"),
            (Some("Section_b"), "f.2"),
            (Some("sec.1"), "fileid2"),
        ] {
            assert!(item.has_field(section, field), "{section:?} {field}");
        }
        for (section, field) in [
            (None, "new"),
            (Some("sec.1"), "f1"),
            (Some("Section_a"), "username"),
            (Some("sec.1"), "username"),
            (Some("new"), "f.2"),
        ] {
            assert!(!item.has_field(section, field), "{section:?} {field}");
        }
    }
}
