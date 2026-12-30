use crate::error::Error;

/// Lists the runs recorded in `runs/`.
pub fn list_runs() -> Result<(), Error> {
    Err(Error::CommandNotImplemented {
        command: "runs list".to_owned(),
    })
}

/// Shows the record of a single run.
pub fn show_run(run_id: &str) -> Result<(), Error> {
    Err(Error::CommandNotImplemented {
        command: format!("runs show {run_id}"),
    })
}
