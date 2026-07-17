//! E2E: `lingshu auth` CLI for Grok / xAI (env-based API key).

use std::fs;
use std::process::Command;

use tempfile::tempdir;

fn lingshu(home: &std::path::Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_lingshu"));
    cmd.env("HOME", home);
    cmd
}

#[test]
fn auth_list_includes_grok_line() {
    let home = tempdir().expect("home");
    fs::create_dir_all(home.path().join(".lingshu")).expect("dir");

    let output = lingshu(home.path())
        .args(["auth", "list"])
        .output()
        .expect("run");

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("grok"),
        "expected grok in auth list:\n{stdout}"
    );
}

#[test]
fn auth_status_grok_without_credentials() {
    let home = tempdir().expect("home");
    fs::create_dir_all(home.path().join(".lingshu")).expect("dir");

    let output = lingshu(home.path())
        .args(["auth", "status", "grok"])
        .output()
        .expect("run");

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("grok") || stdout.contains("xai"));
    assert!(stdout.contains("lingshu auth add grok"));
}

#[test]
fn auth_status_grok_with_env_key() {
    let home = tempdir().expect("home");
    fs::create_dir_all(home.path().join(".lingshu")).expect("dir");

    let output = lingshu(home.path())
        .env("XAI_API_KEY", "test-key")
        .args(["auth", "status", "grok"])
        .output()
        .expect("run");

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("configured: yes"));
}

#[test]
fn auth_add_grok_accepts_static_token() {
    let home = tempdir().expect("home");
    fs::create_dir_all(home.path().join(".lingshu")).expect("dir");

    let output = lingshu(home.path())
        .args(["auth", "add", "grok", "--token", "test-key"])
        .output()
        .expect("run");

    assert!(
        output.status.success(),
        "expected success, stderr: {}, stdout: {}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("XAI_API_KEY"));
}