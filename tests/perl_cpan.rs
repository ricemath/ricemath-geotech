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
    assert!(workflow.contains("RICEMATH_GEOTECH_LIB"));
    assert!(workflow.contains("make distcheck"));
    assert!(workflow.contains("--offline --locked -j 2"));
    let step = fs::read_to_string(root.join("tools/gate.d/35-perl-cpan.sh"))
        .expect("CPAN archive gate step");
    assert!(step.contains("mktemp -d"));
    assert!(step.contains("make test"));
}
