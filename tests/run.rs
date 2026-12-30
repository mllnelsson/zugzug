//! Runs agents against a stand-in for Claude Code, so the tests cost nothing.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

use tempfile::TempDir;

const SUCCESS: &str = r#"echo '{"type":"result","subtype":"success","is_error":false,"result":"All done.","total_cost_usd":0.5,"permission_denials":[]}'"#;

struct Fixture {
    home: TempDir,
}

impl Fixture {
    /// Creates a workspace with one agent and playbook. `session` is what `claude` does.
    fn new(agent: &str, session: &str) -> Fixture {
        let fixture = Fixture {
            home: TempDir::new().unwrap(),
        };
        let binary = fixture.home.path().join("bin/claude");
        fs::create_dir(binary.parent().unwrap()).unwrap();
        fs::write(&binary, format!("#!/bin/sh\n{session}\n")).unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        let created = fixture.zugzug(&["init", "workspace", "--no-shell-config"]);
        assert!(created.status.success());
        fixture.write("agents/inbox.toml", agent);
        fixture.write("playbooks/triage.md", "Triage the inbox.");
        fixture
    }

    fn workspace(&self) -> PathBuf {
        self.home.path().join("workspace")
    }

    fn write(&self, path: &str, content: &str) {
        fs::write(self.workspace().join(path), content).unwrap();
    }

    fn command(&self, arguments: &[&str]) -> Command {
        let path = format!(
            "{}:{}",
            self.home.path().join("bin").display(),
            std::env::var("PATH").unwrap()
        );
        let mut command = Command::new(env!("CARGO_BIN_EXE_zugzug"));
        command
            .args(arguments)
            .current_dir(self.home.path())
            .env("HOME", self.home.path())
            .env("PATH", path)
            .env("ZUGZUG_WORKSPACE", "workspace")
            .env("UNRELATED_TOKEN", "from-my-shell");
        command
    }

    fn zugzug(&self, arguments: &[&str]) -> Output {
        self.command(arguments).output().unwrap()
    }

    fn run(&self) -> Output {
        self.zugzug(&["run", "inbox", "triage"])
    }

    fn list(&self) -> String {
        text(&self.zugzug(&["runs", "list"]).stdout)
    }

