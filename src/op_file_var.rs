use std::str::FromStr;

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
    pub fn subst_all(&self, args: &[String], value: &str) -> Vec<String> {
        args.iter().map(|arg| self.subst(arg, value)).collect()
    }

    /// Replaces each `${NAME}` or `$NAME` in `arg` with `value`. Unbraced, it must end at a word
    /// boundary: `$NAME2` and `$NAME_X` are left alone.
    pub fn subst(&self, arg: &str, value: &str) -> String {
        let mut result = String::new();
        let mut rest = arg;
        // Copy up to each `$`, then either the value (if our placeholder follows) or the `$` itself.
        while let Some(dollar) = rest.find('$') {
            result.push_str(&rest[..dollar]);
            rest = &rest[dollar + 1..];
            match self.placeholder_len(rest) {
                Some(len) => {
                    result.push_str(value);
                    rest = &rest[len..];
                }
                None => result.push('$'),
            }
        }
        result.push_str(rest);
        result
    }

    /// Length of the `{NAME}` or `NAME` (not followed by a name char) that `s` starts with, if any.
    fn placeholder_len(&self, s: &str) -> Option<usize> {
        let name = &self.name;
        let braced = format!("{{{name}}}");
        let byte_after_name = s.as_bytes().get(name.len());
        if s.starts_with(&braced) {
            Some(braced.len())
        } else if s.starts_with(name.as_str())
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
            assert_eq!(var.subst(arg, "P"), expected, "{arg:?}");
        }
    }

    #[test]
    fn substitute_does_not_rescan_inserted_value() {
        let var: OpFileVar = "A".parse().unwrap();
        assert_eq!(var.subst("${A}", "/tmp/$A"), "/tmp/$A");
    }
}
