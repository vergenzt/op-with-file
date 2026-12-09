use lexopt::prelude::*;

use crate::{op_file_var::OpFileVar, op_ref::OpRef};

pub struct Args {
    pub filevar: OpFileVar,
    pub fileref: OpRef,
    pub cmd_bin: String,
    pub cmd_args: Vec<String>,
}

impl Args {
    /// Parses `[-e NAME] <op_file_ref> [-e NAME] [--] CMD [ARG...]`.
    ///
    /// Returns `None` if help was requested via `-h`/`--help`.
    pub fn parse(mut parser: lexopt::Parser) -> Result<Option<Self>, lexopt::Error> {
        let mut filevar = None;
        let mut fileref = None;
        let mut cmd_bin = None;
        let mut cmd_args = vec![];
        while let Some(arg) = parser.next()? {
            match arg {
                Short('h') | Long("help") => return Ok(None),
                Short('e') | Long("envvar") if filevar.is_none() => {
                    filevar = Some(parser.value()?.string()?.parse()?)
                }
                Value(op_ref) if fileref.is_none() => fileref = Some(op_ref.string()?.parse()?),
                Value(cmd_bin_val) => {
                    cmd_bin = Some(cmd_bin_val.string()?);
                    for arg in parser.raw_args()? {
                        cmd_args.push(arg.string()?);
                    }
                }
                _ => Err(arg.unexpected())?,
            }
        }
        Ok(Some(Args {
            filevar: filevar.unwrap_or_default(),
            fileref: fileref.ok_or("missing <op_file_ref>")?,
            cmd_bin: cmd_bin.ok_or("missing CMD")?,
            cmd_args,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Result<Args, lexopt::Error> {
        Args::parse(lexopt::Parser::from_args(args)).map(|a| a.expect("not help"))
    }

    #[test]
    fn help() {
        for args in [
            &["-h"][..],
            &["--help"],
            &["-e", "X", "--help", "op://V/I/f", "cmd"],
        ] {
            assert!(
                Args::parse(lexopt::Parser::from_args(args))
                    .unwrap()
                    .is_none(),
                "{args:?}"
            );
        }
        // After CMD, `--help` belongs to CMD.
        let parsed = parse_args(&["op://V/I/f", "cmd", "--help"]).unwrap();
        assert_eq!(parsed.cmd_args, ["--help"]);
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
            assert_eq!(
                parsed.filevar,
                "X".parse::<OpFileVar>().unwrap(),
                "{args:?}"
            );
            assert_eq!(
                parsed.fileref,
                "op://V/I/f".parse::<OpRef>().unwrap(),
                "{args:?}"
            );
            assert_eq!(parsed.cmd_bin, "cmd", "{args:?}");
            assert!(parsed.cmd_args.is_empty(), "{args:?}");
        }
    }

    #[test]
    fn defaults_to_op_file() {
        let parsed = parse_args(&["op://V/I/f", "cmd"]).unwrap();
        assert_eq!(parsed.filevar.name, "OP_FILE");
    }

    #[test]
    fn args_after_cmd_are_not_parsed() {
        let parsed = parse_args(&["op://V/I/f", "cmd", "-e", "X", "--", "-x"]).unwrap();
        assert_eq!(parsed.filevar, OpFileVar::default());
        assert_eq!(parsed.cmd_bin, "cmd");
        assert_eq!(parsed.cmd_args, ["-e", "X", "--", "-x"]);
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
