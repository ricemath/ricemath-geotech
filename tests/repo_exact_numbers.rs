//! A test of the repository: the gate check `tools/check_exact_numbers.py`. It runs python3, so it is not in the package.
#![cfg(test)]

use std::fs;
use std::process::Command;

fn run_check(args: &[&str]) -> (bool, String) {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("python3")
        .arg("-I")
        .arg(format!("{root}/tools/check_exact_numbers.py"))
        .args(args)
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn the_check_self_test_passes() {
    let (ok, out) = run_check(&["--self-test"]);
    assert!(ok, "{out}");
}

#[test]
fn the_check_names_file_line_and_literal() {
    let dir = std::env::temp_dir().join(format!("exact_check_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("sample.rs");
    fs::write(
        &file,
        "pub fn third() -> f64 {\n    0.3333333333333333\n}\n",
    )
    .unwrap();
    let path = file.to_str().unwrap();
    let (ok, out) = run_check(&["--file", path]);
    assert!(!ok);
    assert!(
        out.contains(path) && out.contains(":2:") && out.contains("0.3333333333333333"),
        "{out}"
    );
    fs::write(
        &file,
        "pub fn third() -> f64 {\n    0.3333333333333333 // exact-ok: a test of the check\n}\n",
    )
    .unwrap();
    assert!(run_check(&["--file", path]).0);
    let _ = fs::remove_file(&file);
    let _ = fs::remove_dir(&dir);
}
