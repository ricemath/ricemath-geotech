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
    fs::copy(root().join("tools/parts.py"), dir.join("tools/parts.py")).unwrap();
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

/// Given baseline parts, overrides and removals apply and an incorrect count still fails.
#[test]
fn baseline_parts_override_and_remove_counts() -> Result<(), Box<dyn core::error::Error>> {
    let dir = std::env::temp_dir().join(format!("lint_parts_{}", std::process::id()));
    fs::create_dir_all(dir.join("tools/lint/baseline.d"))?;
    fs::create_dir_all(dir.join("src"))?;
    for name in ["tools/lint/check_lints.py", "tools/parts.py", "Cargo.toml"] {
        fs::copy(root().join(name), dir.join(name))?;
    }
    fs::write(
        dir.join("src/lib.rs"),
        format!(
            "#![forbid(unsafe_code)]\n#[{}(dead_code, reason = \"test attribute\")]\nfn f() {{}}\n",
            "ex".to_owned() + "pect"
        ),
    )?;
    fs::write(
        dir.join("tools/lint/baseline.d/_frame.txt"),
        "src/lib.rs 2\nsrc/removed.rs 1\n",
    )?;
    let part = dir.join("tools/lint/baseline.d/lint-test.txt");
    fs::write(&part, "src/lib.rs 1\n-src/removed.rs\n")?;
    let check = || {
        Command::new("python3")
            .args(["-I", "tools/lint/check_lints.py"])
            .current_dir(&dir)
            .output()
    };
    let out = check()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    fs::write(&part, "src/lib.rs 2\n-src/removed.rs\n")?;
    let out = check()?;
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("does not agree"));
    fs::remove_dir_all(dir)?;
    Ok(())
}

/// Given the bearing implementation, when its exceptions are read, then only the fixed public argument lists remain.
#[test]
fn bearing_exceptions_only_preserve_public_signatures() -> Result<(), Box<dyn core::error::Error>> {
    let source = fs::read_to_string(root().join("src/bearing.rs"))?;
    assert_eq!(source.matches(&["#", "[", "expect("].concat()).count(), 5);
    assert_eq!(source.matches("clippy::too_many_arguments,").count(), 5);
    assert!(!source.contains(&["#", "![", "expect("].concat()));
    assert!(!source.contains("kept from the earlier code"));
    Ok(())
}

/// Given the completed core modules, when their lint reasons are read, then each retained reason states a specific constraint.
#[test]
fn completed_core_exceptions_have_specific_reasons() -> Result<(), Box<dyn core::error::Error>> {
    for name in [
        "bearing",
        "config",
        "exact",
        "settings",
        "settlement",
        "slope",
        "soil",
        "uncertain",
        "wall",
    ] {
        let source = fs::read_to_string(root().join(format!("src/{name}.rs")))?;
        assert!(!source.contains("clippy::indexing_slicing"), "{name}");
        assert!(!source.contains("kept from the earlier code"), "{name}");
        assert!(!source.contains("kept to keep the result bits"), "{name}");
        for line in source.lines().filter(|line| line.contains("reason =")) {
            let reason = line.split('"').nth(1).ok_or("missing quoted reason")?;
            assert!(reason.ends_with('.'), "{name}: {reason}");
        }
    }
    Ok(())
}

/// Given the C regression tests, when their source is checked, then no lint suppression remains.
#[test]
fn c_regression_tests_have_no_lint_exceptions() -> Result<(), Box<dyn core::error::Error>> {
    for name in ["calls", "calls_more", "uncertain", "config_cases", "batch"] {
        let source = fs::read_to_string(root().join(format!("capi/tests/{name}.rs")))?;
        assert!(!source.contains(&["#", "![", "expect("].concat()), "{name}");
    }
    Ok(())
}

#[path = "support/lint_integers.rs"]
mod lint_integers;

/// Given generated integer boundaries through 2^53, conversion preserves the correctly rounded bits.
#[test]
fn fixed_seed_integer_conversion_preserves_bits() -> Result<(), Box<dyn core::error::Error>> {
    for exponent in 0..=53 {
        let power = 1_u64 << exponent;
        for value in [power.saturating_sub(1), power, (power + 1).min(1_u64 << 53)] {
            let reference = value.to_string().parse::<f64>()?;
            assert_eq!(
                lint_integers::exact_u53(value).to_bits(),
                reference.to_bits()
            );
        }
    }
    Ok(())
}

/// Given Rust pointer contracts, the generated C header retains its established descriptions.
#[test]
fn c_header_keeps_its_established_descriptions() -> Result<(), Box<dyn core::error::Error>> {
    let header = fs::read_to_string(root().join("capi/include/ricemath_geotech.h"))?;
    assert!(!header.contains("# Safety"));
    Ok(())
}
