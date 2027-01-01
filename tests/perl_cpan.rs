//! Repository contract for the CPAN archive; absent from an unpacked Rust crate.
use std::{fs, path::Path};

#[test]
fn cpan_archive_has_metadata_and_an_outside_repository_gate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("perl").is_dir() {
        eprintln!("perl/ is absent from the Rust crate; CPAN contract skipped");
        return;
    }
    for name in ["MANIFEST", "Changes", "LICENSE", "README.md"] {
        assert!(root.join("perl").join(name).is_file(), "missing {name}");
    }
    let workflow = fs::read_to_string(root.join(".github/workflows/cpan.yml"))
        .expect("CPAN workflow in the repository");
    assert!(workflow.contains("environment: cpan"));
    assert!(workflow.contains("needs: test"));
    assert!(workflow.contains("if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/perl-v'))"));
    assert!(workflow.contains("if: steps.metacpan.outputs.exists != 'true'"));
    assert!(workflow.contains("tag version $tag does not match tarball version $archive_version"));
    assert!(workflow.contains("MetaCPAN returned HTTP $status"));
    assert!(workflow.contains("RICEMATH_GEOTECH_LIB"));
    assert!(workflow.contains("make distcheck"));
    assert!(workflow.contains("--offline --locked -j 2"));
    let step = fs::read_to_string(root.join("tools/gate.d/35-perl-cpan.sh"))
        .expect("CPAN archive gate step");
    assert!(step.contains("mktemp -d"));
    assert!(step.contains("make test"));
}

#[test]
fn missing_library_reports_install_packages_and_variable() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("perl").is_dir() {
        eprintln!("perl/ is absent from the Rust crate; loader contract skipped");
        return;
    }
    let mut command = std::process::Command::new("prove");
    // Match the Perl module search path of the gate, which runs Rust tests first.
    if let Some(home) = std::env::var_os("HOME") {
        let mut paths = vec![Path::new(&home).join("perl5/lib/perl5")];
        if let Some(existing) = std::env::var_os("PERL5LIB") {
            paths.extend(std::env::split_paths(&existing));
        }
        command.env(
            "PERL5LIB",
            std::env::join_paths(paths).expect("Perl module search paths can be joined"),
        );
    }
    let output = command
        .args(["-I", "perl/lib", "perl/t/09-loader.t"])
        .current_dir(root)
        .output()
        .expect("Perl loader regression test");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
