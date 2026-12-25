//! A test of the repository: the wrappers of the Python package `pyrmathgeotech` (python/) replay the reference
//! files with the bits of the C call, give the plain value for an exact input and refuse an invalid input.

use std::process::Command;

#[test]
fn python_functions_replay_reference_files() {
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
        .args(["-I", "python/tests/check_functions.py", root])
        .current_dir(root)
        .output()
        .expect("python3");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("PYTHON-FUNCTIONS-OK"),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
