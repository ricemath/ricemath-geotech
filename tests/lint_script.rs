//! The behaviour of `tools/lint.sh` in a temporary git repository with a fake linter PATH.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(dir: &Path, program: &str, args: &[&str], path: &str) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .expect("run")
}

fn setup(root: &Path) -> Option<(PathBuf, String)> {
    let script = fs::read_to_string(root.join("tools/lint.sh")).ok()?;
    let base = std::env::temp_dir().join(format!("lint-script-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let work = base.join("work");
    let bin = base.join("bin");
    fs::create_dir_all(work.join("tools")).ok()?;
    fs::create_dir_all(work.join("go")).ok()?;
    fs::create_dir_all(work.join("perl/lib")).ok()?;
    fs::create_dir_all(&bin).ok()?;
    fs::write(work.join("tools/lint.sh"), script).ok()?;
    fs::write(work.join("go/a.go"), "x\n").ok()?;
    fs::write(work.join("perl/lib/A.pm"), "x\n").ok()?;
    // A fake linter fails when the file `fail-<name>` exists in the repository root.
    for tool in ["gofmt", "go", "golangci-lint", "perlcritic", "podchecker"] {
        let file = bin.join(tool);
        fs::write(
            &file,
            format!(
                "#!/bin/sh\n[ ! -e {}/fail-{tool} ] || exit 1\nexit 0\n",
                work.display()
            ),
        )
        .ok()?;
        let mode = Command::new("chmod").arg("+x").arg(&file).status().ok()?;
        mode.success().then_some(())?;
    }
    let path = format!("{}:/usr/bin:/bin", bin.display());
    for args in [
        vec!["init", "-q"],
        vec!["add", "-A"],
        vec!["commit", "-q", "-m", "base"],
        vec!["update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        if !run(&work, "git", &args, &path).status.success() {
            return None;
        }
    }
    Some((work, path))
}

#[test]
fn lint_script_selects_and_reports_languages() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("tools/ is not here (crate package): test passes");
        return;
    }
    assert!(
        root.join("tools/lint.sh").is_file(),
        "tools/lint.sh is missing"
    );
    let Some((work, path)) = setup(root) else {
        eprintln!("git or sh is not usable here: test passes");
        return;
    };
    let text = |o: &Output| {
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    };

    // A clean branch: no language.
    let out = run(&work, "sh", &["tools/lint.sh"], &path);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("is done"), "{}", text(&out));

    // A new file that is not in git: only this language.
    fs::write(work.join("go/b.go"), "y\n").unwrap();
    let out = run(&work, "sh", &["tools/lint.sh"], &path);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("lint: go is done"), "{}", text(&out));
    assert!(!text(&out).contains("perl"), "{}", text(&out));

    // A finding: exit 1 and the language is named.
    fs::write(work.join("fail-golangci-lint"), "").unwrap();
    let out = run(&work, "sh", &["tools/lint.sh"], &path);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: go has findings"),
        "{}",
        text(&out)
    );

    // A tool that is missing is an error, never a skip.
    fs::remove_file(work.join("fail-golangci-lint")).unwrap();
    fs::remove_file(work.join("../bin/golangci-lint")).unwrap();
    let out = run(&work, "sh", &["tools/lint.sh"], &path);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let _ = fs::remove_dir_all(work.parent().unwrap());
}
