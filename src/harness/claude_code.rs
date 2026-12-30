use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use super::{Session, SessionReport};
use crate::error::Error;

const READING_TOOLS: &str = "Read,Grep,Glob,Skill,Agent,Bash";
const WRITING_TOOLS: &str = ",Edit,Write";

/// Commands every agent may run. They only read, and the okf skill relies on them.
const OKF_SCRIPTS: [&str; 2] = ["scan.py", "validate.py"];
const OKF_SCRIPT_FOLDERS: [&str; 2] = ["skills/okf/scripts", ".claude/skills/okf/scripts"];

/// Files no agent may change, whatever its `can_write` says.
const PROTECTED: [&str; 4] = ["/.claude/**", "/.git/**", "/.env", "/zugzug.toml"];

/// Variables a session needs to start, sign in and reach the network. The rest of the
/// user's environment stays out, because it can hold credentials the agent was not given.
const PASSED_VARIABLES: [&str; 22] = [
    "HOME",
    "PATH",
    "USER",
    "LOGNAME",
    "SHELL",
    "LANG",
    "LC_ALL",
    "TERM",
    "TMPDIR",
    "TZ",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "NO_PROXY",
    "SSL_CERT_FILE",
    "NODE_EXTRA_CA_CERTS",
    "XDG_CONFIG_HOME",
    "XDG_RUNTIME_DIR",
    "DBUS_SESSION_BUS_ADDRESS",
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_BASE_URL",
    "CLAUDE_CODE_OAUTH_TOKEN",
    "CLAUDE_CONFIG_DIR",
];

/// Refuses workspace settings that grant access. Claude Code adds them to the rules below, so
/// every agent would get them.
pub fn check_settings(workspace: &Path) -> Result<(), Error> {
    let path = workspace.join(".claude/settings.json");
    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(Error::file_access(&path)(error)),
    };
    let reason = match serde_json::from_str::<Value>(&content) {
        Ok(settings) => ["allow", "additionalDirectories"]
            .into_iter()
            .find(|key| {
                let value = &settings["permissions"][key];
                !value.is_null() && value.as_array().is_none_or(|rules| !rules.is_empty())
            })
            .map(|key| {
                format!(
                    "permissions.{key} would apply to every agent. Move it to \
                     .claude/settings.local.json, which agents do not get"
                )
            }),
        Err(error) => Some(error.to_string()),
    };
    reason.map_or(Ok(()), |reason| Err(Error::InvalidConfig { path, reason }))
}

/// Builds the command that runs the session. The prompt goes to its standard input.
pub fn session_command(session: &Session) -> Command {
    let mut command = Command::new("claude");
    command
        .args(session_arguments(session))
        .current_dir(&session.workspace)
        .env_clear()
        .envs(PASSED_VARIABLES.iter().filter_map(|name| {
            let value = env::var_os(name)?;
            Some((name, value))
        }))
        .envs(&session.secrets)
        .env("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1");
    command
}

fn session_arguments(session: &Session) -> Vec<String> {
    let agent = session.agent;
    let mut tools = READING_TOOLS.to_owned();
    if !agent.can_write.is_empty() {
        tools.push_str(WRITING_TOOLS);
    }

    let mut arguments: Vec<String> = [
        "--print",
        "--verbose",
        "--output-format",
        "stream-json",
        "--no-session-persistence",
        // Refuse everything that is not allowed below, instead of asking.
        "--permission-mode",
        "dontAsk",
        // Leave out the user's own settings and connections.
        "--setting-sources",
        "project",
        "--strict-mcp-config",
        "--tools",
        &tools,
        "--max-budget-usd",
        &agent.max_cost_usd.to_string(),
        "--append-system-prompt",
        &session.instructions,
    ]
    .map(str::to_owned)
    .to_vec();

    if let Some(model) = &agent.model {
        arguments.extend(["--model".to_owned(), model.clone()]);
    }
    if !session.connection_files.is_empty() {
        arguments.push("--mcp-config".to_owned());
        arguments.extend(
            session
                .connection_files
                .iter()
                .map(|path| path.to_string_lossy().into_owned()),
        );
    }
    arguments.push("--allowedTools".to_owned());
    arguments.extend(allow_rules(session));
    arguments.push("--disallowedTools".to_owned());
    arguments.extend(deny_rules(session));
    arguments
}

