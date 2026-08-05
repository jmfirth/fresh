# Workspace Doctor

Run **Workspace Doctor** from the command palette to inspect the environment
Fresh will use for the active file.

Doctor is read-only. It does not install packages or execute language servers.
It reports:

- the active local, SSH, or container authority;
- workspace root, trust, and environment-overlay state;
- the active buffer's detected language;
- configured language servers for that language and universal servers;
- configured formatter and on-save tools; and
- a remediation command when a missing tool has a known installation path.

Executable checks use the same authority-aware probe as LSP startup. If Fresh
is attached to a devcontainer or SSH host, Doctor checks that environment's
`PATH`, not the host process's `PATH`. This makes it useful for diagnosing the
common case where a tool works in one shell but is absent from the environment
where Fresh actually launches it.

Press `r` to repeat the checks after changing an environment and `q` to close
the view.

Doctor intentionally focuses on the active language instead of listing every
built-in language configuration. Open a representative source file before
running it.
