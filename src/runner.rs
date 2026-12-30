use std::path::Path;

use crate::error::Error;

/// Starts the agent headless with the playbook as its prompt.
pub fn run_playbook(_workspace: &Path, agent: &str, playbook: &str) -> Result<(), Error> {
    Err(Error::CommandNotImplemented {
        command: format!("run {agent} {playbook}"),
    })
}
