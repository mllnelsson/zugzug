use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::error::Error;
use crate::workspace::WORKSPACE_VARIABLE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shell {
    Zsh,
    Bash,
}

#[derive(Debug, PartialEq)]
pub enum ConfigChange {
    Added,
    AlreadySet,
    /// The variable is set to something else. That line is the user's to change.
    SetDifferently {
        line: String,
    },
}

/// Recognizes the shell from the value of `$SHELL`.
pub fn detect_shell(shell_path: &str) -> Option<Shell> {
    match Path::new(shell_path).file_name()?.to_str()? {
        "zsh" => Some(Shell::Zsh),
        "bash" => Some(Shell::Bash),
        _ => None,
    }
}

/// Returns the startup file that the shell reads in every interactive session.
pub fn startup_file(shell: Shell, home: &Path, zsh_directory: Option<&Path>) -> PathBuf {
    match shell {
        Shell::Zsh => zsh_directory.unwrap_or(home).join(".zshrc"),
        Shell::Bash => home.join(".bashrc"),
    }
}

/// Builds the line that sets the workspace variable, quoted for zsh and bash.
pub fn export_line(workspace: &Path) -> String {
    let quoted = workspace.to_string_lossy().replace('\'', r"'\''");
    format!("export {WORKSPACE_VARIABLE}='{quoted}'")
}

/// Adds the export line to the startup file, unless the variable is set there already.
pub fn add_export(startup_file: &Path, export_line: &str) -> Result<ConfigChange, Error> {
    let current = match fs::read_to_string(startup_file) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(Error::file_access(startup_file)(error)),
    };

    if let Some(line) = find_export(&current) {
        return Ok(if line == export_line {
            ConfigChange::AlreadySet
        } else {
            ConfigChange::SetDifferently {
                line: line.to_owned(),
            }
        });
    }

    // Appending keeps the rest of the file, its permissions and any symlink intact.
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(startup_file)
        .and_then(|mut file| file.write_all(addition(&current, export_line).as_bytes()))
        .map_err(Error::file_access(startup_file))?;
    Ok(ConfigChange::Added)
}

/// Finds the last line that sets the variable, which is the one that wins.
fn find_export(content: &str) -> Option<&str> {
    let assignment = format!("{WORKSPACE_VARIABLE}=");
    content.lines().map(str::trim).rfind(|line| {
        line.strip_prefix("export ")
            .unwrap_or(line)
            .trim_start()
            .starts_with(&assignment)
    })
}

fn addition(current: &str, export_line: &str) -> String {
    let separator = match current {
        "" => "",
        content if content.ends_with('\n') => "\n",
        _ => "\n\n",
    };
    format!("{separator}# Added by zugzug init\n{export_line}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_supported_shells_only() {
        assert_eq!(detect_shell("/usr/bin/zsh"), Some(Shell::Zsh));
        assert_eq!(detect_shell("/bin/bash"), Some(Shell::Bash));
        assert_eq!(detect_shell("/usr/bin/fish"), None);
        assert_eq!(detect_shell(""), None);
    }

    #[test]
    fn zsh_directory_overrides_home() {
        let home = Path::new("/home/peon");

        assert_eq!(
            startup_file(Shell::Zsh, home, None),
            Path::new("/home/peon/.zshrc")
        );
        assert_eq!(
            startup_file(Shell::Zsh, home, Some(Path::new("/config/zsh"))),
            Path::new("/config/zsh/.zshrc")
        );
    }

    #[test]
    fn export_line_quotes_the_path() {
        assert_eq!(
            export_line(Path::new("/home/peon/it's $HOME")),
            r"export ZUGZUG_WORKSPACE='/home/peon/it'\''s $HOME'"
        );
    }

    #[test]
    fn find_export_ignores_comments_and_other_variables() {
        let content = "# export ZUGZUG_WORKSPACE=/old\nexport MY_ZUGZUG_WORKSPACE=/other\n";

        assert_eq!(find_export(content), None);
    }

    #[test]
    fn addition_never_joins_an_unfinished_line() {
        assert!(addition("alias ll='ls -l'", "export A=1").starts_with("\n\n#"));
    }
}
