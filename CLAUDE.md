# zugzug

A personal setup for running automated, headless agents. Claude Code is the
current harness; keep everything outside `harnesses/` usable by another one.

## Layout

| Path | Holds |
|---|---|
| `documentation/` | The brain: what the agents know, in Google's OKF format |
| `skills/` | How to do something, reusable across tasks (`SKILL.md`) |
| `playbooks/` | One task from start to finish: goal, steps, skills to use, definition of done |
| `agents/` | Who: skills, connections, limits and schedule, as TOML |
| `connections/` | MCP and API configs |
| `guardrails/` | What is not allowed: rules as config, checked by `zugzug hook` |
| `harnesses/` | Everything specific to one harness, such as hook wiring and permissions |
| `runs/` | Output and logs from each run |
| `src/` | The `zugzug` CLI |

## Rules

- **This repo is public.** The contents of `documentation/`, `skills/`, `playbooks/`,
  `agents/`, `connections/`, `guardrails/` and `runs/` are git-ignored. Never force-add them.
- Secrets live in `.env`. Everywhere else, refer to them by variable name only.
- Predictable work is code in `src/`. Work that needs judgment is a playbook.
- If a second, unrelated task would use it, it is a skill, not a playbook.
- Guardrails fail closed: if a check cannot run, the tool call is blocked.
- Agents may propose changes to skills, playbooks and guardrails, but a human approves them.

## Checks

Run before committing:

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
