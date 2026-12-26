//! Tests of the user page check: `tools/check_pages.py`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Given the repository, when the check runs, then it exits 0 and it counts the pages.
#[test]
fn check_passes_on_the_repository() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("user pages: ok"));
}

/// Given a page without the footer, when the check runs, then it fails and names the page.
#[test]
fn check_fails_on_a_page_without_the_footer() {
    let dir = std::env::temp_dir().join(format!("user_pages_{}", std::process::id()));
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::copy(
        root().join("tools/check_pages.py"),
        dir.join("tools/check_pages.py"),
    )
    .unwrap();
    fs::write(
        dir.join("README.md"),
        "# ricemath-geotech\n\n**Languages:** none\n\n## Release notes\n\nNone.\n",
    )
    .unwrap();
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(err.contains("README.md: missing: justanyone.com"), "{err}");
    fs::remove_dir_all(&dir).ok();
}

/// Given README.md, when it is read, then it has the four parts and no text about the work on the repository.
#[test]
fn readme_has_the_user_parts() {
    let text = fs::read_to_string(root().join("README.md")).unwrap();
    assert!(text.starts_with("# ricemath-geotech\n"));
    for part in [
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Release notes",
    ] {
        assert!(text.contains(part), "missing {part}");
    }
    for bad in ["in development", "PLAN.md", "factory-progress"] {
        assert!(!text.contains(bad), "found {bad}");
    }
}
