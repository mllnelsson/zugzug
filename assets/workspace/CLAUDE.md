# zugzug workspace

The agents, knowledge and settings that the `zugzug` CLI runs. This folder is personal:
keep its git remote private.

## Layout

| Path | Holds |
|---|---|
| `documentation/` | The brain: what the agents know, in Open Knowledge Format (OKF) v0.3 |
| `skills/` | How to do something, reusable across tasks (`SKILL.md`) |
| `playbooks/` | One task from start to finish: goal, steps, skills to use, definition of done |
| `agents/` | Who: what an agent may use, and its limits, as TOML |
| `connections/` | One MCP server per file: `<name>.json` with `mcpServers.<name>` |
| `guardrails/` | What is not allowed: rules as config, checked by `zugzug hook` |
| `runs/` | Output and logs from each run. Git-ignored |
| `.claude/` | Claude Code's view of this folder: `skills` links to `skills/`, `agents/` holds subagents |

## Agents

`zugzug run <agent> <playbook>` runs one. The agent also gets this file.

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

In a connection file, write `${MAIL_TOKEN}` where the secret goes.

## Managed by zugzug

zugzug installs some files here, such as `skills/okf/`. They are listed under `[managed]` in
`zugzug.toml`. **`zugzug update` replaces them, so changes to them are lost.** Do not edit
them: put extra rules in this file, or in a skill of your own.

## Rules

- Secrets live in `.env`. Everywhere else, refer to them by variable name only.
- If a second, unrelated task would use it, it is a skill, not a playbook.
- Use the `okf` skill to write to the brain, and the `okf-read-only` subagent to look things up.
- Agents may propose changes to skills, playbooks and guardrails, but a human approves them.
