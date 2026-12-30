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
  Generic skills that ship with the repo, such as `skills/okf/`, are listed as exceptions
  in `.gitignore`.
- Secrets live in `.env`. Everywhere else, refer to them by variable name only.
- Predictable work is code in `src/`. Work that needs judgment is a playbook.
- If a second, unrelated task would use it, it is a skill, not a playbook.
- Guardrails fail closed: if a check cannot run, the tool call is blocked.
- Agents may propose changes to skills, playbooks and guardrails, but a human approves them.

## Claude Code

The repo root is a Claude Code plugin (`.claude-plugin/plugin.json`), so
`claude --plugin-dir <repo>` loads:

- every skill in `skills/`, as `zugzug:<skill>`
- the subagents in `harnesses/claude-code/agents/`, as `zugzug:<name>`. List each new file
  under `agents` in the manifest. These are helpers that a session can delegate to, not the
  zugzug agents in `agents/`.

Use `zugzug:okf-read-only` to look things up in the brain, and the `okf` skill to write to it.

## Checks

Run before committing:

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
