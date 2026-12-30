use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use rustix::io::{FdFlags, fcntl_setfd};
use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::files::{create_folder, write_file};

const RUNS_FOLDER: &str = "runs";
const RECORD_FILE: &str = "run.json";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Running,
    Succeeded,
    Failed,
    TimedOut,
    Interrupted,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RunRecord {
    pub run_id: String,
    pub agent: String,
    pub playbook: String,
    pub status: Status,
    pub reason: Option<String>,
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub cost_usd: Option<f64>,
    /// Tool calls that the agent tried and was not allowed to make.
    #[serde(default)]
    pub denied: Vec<String>,
}

/// Names a run so that sorting by name also sorts by time.
pub fn run_id(started_at: Timestamp, agent: &str, playbook: &str) -> String {
    format!(
        "{}-{agent}-{playbook}",
        started_at.strftime("%Y%m%dT%H%M%S%3fZ")
    )
}

pub fn runs_folder(workspace: &Path) -> PathBuf {
    workspace.join(RUNS_FOLDER)
}

pub fn run_folder(workspace: &Path, run_id: &str) -> PathBuf {
    runs_folder(workspace).join(run_id)
}

pub fn write_record(workspace: &Path, record: &RunRecord) -> Result<(), Error> {
    let path = run_folder(workspace, &record.run_id).join(RECORD_FILE);
    let content = serde_json::to_vec_pretty(record).map_err(|error| Error::InvalidConfig {
        path: path.clone(),
        reason: error.to_string(),
    })?;
    write_file(&path, &content)
}

pub fn read_record(workspace: &Path, run_id: &str) -> Result<RunRecord, Error> {
    let path = run_folder(workspace, run_id).join(RECORD_FILE);
    let content = fs::read(&path).map_err(Error::file_access(&path))?;
    serde_json::from_slice(&content).map_err(|error| Error::InvalidConfig {
        path,
        reason: error.to_string(),
    })
}

/// Takes the agent's lock, or returns `None` if the agent is running already.
/// Sessions inherit the lock, so it lasts until both zugzug and the session have ended, even if
/// zugzug is killed first.
pub fn lock_agent(workspace: &Path, agent: &str) -> Result<Option<File>, Error> {
    let folder = runs_folder(workspace).join(".locks");
    create_folder(&folder)?;
    let path = folder.join(agent);
    let file = File::create(&path).map_err(Error::file_access(&path))?;
    fcntl_setfd(&file, FdFlags::empty())
        .map_err(|error| Error::file_access(&path)(error.into()))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(Error::file_access(&path)(error)),
    }
}
