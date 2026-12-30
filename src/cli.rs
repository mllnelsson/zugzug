use clap::{Parser, Subcommand, ValueEnum};

/// Runs automated headless agents.
#[derive(Debug, Parser)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, PartialEq, Subcommand)]
pub enum Command {
    /// Run one of an agent's playbooks
    Run { agent: String, playbook: String },
    /// Inspect past runs
    Runs {
        #[command(subcommand)]
        command: RunsCommand,
    },
    /// Check a harness event against the guardrails
    Hook { event: HookEvent },
}

#[derive(Debug, PartialEq, Subcommand)]
pub enum RunsCommand {
    /// List past runs
    List,
    /// Show one run
    Show { run_id: String },
}

#[derive(Clone, Copy, Debug, PartialEq, ValueEnum)]
pub enum HookEvent {
    PreToolUse,
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn run_takes_agent_then_playbook() {
        let cli = Cli::try_parse_from(["zugzug", "run", "inbox", "morning-triage"]).unwrap();

        assert_eq!(
            cli.command,
            Command::Run {
                agent: "inbox".to_owned(),
                playbook: "morning-triage".to_owned(),
            }
        );
    }

    #[test]
    fn hook_accepts_pre_tool_use() {
        let cli = Cli::try_parse_from(["zugzug", "hook", "pre-tool-use"]).unwrap();

        assert_eq!(
            cli.command,
            Command::Hook {
                event: HookEvent::PreToolUse,
            }
        );
    }
}
