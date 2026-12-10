//! The reading speed resolves flag first, then config, then the 265 default.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

/// 530 words: 2 minutes at 265 wpm, 1 minute at 530 wpm.
fn document(dir: &Path) -> std::path::PathBuf {
    let path = dir.join("doc.md");
    fs::write(&path, "word ".repeat(530)).expect("write document");
    path
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_readtime"))
        .env("NO_COLOR", "1")
        .env("XDG_CONFIG_HOME", dir)
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run readtime")
}

fn stdout(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).expect("utf8")
}

#[test]
fn default_is_265_wpm() {
    let dir = TempDir::new().unwrap();
    let doc = document(dir.path());
    let out = run(dir.path(), &[doc.to_str().unwrap()]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("2 min"), "{}", stdout(&out));
}

#[test]
fn flag_overrides_the_default() {
    let dir = TempDir::new().unwrap();
    let doc = document(dir.path());
    let out = run(dir.path(), &["-w", "530", doc.to_str().unwrap()]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("1 min"), "{}", stdout(&out));
}

#[test]
fn config_wpm_applies_without_a_flag() {
    let dir = TempDir::new().unwrap();
    let doc = document(dir.path());
    let config = dir.path().join("custom.yml");
    fs::write(&config, "wpm: 530\n").unwrap();
    let out = run(
        dir.path(),
        &["--config", config.to_str().unwrap(), doc.to_str().unwrap()],
    );
    assert!(out.status.success());
    assert!(stdout(&out).contains("1 min"), "{}", stdout(&out));
}

#[test]
fn flag_overrides_config() {
    let dir = TempDir::new().unwrap();
    let doc = document(dir.path());
    let config = dir.path().join("custom.yml");
    fs::write(&config, "wpm: 530\n").unwrap();
    let out = run(
        dir.path(),
        &[
            "--config",
            config.to_str().unwrap(),
            "-w",
            "265",
            doc.to_str().unwrap(),
        ],
    );
    assert!(out.status.success());
    assert!(stdout(&out).contains("2 min"), "{}", stdout(&out));
}

#[test]
fn zero_wpm_is_an_error_not_a_panic() {
    let dir = TempDir::new().unwrap();
    let doc = document(dir.path());
    let out = run(dir.path(), &["-w", "0", doc.to_str().unwrap()]);
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("greater than zero"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
}
