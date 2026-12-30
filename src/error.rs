use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::cli::HookEvent;
use crate::workspace::{WORKSPACE_MARKER, WORKSPACE_VARIABLE};

const EXIT_FAILURE: u8 = 1;

/// Claude Code blocks a tool call only when its hook exits with 2.
/// Any other failure code lets the call through.
const EXIT_BLOCK_TOOL_CALL: u8 = 2;

#[derive(Debug)]
pub enum Error {
    InvalidName { name: String },
    MissingSecrets { names: Vec<String> },
    AlreadyRunning { agent: String },
    SessionStartFailed { reason: String },
    RunFailed { run_id: String, reason: String },
    HookNotImplemented { event: HookEvent },
    WorkspaceNotSet,
    NotAWorkspace { path: PathBuf },
    DirectoryNotEmpty { path: PathBuf },
    FileAccess { path: PathBuf, source: io::Error },
    GitInitFailed { path: PathBuf, reason: String },
    GitStatusFailed { path: PathBuf, reason: String },
    UncommittedChanges { status: String },
    NameTaken { path: PathBuf },
    InvalidConfig { path: PathBuf, reason: String },
}

impl Error {
    pub fn exit_code(&self) -> u8 {
        match self {
            Error::HookNotImplemented { .. } => EXIT_BLOCK_TOOL_CALL,
            Error::InvalidName { .. }
            | Error::MissingSecrets { .. }
            | Error::AlreadyRunning { .. }
            | Error::SessionStartFailed { .. }
            | Error::RunFailed { .. }
            | Error::WorkspaceNotSet
            | Error::NotAWorkspace { .. }
            | Error::DirectoryNotEmpty { .. }
            | Error::FileAccess { .. }
            | Error::GitInitFailed { .. }
            | Error::GitStatusFailed { .. }
            | Error::UncommittedChanges { .. }
            | Error::NameTaken { .. }
            | Error::InvalidConfig { .. } => EXIT_FAILURE,
        }
    }

    /// Builds a closure for `map_err` that records which path failed.
    pub fn file_access(path: &Path) -> impl FnOnce(io::Error) -> Error {
        let path = path.to_owned();
        move |source| Error::FileAccess { path, source }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidName { name } => write!(
                formatter,
                "{name:?} is not a valid name: use letters, digits, - and _"
            ),
            Error::MissingSecrets { names } => write!(
                formatter,
                "the agent needs these variables, which .env does not set: {}",
                names.join(", ")
            ),
            Error::AlreadyRunning { agent } => {
                write!(formatter, "the agent {agent} is already running")
            }
            Error::SessionStartFailed { reason } => {
                write!(formatter, "could not run the session: {reason}")
            }
            Error::RunFailed { run_id, reason } => write!(
                formatter,
                "the run did not succeed: {reason}\nSee `zugzug runs show {run_id}`"
            ),
            Error::HookNotImplemented { event } => {
                write!(
                    formatter,
                    "blocked: the {event:?} guardrail is not implemented yet"
                )
            }
            Error::WorkspaceNotSet => write!(
                formatter,
                "no workspace: set {WORKSPACE_VARIABLE} or pass --workspace <directory>. \
                 To create one, run `zugzug init <directory>`"
            ),
            Error::NotAWorkspace { path } => write!(
                formatter,
                "{} is not a zugzug workspace: it has no {WORKSPACE_MARKER}",
                path.display()
            ),
            Error::DirectoryNotEmpty { path } => write!(
                formatter,
                "{} already exists and is not empty, so nothing was changed",
                path.display()
            ),
            Error::FileAccess { path, source } => {
                write!(formatter, "{}: {source}", path.display())
            }
            Error::GitInitFailed { path, reason } => write!(
                formatter,
                "created the workspace in {}, but `git init` failed: {reason}",
                path.display()
            ),
            Error::GitStatusFailed { path, reason } => write!(
                formatter,
                "could not check {} for uncommitted changes, so nothing was changed: {reason}\n\
                 Use --force to update anyway",
                path.display()
            ),
            Error::UncommittedChanges { status } => write!(
                formatter,
                "these managed files have uncommitted changes, so nothing was changed:\n\n\
                 {status}\n\
                 Commit them first, or use --force to overwrite them for good"
            ),
            Error::NameTaken { path } => write!(
                formatter,
                "{} already exists and was not installed by zugzug, so nothing was changed. \
                 Rename yours first",
                path.display()
            ),
            Error::InvalidConfig { path, reason } => {
                write!(formatter, "{}: {reason}", path.display())
            }
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unimplemented_hook_blocks_the_tool_call() {
        let error = Error::HookNotImplemented {
            event: HookEvent::PreToolUse,
        };

        assert_eq!(error.exit_code(), EXIT_BLOCK_TOOL_CALL);
    }
}
