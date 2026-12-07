use std::{
    fs::Permissions,
    io,
    os::unix::fs::PermissionsExt,
    process::{Command, exit},
};

use args::Args;
use op_file::OpFile;
use tempfile::TempDir;

use crate::op_file_var::OpFileVar;

mod args;
mod op_bin;
mod op_file;
mod op_file_var;
mod op_item;
mod op_ref;

const USAGE: &str = "usage: op-with-file [-e OP_FILE] <op_file_ref> -- CMD [ARG...]";

fn main() {
    let args = Args::parse(lexopt::Parser::from_env()).unwrap_or_else(|e| {
        eprintln!("op-with-file: {e}\n{USAGE}");
        exit(2);
    });
    // Keep running (and clean up) on SIGINT/SIGTERM/SIGHUP; the child still receives terminal signals.
    ctrlc::set_handler(|| {}).expect("signal handler");

    let exit_code = run_with_file(&args).unwrap_or_else(|e| {
        eprintln!("op-with-file: {e}");
        1
    });
    exit(exit_code);
}

fn run_with_file(args: &Args) -> io::Result<i32> {
    let Args {
        filevar: filevar @ OpFileVar { name },
        fileref,
        cmd,
        cmd_args,
    } = args;
    let tmpdir = tmpdir()?;
    let dir = tmpdir.path();
    let file @ OpFile { path, .. } = &OpFile::fetch(fileref, dir)?;
    let status = Command::new(cmd)
        .args(filevar.subst_all(cmd_args, path))
        .env(name, path)
        .status()?;
    file.write_back_if_modified()?;
    Ok(status.code().unwrap_or(1))
} // `dir` is deleted here, including on error.

fn tmpdir() -> io::Result<TempDir> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("op-with-file-");
    builder.permissions(Permissions::from_mode(0o700));
    builder.tempdir()
}
