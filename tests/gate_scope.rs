//! The self-test of tools/gate_scope.py (the shorter gate of a review).

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("tools/gate_scope.py is not here (crate package): test passes");
        return;
    }
    let run = match Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .output()
    {
        Ok(run) => run,
        Err(_) => {
            eprintln!("python3 is not here: test passes");
            return;
        }
    };
    assert!(
        run.status.success(),
        "self-test failed: {}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}