fn allow_rules(session: &Session) -> Vec<String> {
    let agent = session.agent;
    let okf_commands = OKF_SCRIPT_FOLDERS.iter().flat_map(|folder| {
        let absolute = session
            .workspace
            .join(folder)
            .to_string_lossy()
            .into_owned();
        OKF_SCRIPTS.iter().flat_map(move |script| {
            [
                format!("python3 {folder}/{script}"),
                format!("python3 {absolute}/{script}"),
            ]
        })
    });

    let mut rules: Vec<String> = okf_commands
        .chain(["date".to_owned()])
        .chain(agent.can_run.iter().cloned())
        .flat_map(|command| [format!("Bash({command})"), format!("Bash({command} *)")])
        .collect();
    // An Edit rule covers every tool that writes files.
    rules.extend(
        agent
            .can_write
            .iter()
            .map(|folder| format!("Edit(/{}/**)", folder.trim_end_matches('/'))),
    );
    rules.extend(agent.connections.iter().flat_map(|(connection, tools)| {
        tools
            .iter()
            .map(move |tool| format!("mcp__{connection}__{tool}"))
    }));
    rules
}

fn deny_rules(session: &Session) -> Vec<String> {
    let mut rules = vec!["Read(/.env)".to_owned()];
    rules.extend(PROTECTED.iter().map(|path| format!("Edit({path})")));
    rules.extend(
        session
            .protected_paths
            .iter()
            .flat_map(|path| [format!("Edit(/{path})"), format!("Edit(/{path}/**)")]),
    );
    rules
}

/// Reads the outcome from the transcript that the session wrote.
pub fn read_report(transcript: &str) -> SessionReport {
    let events: Vec<Value> = transcript
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let Some(result) = events.iter().rfind(|event| event["type"] == "result") else {
        return SessionReport {
            problem: Some("the session ended without a result".to_owned()),
            ..SessionReport::default()
        };
    };

    let summary = result["result"].as_str().map(str::to_owned);
    let succeeded = result["subtype"] == "success" && result["is_error"] != true;
    let problem = if succeeded {
        failed_connection(&events)
    } else {
        let kind = result["subtype"].as_str().unwrap_or("unknown error");
        Some(match &summary {
            Some(message) if kind == "success" => message.clone(),
            _ => kind.to_owned(),
        })
    };
    SessionReport {
        summary,
        problem,
        cost_usd: result["total_cost_usd"].as_f64(),
        denied: result["permission_denials"]
            .as_array()
            .into_iter()
            .flatten()
            .map(describe_denial)
            .collect(),
    }
}

/// An agent without its connection can finish happily and have done nothing useful.
fn failed_connection(events: &[Value]) -> Option<String> {
    let start = events.iter().find(|event| event["subtype"] == "init")?;
    start["mcp_servers"]
        .as_array()?
        .iter()
        .find(|server| matches!(server["status"].as_str(), Some("failed" | "needs-auth")))
        .map(|server| {
            let name = server["name"].as_str().unwrap_or("unknown");
            let status = server["status"].as_str().unwrap_or("failed");
            format!("the connection {name} did not start ({status})")
        })
}

fn describe_denial(denial: &Value) -> String {
    let tool = denial["tool_name"].as_str().unwrap_or("unknown tool");
    let input = &denial["tool_input"];
    ["command", "file_path", "path"]
        .iter()
        .find_map(|key| input[key].as_str())
        .map_or_else(|| tool.to_owned(), |detail| format!("{tool}: {detail}"))
}

