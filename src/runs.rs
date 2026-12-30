use std::path::Path;

use crate::error::Error;

/// Lists the runs recorded in `runs/`.
pub fn list_runs(_workspace: &Path) -> Result<(), Error> {
    Err(Error::CommandNotImplemented {
        command: "runs list".to_owned(),
    })
}

/// Shows the record of a single run.
pub fn show_run(_workspace: &Path, run_id: &str) -> Result<(), Error> {
    Err(Error::CommandNotImplemented {
        command: format!("runs show {run_id}"),
    })
}