    fn run_folders(&self) -> Vec<PathBuf> {
        fs::read_dir(self.workspace().join("runs"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.join("run.json").exists())
            .collect()
    }

    fn start(&self) -> Child {
        self.command(&["run", "inbox", "triage"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn wait_for(path: &Path) {
    for _ in 0..200 {
        if path.exists() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    panic!("{} never appeared", path.display());
}

#[test]
fn a_successful_run_is_recorded() {
    let fixture = Fixture::new("", &format!("cat > prompt-seen\n{SUCCESS}"));

    let output = fixture.run();

    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(text(&output.stdout).contains("All done."));
    let prompt = fs::read_to_string(fixture.workspace().join("prompt-seen")).unwrap();
    assert_eq!(prompt, "Triage the inbox.");
    let folders = fixture.run_folders();
    assert_eq!(folders.len(), 1);
    for file in ["run.json", "transcript.jsonl", "summary.md", "errors.log"] {
        assert!(folders[0].join(file).exists(), "missing {file}");
    }
    assert!(fixture.list().contains("succeeded       $0.50"));
}

#[test]
fn a_failed_session_fails_the_command() {
    let fixture = Fixture::new("", "echo broken >&2; exit 3");

    let output = fixture.run();

    assert!(!output.status.success());
    assert!(text(&output.stderr).contains("without a result"));
    assert!(fixture.list().contains("failed"));
}

#[test]
fn the_session_gets_named_secrets_and_nothing_else() {
    let fixture = Fixture::new(
        "secrets = [\"MAIL_TOKEN\"]",
        &format!("env > environment\n{SUCCESS}"),
    );
    fixture.write(".env", "MAIL_TOKEN=mail-secret\nBANK_TOKEN=bank-secret\n");

    assert!(fixture.run().status.success());

    let environment = fs::read_to_string(fixture.workspace().join("environment")).unwrap();
    assert!(environment.contains("MAIL_TOKEN=mail-secret"));
    assert!(!environment.contains("bank-secret"));
    assert!(!environment.contains("from-my-shell"));
}

#[test]
fn the_session_gets_the_workspace_rules() {
    let fixture = Fixture::new("", &format!("echo \"$@\" > arguments\n{SUCCESS}"));
    fixture.write("CLAUDE.md", "Always answer in Swedish.");

    assert!(fixture.run().status.success());

    let arguments = fs::read_to_string(fixture.workspace().join("arguments")).unwrap();
    assert!(arguments.contains("Always answer in Swedish."));
}

#[test]
fn a_wrong_setting_never_starts_a_session() {
    for (agent, expected) in [
        ("can_wirte = []", "can_wirte"),
        ("secrets = [\"MAIL_TOKEN\"]", "MAIL_TOKEN"),
        (
            "[connections]\nmail = [\"search\"]",
            "connections/mail.json",
        ),
    ] {
        let fixture = Fixture::new(agent, "touch started");
        fixture.write(".env", "OTHER=1\n");

        let output = fixture.run();

        assert!(!output.status.success());
        let message = text(&output.stderr);
        assert!(message.contains(expected), "{message}");
        assert!(!fixture.workspace().join("started").exists());
        assert!(fixture.run_folders().is_empty());
    }
}

#[test]
fn an_agent_never_runs_twice_at_once() {
    let fixture = Fixture::new("", &format!("touch started; sleep 2\n{SUCCESS}"));
    let mut first = fixture.start();
    wait_for(&fixture.workspace().join("started"));

    let second = fixture.run();

    assert!(text(&second.stderr).contains("already running"));
    assert!(fixture.list().contains("running"));
    assert!(first.wait().unwrap().success());
    assert_eq!(fixture.run_folders().len(), 1);
}

#[test]
fn a_killed_run_keeps_its_lock_until_the_session_ends() {
    let fixture = Fixture::new("", "touch started; exec sleep 2");
    let started = fixture.workspace().join("started");
    let mut run = fixture.start();
    wait_for(&started);

    run.kill().unwrap();
    run.wait().unwrap();

    assert!(text(&fixture.run().stderr).contains("already running"));
    for _ in 0..200 {
        if fixture.list().contains("interrupted") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    assert!(fixture.list().contains("interrupted"), "{}", fixture.list());

    // A new run of the same agent does not bring the old one back to life.
    fs::remove_file(&started).unwrap();
    let mut next = fixture.start();
    wait_for(&started);
    let list = fixture.list();
    assert!(list.contains("interrupted"), "{list}");
    assert!(list.contains("running"), "{list}");
    next.wait().unwrap();
}

#[test]
fn a_broken_record_does_not_hide_other_runs() {
    let fixture = Fixture::new("", SUCCESS);
    assert!(fixture.run().status.success());
    fs::create_dir(fixture.workspace().join("runs/broken")).unwrap();
    fixture.write("runs/broken/run.json", "");

    let output = fixture.zugzug(&["runs", "list"]);

    assert!(output.status.success());
    assert!(text(&output.stdout).contains("succeeded"));
    assert!(text(&output.stderr).contains("runs/broken/run.json"));
}

#[test]
fn workspace_settings_cannot_widen_access() {
    let fixture = Fixture::new("", &format!("touch started\n{SUCCESS}"));
    for settings in [
        r#"{"permissions":{"allow":["Bash(npm *)"]}}"#,
        r#"{"permissions":{"additionalDirectories":["/etc"]}}"#,
        "not json",
    ] {
        fixture.write(".claude/settings.json", settings);

        let output = fixture.run();

        assert!(!output.status.success(), "accepted {settings}");
        assert!(text(&output.stderr).contains(".claude/settings.json"));
        assert!(!fixture.workspace().join("started").exists());
    }

    fixture.write(
        ".claude/settings.json",
        r#"{"permissions":{"allow":[],"deny":["WebFetch"]}}"#,
    );
    assert!(fixture.run().status.success());
}

#[test]
fn outdated_managed_files_give_a_warning() {
    let fixture = Fixture::new("", SUCCESS);
    let marker = fixture.workspace().join("zugzug.toml");
    let content = fs::read_to_string(&marker).unwrap();
    fs::write(&marker, content.replace("version = \"0", "version = \"9")).unwrap();

    assert!(text(&fixture.run().stderr).contains("zugzug update"));
}