/// Says what to do when the program itself is missing.
pub fn start_problem(error: &std::io::Error, workspace: &Path) -> String {
    match error.kind() {
        std::io::ErrorKind::NotFound if workspace.is_dir() => {
            "Claude Code was not found. Install it, and check that `claude` is on the PATH"
                .to_owned()
        }
        _ => error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::agent::Agent;

    fn arguments(agent: &str) -> Vec<String> {
        let agent: Agent = toml_edit::de::from_str(agent).unwrap();
        session_arguments(&Session {
            workspace: "/work".into(),
            agent: &agent,
            instructions: String::new(),
            connection_files: Vec::new(),
            protected_paths: vec!["skills/okf".to_owned()],
            secrets: BTreeMap::new(),
        })
    }

    fn has(arguments: &[String], expected: &str) -> bool {
        arguments.iter().any(|argument| argument == expected)
    }

    #[test]
    fn an_agent_without_permissions_cannot_write() {
        let arguments = arguments("");

        assert!(has(&arguments, READING_TOOLS));
        assert!(!arguments.iter().any(|argument| argument.contains("Write")));
        assert!(has(&arguments, "--strict-mcp-config"));
        assert!(has(&arguments, "dontAsk"));
    }

    #[test]
    fn permissions_become_exact_rules() {
        let arguments = arguments(
            "can_write = [\"documentation\"]\ncan_run = [\"git status\"]\n\
             [connections]\nmail = [\"search\"]",
        );

        for rule in [
            "Edit(/documentation/**)",
            "Bash(git status *)",
            "mcp__mail__search",
        ] {
            assert!(has(&arguments, rule), "missing {rule}");
        }
        assert!(!has(&arguments, "mcp__mail"));
    }

    #[test]
    fn managed_files_and_secrets_are_always_protected() {
        let arguments = arguments("can_write = [\"skills\"]");
        let denied = arguments
            .iter()
            .position(|argument| argument == "--disallowedTools")
            .unwrap();

        for rule in ["Edit(/skills/okf/**)", "Read(/.env)", "Edit(/zugzug.toml)"] {
            assert!(has(&arguments[denied..], rule), "missing {rule}");
        }
    }

    #[test]
    fn reports_success_cost_and_denials() {
        let report = read_report(
            r#"{"type":"system","subtype":"init","mcp_servers":[{"name":"mail","status":"connected"}]}
not json
{"type":"result","subtype":"success","is_error":false,"result":"Done.","total_cost_usd":0.25,"permission_denials":[{"tool_name":"Bash","tool_input":{"command":"rm x"}},{"tool_name":"mcp__mail__send","tool_input":{}}]}"#,
        );

        assert_eq!(
            report,
            SessionReport {
                summary: Some("Done.".to_owned()),
                problem: None,
                cost_usd: Some(0.25),
                denied: vec!["Bash: rm x".to_owned(), "mcp__mail__send".to_owned()],
            }
        );
    }

    #[test]
    fn reports_every_kind_of_failure() {
        for (transcript, expected) in [
            ("", "without a result"),
            (
                r#"{"type":"result","subtype":"error_max_budget_usd","is_error":true}"#,
                "error_max_budget_usd",
            ),
            (
                r#"{"type":"result","subtype":"success","is_error":true,"result":"Not logged in"}"#,
                "Not logged in",
            ),
            (
                "{\"subtype\":\"init\",\"mcp_servers\":[{\"name\":\"mail\",\"status\":\"failed\"}]}\n\
                 {\"type\":\"result\",\"subtype\":\"success\",\"result\":\"ok\"}",
                "connection mail did not start",
            ),
        ] {
            let problem = read_report(transcript).problem.unwrap_or_default();
            assert!(problem.contains(expected), "{problem:?} for {transcript:?}");
        }
    }
}
