# zugzug

A CLI for running automated, headless agents, plus the generic parts every agent needs.
Claude Code is the current harness; keep everything outside `harnesses/` usable by another one.

**This repo is public and holds only the tool.** Agents, playbooks, connections and the brain
live in a separate, private workspace that `zugzug init` creates and `ZUGZUG_WORKSPACE`
points to. Never add personal content here.

## Layout

| Path | Holds |
|---|---|
| `src/` | The `zugzug` CLI |
| `assets/workspace/` | The files `zugzug init` writes. They are compiled into the binary |
| `skills/` | Generic skills that every workspace gets, such as `okf` |
| `harnesses/` | Everything specific to one harness, such as subagents, hook wiring and permissions |

`assets/workspace/CLAUDE.md` describes the layout of a workspace.

## Rules

- Predictable work is code in `src/`. Work that needs judgment is a playbook in a workspace.
- What ships is listed in `shipped_components` in `src/managed.rs`. It is compiled into the
  binary, installed by `zugzug init` and replaced by `zugzug update`.
- `update` touches only paths listed in the workspace's `zugzug.toml`, and only in `skills/`
  and `.claude/agents/`. Everything else belongs to the user.
- Start every shipped file with the "Managed by zugzug" warning.
- Commands other than `init` get their workspace from `locate_workspace`. There is no
  default: a guess could send an unattended agent to the wrong brain.
- Guardrails fail closed: if a check cannot run, the tool call is blocked.
- Sessions start with the workspace as working directory. `okf-read-only` relies on it.
- What an agent file leaves out is refused. New settings must keep it that way.
- Only `src/harness/claude_code.rs` knows Claude Code's flags, rules and output format.
- Claude Code does not load the workspace's `CLAUDE.md` in unattended runs (tested with
  2.1.358), so the runner passes it on.

## Checks

Run before committing:

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Tests never start the real `claude`, since that costs money. `tests/run.rs` has a stand-in.
Tests must use a fake `HOME`: `zugzug init` edits `.zshrc` or `.bashrc`.
