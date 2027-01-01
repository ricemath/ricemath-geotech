//! Repository coverage regression for the Office.js settings and formula forms.
use std::process::Command;

#[test]
fn excel_task_functions_have_no_language_gaps() -> Result<(), Box<dyn core::error::Error>> {
    // Given the Excel bindings, when coverage is checked, then all task functions have a binding or alias.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("excel").is_dir() || !root.join("tools/check_language_functions.py").is_file() {
        println!("Office.js coverage skipped: repository language tooling is absent");
        return Ok(());
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import importlib.util
spec = importlib.util.spec_from_file_location('coverage', 'tools/check_language_functions.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
lost = module.absent(module.functions(module.ROOT), {'excel': module.names(module.ROOT, 'excel')})
rows = [row for row in module.exceptions(module.ROOT) if row[0] == 'excel']
assert not module.check(lost, rows, set()), module.check(lost, rows, set())
",
        ])
        .current_dir(root)
        .output()?;
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
