use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

/// Runs the CLI with a fake home, so the real startup files are never touched.
fn zugzug(home: &Path, shell: &str, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_zugzug"))
        .args(arguments)
        .current_dir(home)
        .env("HOME", home)
        .env("SHELL", shell)
        .env_remove("ZDOTDIR")
        .env_remove("ZUGZUG_WORKSPACE")
        .output()
        .unwrap()
}

fn standard_error(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn standard_output(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn init_creates_a_workspace_and_sets_the_variable() {
    let home = TempDir::new().unwrap();
    let startup_file = home.path().join(".zshrc");
    fs::write(&startup_file, "alias ll='ls -l'").unwrap();

    let output = zugzug(home.path(), "/usr/bin/zsh", &["init", "work space"]);

    assert!(output.status.success(), "{}", standard_error(&output));
    let workspace = home.path().join("work space");
    for path in [
        "zugzug.toml",
        "documentation/index.md",
        "documentation/log.md",
        "agents/.gitkeep",
        "runs/.gitkeep",
        ".gitignore",
        ".git",
    ] {
        assert!(workspace.join(path).exists(), "missing {path}");
    }
    let export_line = format!("export ZUGZUG_WORKSPACE='{}'", workspace.display());
    assert_eq!(
        fs::read_to_string(&startup_file).unwrap(),
        format!("alias ll='ls -l'\n\n# Added by zugzug init\n{export_line}\n")
    );
    assert!(standard_output(&output).contains(&export_line));
}

#[test]
fn init_uses_bashrc_for_bash() {
    let home = TempDir::new().unwrap();

    zugzug(home.path(), "/bin/bash", &["init", "workspace"]);

    assert!(home.path().join(".bashrc").exists());
    assert!(!home.path().join(".zshrc").exists());
}

#[test]
fn init_leaves_a_different_value_alone() {
    let home = TempDir::new().unwrap();
    let startup_file = home.path().join(".zshrc");
    let original = "export ZUGZUG_WORKSPACE=/somewhere/else\n";
    fs::write(&startup_file, original).unwrap();

    let output = zugzug(home.path(), "/usr/bin/zsh", &["init", "workspace"]);

    assert!(output.status.success());
    assert_eq!(fs::read_to_string(&startup_file).unwrap(), original);
    assert!(standard_output(&output).contains("Did not change"));
}

#[test]
fn init_can_skip_the_startup_file() {
    let home = TempDir::new().unwrap();

    zugzug(
        home.path(),
        "/usr/bin/zsh",
        &["init", "workspace", "--no-shell-config"],
    );

    assert!(home.path().join("workspace/zugzug.toml").exists());
    assert!(!home.path().join(".zshrc").exists());
}

#[test]
fn init_refuses_a_directory_with_content() {
    let home = TempDir::new().unwrap();
    let directory = home.path().join("workspace");
    fs::create_dir(&directory).unwrap();
    fs::write(directory.join("notes.md"), "mine").unwrap();

    let output = zugzug(home.path(), "/usr/bin/zsh", &["init", "workspace"]);

    assert!(!output.status.success());
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
    assert!(!home.path().join(".zshrc").exists());
}

#[test]
fn run_needs_a_real_workspace() {
    let home = TempDir::new().unwrap();
    let run = ["run", "inbox", "morning-triage"];

    let unset = zugzug(home.path(), "/usr/bin/zsh", &run);
    assert!(standard_error(&unset).contains("no workspace"));

    let not_a_workspace = [&run[..], &["--workspace", "."]].concat();
    let wrong = zugzug(home.path(), "/usr/bin/zsh", &not_a_workspace);
    assert!(standard_error(&wrong).contains("not a zugzug workspace"));

    zugzug(home.path(), "/usr/bin/zsh", &["init", "workspace"]);
    let valid = [&run[..], &["--workspace", "workspace"]].concat();
    let found = zugzug(home.path(), "/usr/bin/zsh", &valid);
    assert!(standard_error(&found).contains("not implemented yet"));
}

const SKILL: &str = "skills/okf/SKILL.md";

/// Creates a workspace with everything committed.
fn committed_workspace(home: &Path) -> std::path::PathBuf {
    let output = zugzug(home, "/usr/bin/zsh", &["init", "workspace"]);
    assert!(output.status.success(), "{}", standard_error(&output));
    let workspace = home.join("workspace");
    commit_all(&workspace);
    workspace
}

fn commit_all(workspace: &Path) {
    for arguments in [
        &["add", "--all"][..],
        &["-c", "user.name=t", "-c", "user.email=t@example.com"],
    ] {
        let mut git = Command::new("git");
        git.args(arguments).current_dir(workspace);
        if arguments[0] == "-c" {
            git.args(["commit", "--quiet", "--no-gpg-sign", "--message", "test"]);
        }
        assert!(git.output().unwrap().status.success());
    }
}

fn update(home: &Path, extra: &[&str]) -> Output {
    let arguments = [&["update", "--workspace", "workspace"], extra].concat();
    zugzug(home, "/usr/bin/zsh", &arguments)
}

#[test]
fn init_installs_the_managed_files() {
    let home = TempDir::new().unwrap();
    let workspace = committed_workspace(home.path());

    assert!(workspace.join(SKILL).exists());
    assert!(workspace.join("skills/okf/scripts/validate.py").exists());
    assert!(workspace.join(".claude/agents/okf-read-only.md").exists());
    assert!(workspace.join(".claude/skills/okf/SKILL.md").exists());
    let config = fs::read_to_string(workspace.join("zugzug.toml")).unwrap();
    assert!(config.contains(r#""skills/okf""#), "{config}");
    assert!(config.contains("changes you make to"), "{config}");
    assert!(standard_output(&update(home.path(), &[])).contains("unchanged  skills/okf"));
}

#[test]
fn update_replaces_managed_files_only() {
    let home = TempDir::new().unwrap();
    let workspace = committed_workspace(home.path());
    let shipped = fs::read_to_string(workspace.join(SKILL)).unwrap();
    fs::write(workspace.join(SKILL), "edited").unwrap();
    fs::write(workspace.join("skills/okf/extra.md"), "extra").unwrap();
    fs::create_dir(workspace.join("skills/mine")).unwrap();
    fs::write(workspace.join("skills/mine/SKILL.md"), "mine").unwrap();
    commit_all(&workspace);

    let output = update(home.path(), &[]);

    assert!(output.status.success(), "{}", standard_error(&output));
    assert!(standard_output(&output).contains("updated    skills/okf"));
    assert_eq!(fs::read_to_string(workspace.join(SKILL)).unwrap(), shipped);
    assert!(!workspace.join("skills/okf/extra.md").exists());
    assert_eq!(
        fs::read_to_string(workspace.join("skills/mine/SKILL.md")).unwrap(),
        "mine"
    );
}

#[test]
fn update_refuses_to_lose_uncommitted_changes_without_force() {
    let home = TempDir::new().unwrap();
    let workspace = committed_workspace(home.path());
    fs::write(workspace.join(SKILL), "edited").unwrap();

    let refused = update(home.path(), &[]);
    assert!(!refused.status.success());
    assert!(standard_error(&refused).contains(SKILL));
    assert_eq!(fs::read_to_string(workspace.join(SKILL)).unwrap(), "edited");

    assert!(update(home.path(), &["--force"]).status.success());
    assert_ne!(fs::read_to_string(workspace.join(SKILL)).unwrap(), "edited");
}

#[test]
fn update_never_takes_over_a_skill_it_did_not_install() {
    let home = TempDir::new().unwrap();
    let workspace = committed_workspace(home.path());
    fs::write(workspace.join("zugzug.toml"), "workspace_version = 1\n").unwrap();
    fs::write(workspace.join(SKILL), "mine").unwrap();
    commit_all(&workspace);

    let output = update(home.path(), &["--force"]);

    assert!(standard_error(&output).contains("not installed by zugzug"));
    assert_eq!(fs::read_to_string(workspace.join(SKILL)).unwrap(), "mine");
}

#[test]
fn update_removes_what_is_no_longer_shipped() {
    let home = TempDir::new().unwrap();
    let workspace = committed_workspace(home.path());
    fs::create_dir(workspace.join("skills/retired")).unwrap();
    fs::write(workspace.join("skills/retired/SKILL.md"), "old").unwrap();
    add_managed_path(&workspace, "skills/retired");
    commit_all(&workspace);

    let output = update(home.path(), &[]);

    assert!(standard_output(&output).contains("removed    skills/retired"));
    assert!(!workspace.join("skills/retired").exists());
}

#[test]
fn update_never_deletes_outside_the_managed_folders() {
    let home = TempDir::new().unwrap();
    let workspace = committed_workspace(home.path());
    add_managed_path(&workspace, "documentation");
    commit_all(&workspace);

    let output = update(home.path(), &["--force"]);

    assert!(!output.status.success());
    assert!(workspace.join("documentation/index.md").exists());
}

fn add_managed_path(workspace: &Path, path: &str) {
    let config = workspace.join("zugzug.toml");
    let content = fs::read_to_string(&config).unwrap();
    let extended = content.replace("paths = [", &format!("paths = [\"{path}\", "));
    assert_ne!(content, extended);
    fs::write(&config, extended).unwrap();
}
