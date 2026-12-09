use std::{
    io,
    process::{Command, exit},
};

use args::Args;
use op_file::OpFile;

mod args;
mod file_name;
mod op_bin;
mod op_file;
mod op_file_var;
mod op_item;
mod op_ref;

const HELP: &str = include_str!("help.txt");

fn main() {
    let parsed = Args::parse(lexopt::Parser::from_env()).unwrap_or_else(|e| {
        let usage = HELP.lines().next().unwrap_or_default();
        eprintln!("op-with-file: {e}\n{usage}\nTry 'op-with-file --help' for more information.");
        exit(2);
    });
    let Some(args) = parsed else {
        print!("{HELP}");
        exit(0);
    };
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
        filevar,
        fileref,
        cmd_bin,
        cmd_args,
    } = args;
    let file = OpFile::fetch(fileref)?;
    let status = Command::new(cmd_bin)
        .args(filevar.subst_all(cmd_args, &file.path))
        .env(&filevar.name, &file.path)
        .status()?;
    file.write_back_if_modified()?;
    Ok(status.code().unwrap_or(1))
}
