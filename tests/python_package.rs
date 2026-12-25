//! A test of the repository: the Python package `pyrmathgeotech` (python/) reads the settings.
//! It runs `python/tests/check_package.py`, which covers each case of `spec/config_cases.tsv`, the
//! order of the sources, a wrong key, `RICEMATH_CONFIG` in a new process and 4 threads.

use std::process::Command;

#[test]
fn python_package_reads_settings() {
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
    let out = Command::new("python3")
        .args(["-I", "python/tests/check_package.py", root])
        .current_dir(root)
        .output()
        .expect("python3");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("PYTHON-PACKAGE-OK"),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
