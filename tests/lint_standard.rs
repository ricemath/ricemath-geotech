//! Tests of the lint standard v1 check: `tools/lint/check_lints.py`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Given the repository, when the check runs, then it exits 0.
#[test]
fn check_passes_on_the_repository() {
    let out = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Given an `#[allow]` line added to a file of src/, when the check runs, then it fails and names the file.
#[test]
fn check_fails_on_an_allow_attribute() {
    let dir = std::env::temp_dir().join(format!("lint_standard_{}", std::process::id()));
    fs::create_dir_all(dir.join("tools/lint")).unwrap();
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::copy(
        root().join("tools/lint/check_lints.py"),
        dir.join("tools/lint/check_lints.py"),
    )
    .unwrap();
    fs::write(dir.join("src/lib.rs"), "#![forbid(unsafe_code)]\n").unwrap();
    fs::write(
        dir.join("src/extra.rs"),
        format!(
            "#[{}(clippy::panic)]\nfn f() {{}}\n",
            "al".to_owned() + "low"
        ),
    )
    .unwrap();
    let out = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py"])
        .current_dir(&dir)
        .output()
        .unwrap();
    fs::remove_dir_all(&dir).unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("src/extra.rs"));
}
