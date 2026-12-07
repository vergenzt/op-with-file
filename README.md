# op-with-file

```
usage: op-with-file [-e OP_FILE] <op_file_ref> -- CMD [ARG...]

Use 1Password as a secure, synchronized backing store to wrap commands which
ordinarily work with files on disk.

`<op_file_ref>` should be a 1Password secret reference to a file-type field. The item must
already exist, but the field does not have to.
See: https://www.1password.dev/cli/secret-references

Runs three steps:
 1. Fetches the file identified by the op secret ref into a temp dir (keeping its 1Password file
    name), and assigns its path to envvar `NAME` (default: `OP_FILE`).
 2. Runs the given command, with `$NAME` (or `${NAME}`) in its args substituted for the file path
    (so CMD doesn't have to be a shell) in addition to being passed in the environment.
 3. If the file was modified, writes it back to its 1Password item, then securely deletes it.

To use multiple files, nest invocations of `op-with-file` with distinct `--envvar` names.

This tool relies on the `op` CLI to interface with 1Password. It must be available on `$PATH`,
support the `op read` and `op item edit` subcommands, and must be authenticated via the environment
before invocation of this command.
```

## LLM disclosure

The design and this readme were authored by me, the human. The implementation will be drafted by LLM with thorough review/revision by me to finalize it and ensure it meets my standards.
