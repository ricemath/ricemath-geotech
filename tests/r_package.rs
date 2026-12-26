//! A test of the repository: the R package `ricemathgeotech` (r/) installs and passes its testthat tests.
//! It builds the C library and runs `tools/r_gate.sh`.

use std::process::Command;

#[test]
fn r_package_installs_and_passes_testthat() {
    let root = env!("CARGO_MANIFEST_DIR");
    let built = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "-p",
            "ricemath-geotech-capi",
        ])
        .current_dir(root)
        .status()
        .expect("cargo build");
    assert!(built.success(), "build of the C library");
    let out = Command::new("sh")
        .args(["tools/r_gate.sh"])
        .current_dir(root)
        .output()
        .expect("sh");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("R-TESTS-OK"),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
