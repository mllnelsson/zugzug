# Zug Zug
Ready to work

A CLI for running automated, headless agents.

```
cargo install --path .
zugzug init ~/my-workspace
```

`init` creates a workspace for your agents, playbooks, skills and connections, with an empty
knowledge base in [OKF](https://github.com/open-knowledge-format/open-knowledge-format). It
also sets `ZUGZUG_WORKSPACE` in your `.zshrc` or `.bashrc`. Keep the workspace in a private
repo of its own.

## Managed files

Some files in your workspace are managed by zugzug, such as `skills/okf/`. They are listed in
`zugzug.toml`.

> [!WARNING]
> `zugzug update` replaces managed files, so changes you make to them are lost. Put your own
> rules in the workspace's `CLAUDE.md` or in a skill of your own.

To update, install the new version of zugzug and run `zugzug update`. It never touches your
own files, and it stops if a managed file has changes that you have not committed.

## Status

Running agents is not implemented yet.
