mod cli;
mod error;
mod guard;
mod runner;
mod runs;

use std::process::ExitCode;

use clap::Parser;

use cli::{Cli, Command, RunsCommand};
use error::Error;

fn main() -> ExitCode {
    match dispatch(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("zugzug: {error}");
            ExitCode::from(error.exit_code())
        }
    }
}

fn dispatch(command: Command) -> Result<(), Error> {
    match command {
        Command::Run { agent, playbook } => runner::run_playbook(&agent, &playbook),
        Command::Runs { command } => match command {
            RunsCommand::List => runs::list_runs(),
            RunsCommand::Show { run_id } => runs::show_run(&run_id),
        },
        Command::Hook { event } => guard::check_event(event),
    }
}
