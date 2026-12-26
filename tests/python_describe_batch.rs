//! A test of the repository: it runs `python/tests/check_describe_batch.py` against the built C library.

use std::process::Command;

#[test]
fn python_describe_and_batch_calls() {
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
        .args(["-I", "python/tests/check_describe_batch.py", root])
        .current_dir(root)
        .output()
        .expect("python3");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("PYTHON-DESCRIBE-BATCH-OK"),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
