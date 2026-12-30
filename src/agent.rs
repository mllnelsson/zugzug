use std::collections::BTreeMap;
use std::fs;
use std::num::NonZeroU32;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::error::Error;

/// Characters that could turn one permitted command into several, or widen a permission.
const FORBIDDEN_IN_COMMANDS: &str = "()*?,;&|<>$`\\\"'\n";

/// Who does the work, and what it may do. Everything not listed is refused.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Agent {
    /// For the reader of the file. zugzug does not use it.
    #[serde(rename = "description")]
    pub _description: Option<String>,
    pub model: Option<String>,
    #[serde(default = "default_timeout_minutes")]
    pub timeout_minutes: NonZeroU32,
    #[serde(default = "default_max_cost_usd")]
    pub max_cost_usd: f64,
    /// Folders in the workspace.
    #[serde(default)]
    pub can_write: Vec<String>,
    /// Commands, which may be followed by any arguments.
    #[serde(default)]
    pub can_run: Vec<String>,
    /// Names of variables in `.env`.
    #[serde(default)]
    pub secrets: Vec<String>,
    /// For each file in `connections/`, the tools the agent may use.
    #[serde(default)]
    pub connections: BTreeMap<String, Vec<String>>,
}

fn default_timeout_minutes() -> NonZeroU32 {
    const { NonZeroU32::new(10).unwrap() }
}

fn default_max_cost_usd() -> f64 {
    1.0
}

pub fn load_agent(workspace: &Path, name: &str) -> Result<Agent, Error> {
    let path = workspace
        .join("agents")
        .join(format!("{}.toml", checked_name(name)?));
    let content = fs::read_to_string(&path).map_err(Error::file_access(&path))?;
    parse_agent(&content).map_err(|reason| Error::InvalidConfig { path, reason })
}

pub fn load_playbook(workspace: &Path, name: &str) -> Result<String, Error> {
    let path = workspace
        .join("playbooks")
        .join(format!("{}.md", checked_name(name)?));
    fs::read_to_string(&path).map_err(Error::file_access(&path))
}

/// Finds the connection's file and checks that it defines a server with the same name.
pub fn locate_connection(workspace: &Path, name: &str) -> Result<PathBuf, Error> {
    let path = workspace.join("connections").join(format!("{name}.json"));
    let content = fs::read_to_string(&path).map_err(Error::file_access(&path))?;
    let invalid = |reason: String| Error::InvalidConfig {
        path: path.clone(),
        reason,
    };
    let connection: serde_json::Value =
        serde_json::from_str(&content).map_err(|error| invalid(error.to_string()))?;
    match connection["mcpServers"].as_object() {
        Some(servers) if servers.len() == 1 && servers.contains_key(name) => Ok(path),
        _ => Err(invalid(format!(
            "must define exactly one server, mcpServers.{name}"
        ))),
    }
}

/// Accepts names that are safe as a file name and inside a permission rule.
pub fn checked_name(name: &str) -> Result<&str, Error> {
    if is_name(name) {
        Ok(name)
    } else {
        Err(Error::InvalidName {
            name: name.to_owned(),
        })
    }
}

fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_".contains(character))
}

fn parse_agent(content: &str) -> Result<Agent, String> {
    let agent: Agent = toml_edit::de::from_str(content).map_err(|error| error.to_string())?;

    if !(agent.max_cost_usd.is_finite() && agent.max_cost_usd > 0.0) {
        return Err("max_cost_usd must be more than 0".to_owned());
    }
    if let Some(folder) = agent.can_write.iter().find(|folder| !is_folder(folder)) {
        return Err(format!(
            "can_write: {folder:?} is not a folder in the workspace"
        ));
    }
    if let Some(command) = agent.can_run.iter().find(|command| !is_command(command)) {
        return Err(format!(
            "can_run: {command:?} must be one plain command, without quotes, wildcards or \
             shell operators"
        ));
    }
    for (connection, tools) in &agent.connections {
        if let Some(name) = [connection]
            .into_iter()
            .chain(tools)
            .find(|name| !is_name(name))
        {
            return Err(format!(
                "connections: {name:?} is not a valid name. List every tool by its full name"
            ));
        }
    }
    Ok(agent)
}

fn is_folder(folder: &str) -> bool {
    !folder.is_empty()
        && !folder.contains(|character: char| FORBIDDEN_IN_COMMANDS.contains(character))
        && Path::new(folder)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

fn is_command(command: &str) -> bool {
    !command.trim().is_empty()
        && !command.contains(|character: char| FORBIDDEN_IN_COMMANDS.contains(character))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_file_gives_an_agent_that_may_do_nothing() {
        let agent = parse_agent("").unwrap();

        assert!(agent.can_write.is_empty());
        assert!(agent.can_run.is_empty());
        assert!(agent.secrets.is_empty());
        assert!(agent.connections.is_empty());
    }

    #[test]
    fn rejects_settings_that_could_widen_access() {
        for content in [
            "can_wirte = [\"documentation\"]",
            "can_write = [\"\"]",
            "can_write = [\".\"]",
            "can_write = [\"../elsewhere\"]",
            "can_write = [\"/etc\"]",
            "can_write = [\"**\"]",
            "can_run = [\"\"]",
            "can_run = [\"*\"]",
            "can_run = [\"ls; rm\"]",
            "can_run = [\"echo $(id)\"]",
            "max_cost_usd = 0",
            "max_cost_usd = inf",
            "timeout_minutes = 0",
            "[connections]\nmail = [\"*\"]",
        ] {
            assert!(parse_agent(content).is_err(), "accepted {content:?}");
        }
    }

    #[test]
    fn names_cannot_leave_their_folder() {
        assert!(is_name("morning-triage_2"));
        for name in ["", ".", "../secrets", "a/b", "a b"] {
            assert!(!is_name(name), "accepted {name:?}");
        }
    }
}
