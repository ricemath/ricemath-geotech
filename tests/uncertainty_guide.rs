//! The uncertainty guide remains usable and its displayed examples are executable.
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn first_sections_explain_std_dev_and_preserve_the_plain_call() {
    let folder = root().join("docs/guide");
    if !folder.is_dir() {
        eprintln!("uncertainty guide: docs/guide is absent from the packaged crate; skipped");
        return;
    }
    let text = std::fs::read_to_string(folder.join("numbers-with-an-uncertainty.md"))
        .expect("the checkout must contain the uncertainty guide");
    let sections: Vec<_> = text.split("\n## ").collect();
    assert!(
        sections
            .get(1)
            .expect("second section exists")
            .starts_with("Without uncertainty nothing changes\n")
    );
    let opening = sections
        .iter()
        .take(2)
        .copied()
        .collect::<Vec<_>>()
        .join("\n## ");
    for phrase in [
        "effective_vertical_stress(",
        "std_dev",
        "standard deviation",
        "exact",
        "unchanged",
    ] {
        assert!(opening.contains(phrase), "opening must explain {phrase}");
    }
    for (file, link) in [
        ("README.md", "docs/guide/numbers-with-an-uncertainty.md"),
        (
            "docs/pages/functions.md",
            "../guide/numbers-with-an-uncertainty.md",
        ),
        ("docs/guide/index.md", "numbers-with-an-uncertainty.md"),
    ] {
        assert!(
            std::fs::read_to_string(root().join(file))
                .expect("guide navigation exists")
                .contains(link)
        );
    }
}

#[test]
fn guide_examples_match_displayed_outputs() {
    if !root().join("tools").is_dir() {
        eprintln!("uncertainty guide: tools is absent from the packaged crate; skipped");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/uncertainty_examples.py", "--rust-only"])
        .current_dir(root())
        .output()
        .expect("run the repository example checker");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Given a core without std, when the guide runs, then its displayed output matches.
#[test]
fn guide_example_matches_without_default_features() {
    if !root().join("tools").is_dir() {
        eprintln!("uncertainty guide: tools is absent from the packaged crate; skipped");
        return;
    }
    let target = std::env::temp_dir().join(format!("geotech-guide-no-std-{}", std::process::id()));
    let build = Command::new("nice")
        .args([
            "-n",
            "10",
            "cargo",
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--lib",
            "--no-default-features",
            "--target-dir",
        ])
        .arg(&target)
        .current_dir(root())
        .output()
        .expect("build the core without default features");
    assert!(
        build.status.success(),
        "{}{}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    let output = Command::new("python3")
        .args(["-I", "tools/uncertainty_examples.py", "--rust-only"])
        .env("CARGO_TARGET_DIR", &target)
        .current_dir(root())
        .output()
        .expect("run the guide against the core without std");
    std::fs::remove_dir_all(target).expect("remove the isolated test build");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Given an incorrect displayed output, when the checker runs, then it rejects it.
#[test]
fn wrong_uncertainty_output_is_rejected() {
    if !root().join("tools").is_dir() {
        eprintln!("uncertainty guide: tools is absent from the packaged crate; skipped");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/uncertainty_examples.py", "--self-test"])
        .current_dir(root())
        .output()
        .expect("run the repository checker self-test");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("wrong displayed output rejected"));
}

/// Given Swift's many generated calls, when the guide builds, then one frontend compiles them.
#[test]
fn swift_guide_compiles_in_one_frontend() {
    if !root().join("tools").is_dir() {
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import runpy
from pathlib import Path

checker = runpy.run_path('tools/uncertainty_examples.py')
check = checker['check']
globals_ = check.__globals__
globals_['examples'] = lambda text: [('swift', 'import RiceMathGeotech\n', 'matched')]
globals_['HELPERS']['rust_library'] = lambda: Path('unused.rlib')
commands = []
def execute(command, env, cwd):
    commands.append(command)
    return '' if command[0] == 'swiftc' else 'matched'
globals_['execute'] = execute
check(rust_only=False, language='swift')
assert '-whole-module-optimization' in commands[0], commands[0]
assert '-num-threads' in commands[0], commands[0]
threads = commands[0].index('-num-threads')
assert commands[0][threads + 1] == '2', commands[0]
"#,
        ])
        .current_dir(root())
        .output()
        .expect("inspect the Swift compiler invocation without compiling generated wrappers");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
