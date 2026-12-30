//! Everything zugzug knows about the program that runs an agent's session.

pub mod claude_code;

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::agent::Agent;

/// One session to start, described without reference to a specific harness.
pub struct Session<'a> {
    pub workspace: PathBuf,
    pub agent: &'a Agent,
    pub instructions: String,
    pub connection_files: Vec<PathBuf>,
    pub protected_paths: Vec<String>,
    pub secrets: BTreeMap<String, String>,
}

/// What a finished session reported about itself.
#[derive(Debug, Default, PartialEq)]
pub struct SessionReport {
    pub summary: Option<String>,
    pub problem: Option<String>,
    pub cost_usd: Option<f64>,
    pub denied: Vec<String>,
}
