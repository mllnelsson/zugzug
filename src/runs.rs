use std::fs;
use std::path::Path;

use crate::agent::checked_name;
use crate::error::Error;
use crate::record::{
    RunRecord, Status, lock_agent, read_record, run_folder, runs_folder, write_record,
};

/// Reads every recorded run, oldest first. Warns about records it cannot read and skips them.
pub fn list_runs(workspace: &Path) -> Result<Vec<RunRecord>, Error> {
    let folder = runs_folder(workspace);
    let mut run_ids = Vec::new();
    for entry in fs::read_dir(&folder).map_err(Error::file_access(&folder))? {
        let entry = entry.map_err(Error::file_access(&folder))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() && !name.starts_with('.') {
            run_ids.push(name);
        }
    }
    run_ids.sort();
    Ok(run_ids
        .iter()
        .filter_map(|run_id| {
            read_record(workspace, run_id)
                .inspect_err(|error| eprintln!("zugzug: skipped a run: {error}"))
                .ok()
        })
        .collect())
}

/// Closes the records of the agent's runs that never recorded their end. Call it only while
/// holding the agent's lock, which proves that none of them is still going.
pub fn mark_interrupted(workspace: &Path, agent: &str) -> Result<(), Error> {
    for mut record in list_runs(workspace)? {
        if record.agent == agent && record.status == Status::Running {
            record.status = Status::Interrupted;
            write_record(workspace, &record)?;
        }
    }
    Ok(())
}

/// Reads one run and its summary, if it has one.
pub fn read_run(workspace: &Path, run_id: &str) -> Result<(RunRecord, Option<String>), Error> {
    let record = read_record(workspace, checked_name(run_id)?)?;
    let summary = fs::read_to_string(run_folder(workspace, run_id).join("summary.md")).ok();
    Ok((record, summary))
}

/// Describes the state of a run. One that never recorded its end was interrupted, unless its
/// agent is still busy.
pub fn describe_status(workspace: &Path, record: &RunRecord) -> Result<&'static str, Error> {
    Ok(match record.status {
        Status::Succeeded => "succeeded",
        Status::Failed => "failed",
        Status::TimedOut => "timed out",
        Status::Interrupted => "interrupted",
        Status::Running if lock_agent(workspace, &record.agent)?.is_some() => "interrupted",
        Status::Running => "running",
    })
}
