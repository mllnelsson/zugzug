mod agent;
mod cli;
mod error;
mod files;
mod git;
mod guard;
mod harness;
mod init;
mod managed;
mod record;
mod runner;
mod runs;
mod secrets;
mod shell;
mod workspace;

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;

use cli::{Cli, Command, RunsCommand};
use error::Error;
use managed::{Action, UncommittedChanges};
use record::{RunRecord, Status};
use shell::ConfigChange;
use workspace::locate_workspace;

fn main() -> ExitCode {
    match dispatch(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("zugzug: {error}");
            ExitCode::from(error.exit_code())
        }
    }
}

fn dispatch(cli: Cli) -> Result<(), Error> {
    let configured = cli.workspace.as_deref();
    match cli.command {
        Command::Init {
            directory,
            no_shell_config,
        } => initialize(&directory, no_shell_config),
        Command::Update { force } => update(&locate_workspace(configured)?, force),
        Command::Run { agent, playbook } => run(&locate_workspace(configured)?, &agent, &playbook),
        Command::Runs { command } => {
            let workspace = locate_workspace(configured)?;
            match command {
                RunsCommand::List => print_runs(&workspace),
                RunsCommand::Show { run_id } => print_run(&workspace, &run_id),
            }
        }
        Command::Hook { event } => guard::check_event(event),
    }
}

fn initialize(directory: &Path, no_shell_config: bool) -> Result<(), Error> {
    let workspace = std::path::absolute(directory).map_err(Error::file_access(directory))?;
    init::create_workspace(&workspace)?;
    println!("Created a workspace in {}", workspace.display());

    let export_line = shell::export_line(&workspace);
    if !no_shell_config {
        configure_shell(&export_line);
    }

    println!(
        "\nTo set it yourself, put this line in ~/.zshrc or ~/.bashrc:\n\n    {export_line}\n"
    );
    println!("Run the same line now to use the workspace in this terminal.");
    Ok(())
}

fn run(workspace: &Path, agent: &str, playbook: &str) -> Result<(), Error> {
    if !managed::is_current(workspace)? {
        eprintln!("zugzug: the managed files are from another version. Run `zugzug update`.");
    }
    eprintln!("Running {playbook} as {agent}...");
    let record = runner::run_playbook(workspace, agent, playbook)?;
    print_run(workspace, &record.run_id)?;
    match record.status {
        Status::Succeeded => Ok(()),
        Status::Running | Status::Failed | Status::TimedOut | Status::Interrupted => {
            Err(Error::RunFailed {
                run_id: record.run_id,
                reason: record.reason.unwrap_or_default(),
            })
        }
    }
}

fn print_runs(workspace: &Path) -> Result<(), Error> {
    for record in runs::list_runs(workspace)? {
        let status = runs::describe_status(workspace, &record)?;
        println!("{status:<12} {:>8}  {}", cost(&record), record.run_id);
    }
    Ok(())
}

fn print_run(workspace: &Path, run_id: &str) -> Result<(), Error> {
    let (record, summary) = runs::read_run(workspace, run_id)?;
    println!("Run      {}", record.run_id);
    println!("Status   {}", runs::describe_status(workspace, &record)?);
    if let Some(reason) = &record.reason {
        println!("Reason   {reason}");
    }
    println!("Cost     {}", cost(&record));
    if let Some(finished_at) = record.finished_at {
        let seconds = finished_at.duration_since(record.started_at).as_secs();
        println!("Time     {seconds} s");
    }
    for denied in &record.denied {
        println!("Refused  {denied}");
    }
    println!(
        "Files    {}",
        record::run_folder(workspace, run_id).display()
    );
    if let Some(summary) = summary {
        println!("\n{summary}");
    }
    Ok(())
}

fn cost(record: &RunRecord) -> String {
    record
        .cost_usd
        .map_or_else(|| "-".to_owned(), |cost| format!("${cost:.2}"))
}

fn update(workspace: &Path, force: bool) -> Result<(), Error> {
    let uncommitted = if force {
        UncommittedChanges::Overwrite
    } else {
        UncommittedChanges::Refuse
    };
    for change in managed::synchronize(workspace, uncommitted)? {
        let action = match change.action {
            Action::Installed => "installed",
            Action::Updated => "updated",
            Action::Unchanged => "unchanged",
            Action::Removed => "removed",
        };
        println!("{action:<10} {}", change.path);
    }
    println!("\nThese files are managed by zugzug. Changes you make to them are lost on update.");
    Ok(())
}

/// Reports a problem instead of failing: the workspace exists and can be set by hand.
fn configure_shell(export_line: &str) {
    let Some(startup_file) = find_startup_file() else {
        println!("Could not tell whether you use zsh or bash, so no startup file was changed.");
        return;
    };
    let file = startup_file.display();
    match shell::add_export(&startup_file, export_line) {
        Ok(ConfigChange::Added) => println!("Added it to {file}, for new terminals."),
        Ok(ConfigChange::AlreadySet) => println!("{file} already points to it."),
        Ok(ConfigChange::SetDifferently { line }) => println!(
            "Did not change {file}, because it already has this line:\n\n    {line}\n\n\
             Edit it if you want to switch to the new workspace."
        ),
        Err(error) => println!("Could not update the startup file. {error}"),
    }
}

fn find_startup_file() -> Option<PathBuf> {
    let shell = shell::detect_shell(&env::var("SHELL").ok()?)?;
    let home = env::home_dir()?;
    let zsh_directory = env::var_os("ZDOTDIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    Some(shell::startup_file(shell, &home, zsh_directory.as_deref()))
}
