# Zug Zug
Ready to work

A CLI for running automated, headless agents.

## Install

You need [Rust](https://rustup.rs), and Linux, macOS or WSL.

```
curl -fsSL https://raw.githubusercontent.com/mllnelsson/zugzug/main/install.sh | sh
zugzug init ~/zugzug-workspace
```

Run the same `curl` command again to update zugzug itself.

`init` creates a workspace for your agents, playbooks, skills and connections, with an empty
knowledge base in [OKF](https://github.com/open-knowledge-format/open-knowledge-format). It
also sets `ZUGZUG_WORKSPACE` in your `.zshrc` or `.bashrc`. Keep the workspace in a private
repo of its own.

## Running an agent

An agent says who does the work and what it may do. A playbook, `playbooks/<name>.md`, is the
task itself, written as a prompt.

```toml
# agents/inbox.toml: everything is optional, and what you leave out is refused
model = "sonnet"
timeout_minutes = 10              # default 10
max_cost_usd = 1.0                # default 1.0, checked between steps, so it can overshoot
can_write = ["documentation"]     # folders in the workspace
can_run = ["git status"]          # commands, with any arguments after them
secrets = ["MAIL_TOKEN"]          # variables from .env

[connections]                     # connections/mail.json, and the tools to allow
mail = ["search", "create_draft"]
```

```
zugzug run inbox morning-triage
zugzug runs list
zugzug runs show <run-id>
```

Agents run with [Claude Code](https://code.claude.com), which must be installed and signed in.
They run unattended: whatever is not allowed is refused, and your own Claude Code settings and
connections are left out. A run does not start if the workspace's `.claude/settings.json` allows
anything, because that would apply to every agent. Every run is saved in `runs/` with its
transcript, summary and cost.

> [!NOTE]
> These limits are Claude Code's permission rules, not a sandbox. An agent can read the whole
> workspace except `.env`, and a command in `can_run` can do anything that command can do. Give
> connections read-only credentials where you can.

## Managed files

Some files in your workspace are managed by zugzug, such as `skills/okf/`. They are listed in
`zugzug.toml`.

> [!WARNING]
> `zugzug update` replaces managed files, so changes you make to them are lost. Put your own
> rules in the workspace's `CLAUDE.md` or in a skill of your own.

To update them, install the new version of zugzug and run `zugzug update`. It never touches your
own files, and it stops if a managed file has changes that you have not committed.

## Status

Early. Schedules and failure alerts are not built in yet: use cron or systemd to start runs.

## License

[MIT](LICENSE). Some bundled files come from other projects and keep their own licenses:
parts of `skills/okf/` ([Apache 2.0](skills/okf/LICENSE.md)) and the ponytail skills in
`.claude/skills/` (MIT, by DietrichGebert).
