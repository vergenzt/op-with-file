# op-with-file

```
usage: op-with-file <op_file_ref> [...] -- CMD [ARG...]

Use 1Password as a secure, synchronized backing store to wrap commands which
ordinarily store files on disk.

Each `<op_file_ref>` should be a 1Password secret reference to a file-type field. The item must
already exist, but the field does not have to.
See: https://www.1password.dev/cli/secret-references

Runs three steps:
 1. Fetches the file(s) identified by the op secret ref(s) into a temp dir, and assigns the paths of
    those files to envvars `OP_FILE_<filename>`.
 2. Runs the given command and args, with `$OP_FILE_<filename>` substituted for the filenames
    (so CMD doesn't have to be a shell) in addition to being passed in the environment.
 3. If any of the files are modified, writes the modified files back to their 1Password items, then
    securely deletes the files.

This tool relies on the `op` CLI to interface with 1Password. It must be available on `$PATH`,
support the `op read` and `op edit` subcommands, and must be authenticated via the environment
before invocation of this command.
```

## LLM disclosure

The design and this readme were authored by me, the human. The implementation will be drafted by LLM with thorough review/revision by me to finalize it and ensure it meets my standards.
