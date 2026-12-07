use std::{io, process::exit};

use args::Args;
use op_file::OpFile;
use temp_dir::TempDir;

mod args;
mod file_var;
mod op_file;
mod op_ref;
mod temp_dir;

const USAGE: &str = "usage: op-with-file [-e OP_FILE] <op_file_ref> -- CMD [ARG...]";

fn main() {
    let args = Args::parse(lexopt::Parser::from_env()).unwrap_or_else(|e| {
        eprintln!("op-with-file: {e}\n{USAGE}");
        exit(2);
    });
    // Keep running (and clean up) on SIGINT/SIGTERM/SIGHUP; the child still receives terminal signals.
    ctrlc::set_handler(|| {}).expect("signal handler");

    let exit_code = run(&args).unwrap_or_else(|e| {
        eprintln!("op-with-file: {e}");
        1
    });
    exit(exit_code);
}

fn run(args: &Args) -> io::Result<i32> {
    let dir = TempDir::create()?;
    let file = OpFile::fetch(&args.fileref, &dir)?;
    let exit_code = args.run_command(file.path())?;
    file.write_back_if_modified()?;
    Ok(exit_code)
} // `dir` is deleted here, including on error.
