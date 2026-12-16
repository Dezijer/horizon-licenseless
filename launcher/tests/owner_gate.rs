//! End-to-end checks of the offline launcher's public CLI and MCP entry points.
//! Synthetic fixtures only: no game, Microsoft credentials or downloads required.
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const UNPREPARED: &str = "v2026.10.27.01 is not prepared yet";

fn home() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let version = root.path().join("launcher/versions/v2026.10.27.01");
    std::fs::create_dir_all(&version).unwrap();
    std::fs::write(version.join(".installed"), "").unwrap();
    std::fs::write(
        root.path().join("launcher/accounts.json"),
        r#"{"accounts":[],"selected":null,"offline":["Builder_1"],"offline_selected":"Builder_1"}"#,
    )
    .unwrap();
    root
}

fn launcher(root: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_horizon-launcher"));
    cmd.args(args)
        .current_dir(root)
        .env("HOME", root)
        .env("LANG", "C")
        .env("LC_ALL", "C")
        .env_remove("HORIZON_LAUNCHER_DEVELOPER_OFFLINE")
        .env("HORIZON_HOME", root.join("game"))
        .env("HORIZON_LAUNCHER_HOME", root.join("launcher"))
        .env("XDG_DATA_HOME", root.join("data"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("HORIZON_LAUNCHER_NO_SELF_UPDATE", "1")
        .env("HORIZON_NO_AUDIO", "1")
        .env("HORIZON_TELEMETRY_URL", "off")
        // Memory only: the test never reads the player's keychain.
        .env("HORIZON_NO_KEYCHAIN", "1")
        .env("HORIZON_MSA_CLIENT_ID", "test-client");
    cmd
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

#[test]
fn offline_cli_requires_preparation_not_a_microsoft_session() {
    let temp = home();
    let root = temp.path();
    let out = launcher(root, &["play"]).output().unwrap();
    let said = text(&out);
    assert!(!out.status.success(), "{said}");
    assert!(said.contains(UNPREPARED), "{said}");
    assert!(!said.contains("Sign in"), "{said}");
    assert!(
        said.contains("horizon-launcher prepare --version"),
        "{said}"
    );
    // Nothing of the game ran, and a refusal doesn't rewrite the accounts.
    assert!(!root.join("game/sessions").exists());
    let accounts = std::fs::read_to_string(root.join("launcher/accounts.json")).unwrap();
    assert!(accounts.contains("Builder_1"), "{accounts}");
}

#[test]
fn offline_cli_rejects_requested_accounts_without_creating_sessions() {
    let temp = home();
    let root = temp.path();
    let out = launcher(root, &["play", "--account", "Builder_1"])
        .output()
        .unwrap();
    let said = text(&out);
    assert!(!out.status.success(), "{said}");
    assert!(said.contains("does not use a Microsoft account"), "{said}");
    assert!(!root.join("game/sessions").exists());
}

/// A local executable stands in for the game; these are the actual arguments and
/// inherited environment of the process that the CLI starts, not a source-code check.
#[cfg(target_os = "linux")]
#[test]
fn offline_cli_launches_a_prepared_local_fixture_without_account_state() {
    use std::os::unix::fs::PermissionsExt;
    let temp = home();
    let root = temp.path();
    let version = root.join("launcher/versions/v2026.10.27.01");
    let resources = version.join(".local/horizon-client/26.3");
    std::fs::create_dir_all(&resources).unwrap();
    std::fs::write(
        version.join("research-lock.json"),
        r#"{"minecraft":{"version":"26.3"}}"#,
    )
    .unwrap();
    std::fs::write(resources.join("horizon-resources.json"), "{}").unwrap();
    let probe = version.join("horizon-client");
    std::fs::write(
        &probe,
        r#"#!/bin/sh
set -e
test -z "$HORIZON_SESSION_FILE" 2>/dev/null || exit 1
test -z "$HORIZON_ACCOUNT_SESSIONS" 2>/dev/null || exit 1
test -z "$HORIZON_LAUNCHER_EXE" 2>/dev/null || exit 1
printf '%s\n' "$@" > "$HORIZON_PROBE"
"#,
    )
    .unwrap();
    std::fs::set_permissions(&probe, std::fs::Permissions::from_mode(0o700)).unwrap();
    let captured = root.join("probe-args.txt");
    let out = launcher(root, &["play", "--world", "Local test"])
        .env("HORIZON_SESSION_FILE", "unexpected-session")
        .env("HORIZON_ACCOUNT_SESSIONS", "unexpected-sessions")
        .env("HORIZON_LAUNCHER_EXE", "unexpected-launcher")
        .env("HORIZON_PROBE", &captured)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let captured = std::fs::read_to_string(captured).unwrap();
    let args = captured.lines().collect::<Vec<_>>();
    assert!(
        args.windows(2)
            .any(|a| a == ["--resources", resources.to_str().unwrap()]),
        "{args:?}"
    );
    assert!(
        args.windows(2).any(|a| a == ["--world", "Local test"]),
        "{args:?}"
    );
    assert!(
        !args
            .iter()
            .any(|a| a.starts_with("--session") || a.starts_with("--server")),
        "{args:?}"
    );
    assert!(!root.join("game/sessions").exists());
}

#[test]
fn offline_mcp_requires_preparation_not_a_microsoft_session() {
    let temp = home();
    let root = temp.path();
    let mut child = launcher(root, &["mcp"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let requests = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"play","arguments":{}}}"#,
    ];
    let mut stdin = child.stdin.take().unwrap();
    for r in requests {
        writeln!(stdin, "{r}").unwrap();
    }
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let reply = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .find(|v| v["id"] == 2)
        .expect("a reply to play");
    assert_eq!(reply["result"]["isError"], true, "{reply}");
    let said = reply["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains(UNPREPARED), "{said}");
    assert!(!said.contains("Sign in"), "{said}");
}
