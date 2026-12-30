use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

use crate::workspace::WORKSPACE_VARIABLE;

/// Runs automated headless agents.
#[derive(Debug, Parser)]
#[command(version)]
pub struct Cli {
    /// Workspace to use for this command
    #[arg(long, global = true, env = WORKSPACE_VARIABLE, value_name = "DIRECTORY")]
    pub workspace: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, PartialEq, Subcommand)]
pub enum Command {
    /// Create a workspace and point your shell to it
    Init {
        /// New or empty directory
        directory: PathBuf,
        /// Do not change .zshrc or .bashrc
        #[arg(long)]
        no_shell_config: bool,
    },
    /// Replace the managed skills and subagents with the versions in this zugzug
    Update {
        /// Overwrite uncommitted changes to managed files
        #[arg(long)]
        force: bool,
    },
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
