use std::{
    ffi::{OsStr, OsString},
    os::unix::ffi::{OsStrExt, OsStringExt},
    str::FromStr,
};

/// Envvar name (and `$NAME` placeholder) for the file's path: `[A-Za-z_][A-Za-z0-9_]*`.
#[derive(Debug, PartialEq)]
pub struct OpFileVar {
    pub name: String,
}

impl Default for OpFileVar {
    fn default() -> Self {
        OpFileVar {
            name: "OP_FILE".into(),
        }
    }
}

impl FromStr for OpFileVar {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, String> {
        let starts_ok = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
        if !starts_ok || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            Err(format!("invalid envvar name: {name:?}"))?
        }
        Ok(OpFileVar { name: name.into() })
    }
}

impl OpFileVar {
    /// [`subst`](Self::subst) applied to each of `args`.
    pub fn subst_all(&self, args: &[OsString], value: &str) -> Vec<OsString> {
        args.iter().map(|arg| self.subst(arg, value)).collect()
    }

    /// Replaces each `${NAME}` or `$NAME` in `arg` with `value`. Unbraced, it must end at a word
    /// boundary: `$NAME2` and `$NAME_X` are left alone.
    pub fn subst(&self, arg: &OsStr, value: &str) -> OsString {
        let mut result = Vec::new();
        let mut rest = arg.as_bytes();
        // Copy up to each `$`, then either the value (if our placeholder follows) or the `$` itself.
        while let Some(dollar) = rest.iter().position(|&b| b == b'$') {
            result.extend_from_slice(&rest[..dollar]);
            rest = &rest[dollar + 1..];
            match self.placeholder_len(rest) {
                Some(len) => {
                    result.extend_from_slice(value.as_bytes());
                    rest = &rest[len..];
                }
                None => result.push(b'$'),
            }
        }
        result.extend_from_slice(rest);
        OsString::from_vec(result)
    }

    /// Length of the `{NAME}` or `NAME` (not followed by a name char) that `s` starts with, if any.
    fn placeholder_len(&self, s: &[u8]) -> Option<usize> {
        let name = self.name.as_bytes();
        let braced = format!("{{{}}}", self.name);
        let byte_after_name = s.get(name.len());
        if s.starts_with(braced.as_bytes()) {
            Some(braced.len())
        } else if s.starts_with(name)
            && !byte_after_name.is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
        {
            Some(name.len())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation() {
        for name in ["OP_FILE", "_x", "a1"] {
            assert!(name.parse::<OpFileVar>().is_ok(), "{name:?}");
        }
        for name in ["", "1X", "A-B", "A=B", "$A"] {
            assert!(name.parse::<OpFileVar>().is_err(), "{name:?}");
        }
    }

    #[test]
    fn substitute_respects_word_boundaries() {
        let var: OpFileVar = "A".parse().unwrap();
        let cases = [
            ("$A", "P"),
            ("$A.txt", "P.txt"),
            ("x$A/y", "xP/y"),
            ("$A$A", "PP"),
            ("$$A", "$P"),
            ("$AB", "$AB"),
            ("$A2", "$A2"),
            ("$A_x", "$A_x"),
            ("A", "A"),
            ("${A}", "P"),
            ("${A}BC", "PBC"),
            ("x${A}_2", "xP_2"),
            ("${A}$A", "PP"),
            ("${AB}", "${AB}"),
            ("${A", "${A"),
        ];
        for (arg, expected) in cases {
            assert_eq!(var.subst(OsStr::new(arg), "P"), expected, "{arg:?}");
        }
    }

    #[test]
    fn substitute_does_not_rescan_inserted_value() {
        let var: OpFileVar = "A".parse().unwrap();
        assert_eq!(var.subst(OsStr::new("${A}"), "/tmp/$A"), "/tmp/$A");
    }
}
