use std::fs;
use std::path::Path;

use crate::agent::checked_name;
use crate::error::Error;
use crate::record::{RunRecord, Status, lock_agent, read_record, run_folder, runs_folder};

/// Reads every recorded run, oldest first.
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
    run_ids
        .iter()
        .map(|run_id| read_record(workspace, run_id))
        .collect()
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
        Status::Running if lock_agent(workspace, &record.agent)?.is_some() => "interrupted",
        Status::Running => "running",
    })
}
