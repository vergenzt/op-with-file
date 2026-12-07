use std::{ffi::OsString, io, process::Command};

use lexopt::prelude::*;

use crate::{file_var::FileVar, op_ref::OpRef};

pub struct Args {
    pub filevar: FileVar,
    pub fileref: OpRef,
    pub cmd: OsString,
    pub cmd_args: Vec<OsString>,
}

impl Args {
    /// Parses `[-e NAME] <op_file_ref> [-e NAME] [--] CMD [ARG...]`.
    pub fn parse(mut parser: lexopt::Parser) -> Result<Self, lexopt::Error> {
        let mut filevar = None;
        let mut fileref = None;
        let cmd = loop {
            let Some(arg) = parser.next()? else {
                Err(if fileref.is_none() {
                    "missing <op_file_ref>"
                } else {
                    "missing CMD"
                })?
            };
            match arg {
                Short('e') | Long("envvar") if filevar.is_none() => {
                    filevar = Some(parser.value()?.string()?.parse()?)
                }
                Value(v) if fileref.is_none() => fileref = Some(v.string()?.parse()?),
                Value(cmd) => break cmd,
                _ => Err(arg.unexpected())?,
            }
        };
        // Everything after CMD is its own, even if it looks like one of our options.
        let cmd_args = parser.raw_args()?.collect();
        Ok(Args {
            filevar: filevar.unwrap_or_default(),
            fileref: fileref.expect("CMD is only accepted after <op_file_ref>"),
            cmd,
            cmd_args,
        })
    }

    /// Runs CMD with `$NAME` replaced by `path` in its args (not CMD itself), and `NAME=path` in
    /// its environment.
    pub fn run_command(&self, path: &str) -> io::Result<i32> {
        let status = Command::new(&self.cmd)
            .args(
                self.cmd_args
                    .iter()
                    .map(|arg| self.filevar.substitute(arg, path)),
            )
            .env(self.filevar.name(), path)
            .status()?;
        Ok(status.code().unwrap_or(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Result<Args, lexopt::Error> {
        Args::parse(lexopt::Parser::from_args(args))
    }

    #[test]
    fn envvar_forms_and_positions() {
        for args in [
            &["-e", "X", "op://V/I/f", "cmd"][..],
            &["op://V/I/f", "-eX", "cmd"],
            &["--envvar=X", "op://V/I/f", "--", "cmd"],
            &["op://V/I/f", "--envvar", "X", "--", "cmd"],
        ] {
            let parsed = parse_args(args).unwrap();
            assert_eq!(parsed.filevar, "X".parse::<FileVar>().unwrap(), "{args:?}");
            assert_eq!(
                parsed.fileref,
                "op://V/I/f".parse::<OpRef>().unwrap(),
                "{args:?}"
            );
            assert_eq!(parsed.cmd, "cmd", "{args:?}");
        }
    }

    #[test]
    fn defaults_to_op_file() {
        let parsed = parse_args(&["op://V/I/f", "cmd"]).unwrap();
        assert_eq!(parsed.filevar.name(), "OP_FILE");
    }

    #[test]
    fn args_after_cmd_are_not_parsed() {
        let parsed = parse_args(&["op://V/I/f", "cmd", "-e", "X", "--", "-x"]).unwrap();
        assert_eq!(parsed.filevar, FileVar::default());
        assert_eq!(parsed.cmd_args, ["-e", "X", "--", "-x"]);
    }

    #[test]
    fn cmd_itself_is_not_substituted() {
        // If `$OP_FILE` were substituted, this would run `true` and succeed.
        let parsed = parse_args(&["op://V/I/f", "$OP_FILE"]).unwrap();
        assert!(parsed.run_command("/usr/bin/true").is_err());
    }

    #[test]
    fn rejects_bad_args() {
        for args in [
            &[][..],
            &["op://V/I/f"],
            &["op://V/I/f", "--"],
            &["-e", "X"],
            &["op://V/I/f", "-e"],
            &["-e", "A", "-e", "B", "op://V/I/f", "cmd"],
            &["-x", "op://V/I/f", "cmd"],
        ] {
            assert!(parse_args(args).is_err(), "{args:?}");
        }
    }
}
