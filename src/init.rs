use std::fs;
use std::path::Path;

use crate::error::Error;
use crate::files::{create_folder, write_file};
use crate::git::run_git;
use crate::managed::{UncommittedChanges, synchronize};
use crate::workspace::WORKSPACE_MARKER;

const KEEP_FILE: &str = ".gitkeep";

/// Folders that start empty.
const EMPTY_FOLDERS: [&str; 6] = [
    "skills",
    "playbooks",
    "agents",
    "connections",
    "guardrails",
    "runs",
];

/// Lets Claude Code find the skills when a session starts in the workspace.
const SKILLS_LINK: &str = ".claude/skills";
const SKILLS_LINK_TARGET: &str = "../skills";

/// Files every workspace starts with, as (path in the workspace, content).
/// The marker comes last, so a half-created folder never counts as a workspace.
const STARTER_FILES: [(&str, &str); 7] = [
    (
        "documentation/index.md",
        include_str!("../assets/workspace/documentation/index.md"),
    ),
    (
        "documentation/log.md",
        include_str!("../assets/workspace/documentation/log.md"),
    ),
    ("CLAUDE.md", include_str!("../assets/workspace/CLAUDE.md")),
    (".gitignore", include_str!("../assets/workspace/gitignore")),
    (".ignore", include_str!("../assets/workspace/ignore")),
    (
        ".env.example",
        include_str!("../assets/workspace/env.example"),
    ),
    (
        WORKSPACE_MARKER,
        include_str!("../assets/workspace/zugzug.toml"),
    ),
];

/// Creates a workspace with an empty brain and the managed files in a new or empty directory.
pub fn create_workspace(directory: &Path) -> Result<(), Error> {
    ensure_empty(directory)?;

    for folder in EMPTY_FOLDERS {
        write_file(&directory.join(folder).join(KEEP_FILE), b"")?;
    }
    for (path, content) in STARTER_FILES {
        write_file(&directory.join(path), content.as_bytes())?;
    }
    synchronize(directory, UncommittedChanges::Refuse)?;
    link_skills(directory)?;

    initialize_git(directory)
}

fn ensure_empty(directory: &Path) -> Result<(), Error> {
    if !directory.exists() {
        return Ok(());
    }
    let mut entries = fs::read_dir(directory).map_err(Error::file_access(directory))?;
    match entries.next() {
        None => Ok(()),
        Some(_) => Err(Error::DirectoryNotEmpty {
            path: directory.to_owned(),
        }),
    }
}

fn link_skills(directory: &Path) -> Result<(), Error> {
    let link = directory.join(SKILLS_LINK);
    if let Some(folder) = link.parent() {
        create_folder(folder)?;
    }
    std::os::unix::fs::symlink(SKILLS_LINK_TARGET, &link).map_err(Error::file_access(&link))
}

fn initialize_git(directory: &Path) -> Result<(), Error> {
    run_git(directory, &["init", "--quiet"])
        .map(|_| ())
        .map_err(|reason| Error::GitInitFailed {
            path: directory.to_owned(),
            reason,
        })
}
