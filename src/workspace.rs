use std::path::{Path, PathBuf};

use crate::error::Error;

/// Names the environment variable that holds the workspace directory.
pub const WORKSPACE_VARIABLE: &str = "ZUGZUG_WORKSPACE";

/// The file that marks a directory as a workspace.
pub const WORKSPACE_MARKER: &str = "zugzug.toml";

/// Returns the configured directory if it really is a workspace.
///
/// There is no default: a guess could send an unattended agent to the wrong brain.
pub fn locate_workspace(configured: Option<&Path>) -> Result<PathBuf, Error> {
    let directory = configured
        .filter(|path| !path.as_os_str().is_empty())
        .ok_or(Error::WorkspaceNotSet)?;

    if directory.join(WORKSPACE_MARKER).is_file() {
        Ok(directory.to_owned())
    } else {
        Err(Error::NotAWorkspace {
            path: directory.to_owned(),
        })
    }
}
