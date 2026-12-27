//! A test of the repository: `release-ci.yml` calls `platform-tests.yml`, and each of its three jobs
//! (native, Alpine, emulated) tests the unpacked crate package, not the repository folder.
#![cfg(test)]
#![expect(
    clippy::expect_used,
    reason = "a missing file is a failed test, with its message"
)]

use std::fs;

fn read(name: &str) -> String {
    let path = format!("{}/../.github/workflows/{name}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {path}"))
}

/// The text of one job: from its line to the next job line.
fn job(text: &str, name: &str) -> String {
    let start = text.find(&format!("\n  {name}:\n")).expect("job exists");
    let rest = &text[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .find(|(i, _)| {
            let tail = &rest[i + 3..];
            !tail.starts_with(' ')
                && !tail.starts_with('#')
                && tail.contains(":\n")
                && tail.find(":\n") < tail.find('\n').map(|n| n + 1)
        })
        .map_or(rest.len(), |(i, _)| i);
    rest[..end.max(name.len())].to_string()
}

#[test]
fn release_ci_calls_the_platform_tests() {
    assert!(read("release-ci.yml").contains("uses: ./.github/workflows/platform-tests.yml"));
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = read("platform-tests.yml");
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no package step"
        );
        assert!(
            body.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(
            body.contains("package-test"),
            "{name}: no separate target folder"
        );
    }
    assert!(job(&text, "emulated").contains("cross test --release"));
    assert!(job(&text, "emulated").contains("CROSS_CONFIG"));
}

#[test]
fn native_and_alpine_check_for_one_crate_file() {
    let text = read("platform-tests.yml");
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}: no check of the .crate count"
        );
    }
}

#[test]
fn the_windows_path_goes_through_cygpath() {
    let body = job(&read("platform-tests.yml"), "native");
    assert!(body.contains("RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\""));
}

#[test]
fn the_cross_config_has_each_target_of_the_job() {
    let cross = fs::read_to_string(format!(
        "{}/../.github/cross.toml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("cross.toml");
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(
            cross.contains(&format!("[target.{target}]")),
            "{target} missing"
        );
    }
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = cross.find(&format!("[target.{target}]")).expect("table");
        assert!(
            cross[at..]
                .lines()
                .nth(1)
                .is_some_and(|l| l.trim() == "runner = \"native\"")
        );
    }
}
