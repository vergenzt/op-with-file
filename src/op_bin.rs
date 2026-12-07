use std::{
    io,
    process::{Command, Stdio},
};

/// Runs `op` (leaving stdin/stderr attached for prompts and errors) and returns its stdout.
pub fn run(args: &[&str]) -> io::Result<String> {
    run_with_stderr(args, Stdio::inherit())
}

/// Runs `op` (leaving stdin attached for prompts) and returns its stdout. If `stderr` is piped
/// rather than inherited, a failure's error holds `op`'s message instead of it being printed.
pub fn run_with_stderr(args: &[&str], stderr: Stdio) -> io::Result<String> {
    let output = Command::new("op")
        .args(args)
        .stdin(Stdio::inherit())
        .stderr(stderr)
        .output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let msg = match stderr.trim() {
            "" => format!("`op {}` failed", args[..2].join(" ")),
            msg => msg.to_string(),
        };
        return Err(io::Error::other(msg));
    }
    String::from_utf8(output.stdout).map_err(io::Error::other)
}
