//! A test of the repository: the import of `pyrmathgeotech` does not switch the GIL on or off.
//! It runs `python/tests/check_gil_probe.py`, which runs `python/tests/gil_probe.py` in a new process.

use std::process::Command;

#[test]
fn python_import_keeps_the_gil_state() {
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
        .args(["-I", "python/tests/check_gil_probe.py"])
        .current_dir(root)
        .output()
        .expect("python3");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("GIL-PROBE-OK"),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
