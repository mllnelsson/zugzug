use std::collections::BTreeMap;
use std::path::Path;

use crate::error::Error;

/// Reads the named variables from the workspace's `.env`, and only those.
pub fn load_secrets(workspace: &Path, names: &[String]) -> Result<BTreeMap<String, String>, Error> {
    if names.is_empty() {
        return Ok(BTreeMap::new());
    }
    let path = workspace.join(".env");
    let invalid = |error: dotenvy::Error| Error::InvalidConfig {
        path: path.clone(),
        // The parser's message can quote the line, and with it a secret.
        reason: match error {
            dotenvy::Error::Io(error) => error.to_string(),
            _ => "could not be parsed".to_owned(),
        },
    };
    let mut available: BTreeMap<String, String> = dotenvy::from_path_iter(&path)
        .map_err(invalid)?
        .collect::<Result<_, _>>()
        .map_err(invalid)?;

    let (found, missing): (Vec<_>, Vec<_>) = names
        .iter()
        .map(|name| {
            (
                name,
                available.remove(name).filter(|value| !value.is_empty()),
            )
        })
        .partition(|(_, value)| value.is_some());
    if !missing.is_empty() {
        return Err(Error::MissingSecrets {
            names: missing.into_iter().map(|(name, _)| name.clone()).collect(),
        });
    }
    Ok(found
        .into_iter()
        .filter_map(|(name, value)| Some((name.clone(), value?)))
        .collect())
}
