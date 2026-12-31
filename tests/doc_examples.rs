//! Task guides are linked and their displayed Rust results are executable.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repository() -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/guide").is_dir() {
        eprintln!("docs/guide is absent in the crate package; skipping guide checks");
        return None;
    }
    Some(root)
}

fn check(root: &Path, guides: &Path) -> Output {
    Command::new("python3")
        .args([
            "-I",
            "tools/document_examples.py",
            "--rust-only",
            "--guide-dir",
        ])
        .arg(guides)
        .current_dir(root)
        .output()
        .expect("the repository guide checker must run")
}

/// Given the guide index, when all examples run, then at least four guides pass.
#[test]
fn index_links_complete_executable_guides() {
    let Some(root) = repository() else { return };
    let out = check(&root, &root.join("docs/guide"));
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("guides: 7"));
}

/// Given a wrong displayed number, when the guide check runs, then it fails.
#[test]
fn wrong_guide_result_fails() {
    let Some(root) = repository() else { return };
    let temp = std::env::temp_dir().join(format!("geotech-guides-{}", std::process::id()));
    let guides = temp.join("docs/guide");
    fs::create_dir_all(&guides).expect("temporary guide folder");
    for name in [
        "docs/pages/functions.md",
        "docs/pages/settings.md",
        "docs/pages/calibrations.md",
        "spec/uncertainty.md",
        "python/README.md",
    ] {
        let destination = temp.join(name);
        fs::create_dir_all(destination.parent().expect("parent folder"))
            .expect("link target folder");
        fs::copy(root.join(name), destination).expect("copy link target");
    }
    for entry in fs::read_dir(root.join("docs/guide")).expect("guide folder") {
        let entry = entry.expect("guide entry");
        fs::copy(entry.path(), guides.join(entry.file_name())).expect("copy guide");
    }
    let page = guides.join("calculate-effective-stress.md");
    let text = fs::read_to_string(&page).expect("effective stress guide");
    let (before, after) = text.split_once("```output\n").expect("displayed result");
    let (_, rest) = after.split_once('\n').expect("result line");
    fs::write(&page, format!("{before}```output\n-1 Pa\n{rest}")).expect("changed result");
    let out = check(&root, &guides);
    fs::remove_dir_all(&temp).expect("remove temporary guides");
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("output mismatch"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
