//! The skills and subagents that zugzug installs in a workspace and keeps up to date.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component as PathPart, Path, PathBuf};

use include_dir::{Dir, include_dir};
use toml_edit::{Array, DocumentMut, value};

use crate::error::Error;
use crate::files::{remove, write_file};
use crate::git::run_git;
use crate::workspace::WORKSPACE_MARKER;

const OKF_SKILL: Dir = include_dir!("$CARGO_MANIFEST_DIR/skills/okf");
const OKF_READ_ONLY: &[u8] = include_bytes!("../harnesses/claude-code/agents/okf-read-only.md");

/// The only folders in which zugzug may replace or remove anything.
const MANAGED_FOLDERS: [&str; 2] = ["skills", ".claude/agents"];

/// Python writes this next to scripts it has loaded.
const PYTHON_CACHE: &str = "__pycache__";

/// One skill or subagent. `files` maps workspace paths to content.
struct Component {
    path: &'static str,
    files: BTreeMap<PathBuf, &'static [u8]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Installed,
    Updated,
    Unchanged,
    Removed,
}

#[derive(Debug, PartialEq)]
pub struct Change {
    pub path: String,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UncommittedChanges {
    Refuse,
    Overwrite,
}

/// Brings the managed files in line with this version of zugzug.
///
/// Every check comes before the first change, so a refusal leaves the workspace as it was.
pub fn synchronize(
    workspace: &Path,
    uncommitted: UncommittedChanges,
) -> Result<Vec<Change>, Error> {
    let marker = workspace.join(WORKSPACE_MARKER);
    let mut document = read_document(&marker)?;
    let previous = managed_paths(&document, &marker)?;
    let shipped = shipped_components();

    let changes = plan_changes(workspace, &previous, &shipped)?;
    if uncommitted == UncommittedChanges::Refuse {
        ensure_committed(workspace, &changes)?;
    }

    for change in &changes {
        match change.action {
            Action::Updated | Action::Removed => remove(&workspace.join(&change.path))?,
            Action::Installed | Action::Unchanged => {}
        }
    }
    for (path, content) in shipped.iter().flat_map(|component| &component.files) {
        write_file(&workspace.join(path), content)?;
    }

    record_managed(&mut document, &shipped);
    write_file(&marker, document.to_string().as_bytes())?;
    Ok(changes)
}

/// Lists the managed files that the workspace has installed.
pub fn installed_paths(workspace: &Path) -> Result<Vec<String>, Error> {
    let marker = workspace.join(WORKSPACE_MARKER);
    managed_paths(&read_document(&marker)?, &marker)
}

/// Tells whether this version of zugzug installed the workspace's managed files.
pub fn is_current(workspace: &Path) -> Result<bool, Error> {
    let document = read_document(&workspace.join(WORKSPACE_MARKER))?;
    let version = document
        .get("managed")
        .and_then(|managed| managed.get("version"))
        .and_then(|version| version.as_str());
    Ok(version == Some(env!("CARGO_PKG_VERSION")))
}

fn shipped_components() -> Vec<Component> {
    let mut skill_files = BTreeMap::new();
    collect_embedded(&OKF_SKILL, Path::new("skills/okf"), &mut skill_files);
    let read_only = ".claude/agents/okf-read-only.md";

    vec![
        Component {
            path: "skills/okf",
            files: skill_files,
        },
        Component {
            path: read_only,
            files: BTreeMap::from([(PathBuf::from(read_only), OKF_READ_ONLY)]),
        },
    ]
}

fn collect_embedded(
    folder: &Dir<'static>,
    target: &Path,
    files: &mut BTreeMap<PathBuf, &'static [u8]>,
) {
    for file in folder.files() {
        files.insert(target.join(file.path()), file.contents());
    }
    for child in folder.dirs() {
        if !child.path().ends_with(PYTHON_CACHE) {
            collect_embedded(child, target, files);
        }
    }
}

fn plan_changes(
    workspace: &Path,
    previous: &[String],
    shipped: &[Component],
) -> Result<Vec<Change>, Error> {
    let mut changes = Vec::new();
    for component in shipped {
        let target = workspace.join(component.path);
        let action = if fs::symlink_metadata(&target).is_err() {
            Action::Installed
        } else if !previous.iter().any(|path| path == component.path) {
            return Err(Error::NameTaken { path: target });
        } else if is_unchanged(workspace, component)? {
            Action::Unchanged
        } else {
            Action::Updated
        };
        changes.push(Change {
            path: component.path.to_owned(),
            action,
        });
    }

    let retired = previous
        .iter()
        .filter(|path| shipped.iter().all(|component| component.path != *path))
        .filter(|path| fs::symlink_metadata(workspace.join(path)).is_ok());
    changes.extend(retired.map(|path| Change {
        path: path.clone(),
        action: Action::Removed,
    }));
    Ok(changes)
}

fn is_unchanged(workspace: &Path, component: &Component) -> Result<bool, Error> {
    let mut installed = BTreeMap::new();
    collect_installed(workspace, Path::new(component.path), &mut installed)?;
    Ok(installed.len() == component.files.len()
        && component
            .files
            .iter()
            .all(|(path, content)| installed.get(path).is_some_and(|found| found == content)))
}

fn collect_installed(
    workspace: &Path,
    path: &Path,
    files: &mut BTreeMap<PathBuf, Vec<u8>>,
) -> Result<(), Error> {
    let target = workspace.join(path);
    if !target.is_dir() {
        let content = fs::read(&target).map_err(Error::file_access(&target))?;
        files.insert(path.to_owned(), content);
        return Ok(());
    }
    for entry in fs::read_dir(&target).map_err(Error::file_access(&target))? {
        let name = entry.map_err(Error::file_access(&target))?.file_name();
        if name != PYTHON_CACHE {
            collect_installed(workspace, &path.join(name), files)?;
        }
    }
    Ok(())
}

/// Overwriting is fine once a change is committed, because git can bring it back.
fn ensure_committed(workspace: &Path, changes: &[Change]) -> Result<(), Error> {
    let replaced: Vec<&str> = changes
        .iter()
        .filter(|change| matches!(change.action, Action::Updated | Action::Removed))
        .map(|change| change.path.as_str())
        .collect();
    if replaced.is_empty() {
        return Ok(());
    }

    let arguments = [
        &["status", "--porcelain", "--untracked-files=all", "--"],
        &replaced[..],
    ]
    .concat();
    let status = run_git(workspace, &arguments).map_err(|reason| Error::GitStatusFailed {
        path: workspace.to_owned(),
        reason,
    })?;
    if status.is_empty() {
        Ok(())
    } else {
        Err(Error::UncommittedChanges { status })
    }
}

fn read_document(marker: &Path) -> Result<DocumentMut, Error> {
    let content = fs::read_to_string(marker).map_err(Error::file_access(marker))?;
    content
        .parse()
        .map_err(|error: toml_edit::TomlError| Error::InvalidConfig {
            path: marker.to_owned(),
            reason: error.to_string(),
        })
}

fn managed_paths(document: &DocumentMut, marker: &Path) -> Result<Vec<String>, Error> {
    let invalid = |reason: String| Error::InvalidConfig {
        path: marker.to_owned(),
        reason,
    };
    let Some(managed) = document.get("managed") else {
        return Ok(Vec::new());
    };
    let paths = managed
        .get("paths")
        .and_then(|paths| paths.as_array())
        .ok_or_else(|| invalid("managed.paths must be a list".to_owned()))?;

    paths
        .iter()
        .map(|path| match path.as_str() {
            Some(path) if is_managed_location(path) => Ok(path.to_owned()),
            _ => Err(invalid(format!("managed.paths cannot contain {path}"))),
        })
        .collect()
}

/// Accepts only direct children of the managed folders. A wrong entry in the config must
/// never make zugzug delete the brain, or anything outside the workspace.
fn is_managed_location(path: &str) -> bool {
    let path = Path::new(path);
    path.components()
        .all(|part| matches!(part, PathPart::Normal(_)))
        && path
            .parent()
            .is_some_and(|parent| MANAGED_FOLDERS.iter().any(|folder| parent == *folder))
}

fn record_managed(document: &mut DocumentMut, shipped: &[Component]) {
    let paths: Array = shipped.iter().map(|component| component.path).collect();
    document["managed"]["version"] = value(env!("CARGO_PKG_VERSION"));
    document["managed"]["paths"] = value(paths);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_direct_children_of_managed_folders_are_accepted() {
        assert!(is_managed_location("skills/okf"));
        assert!(is_managed_location(".claude/agents/okf-read-only.md"));

        for path in [
            "",
            "skills",
            "documentation",
            "skills/../documentation",
            "skills/okf/SKILL.md",
            "/skills/okf",
            "../skills/okf",
        ] {
            assert!(!is_managed_location(path), "accepted {path:?}");
        }
    }

    #[test]
    fn shipped_components_are_in_managed_locations_and_not_empty() {
        for component in shipped_components() {
            assert!(is_managed_location(component.path));
            assert!(!component.files.is_empty());
        }
    }
}
