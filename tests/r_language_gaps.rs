//! Repository-only coverage regression for the R language task.
use std::process::Command;

#[test]
fn r_requested_exports_have_bindings_or_documented_vector_names()
-> Result<(), Box<dyn core::error::Error>> {
    // Given the ten requested exports, when coverage is checked, then none is an R gap.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() || !root.join("r").is_dir() {
        println!("R repository tooling absent: skip coverage regression");
        return Ok(());
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import importlib.util
spec = importlib.util.spec_from_file_location('coverage', 'tools/check_language_functions.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
requested = {
    'critical_hydraulic_gradient_batch', 'darcy_velocity_batch',
    'effective_vertical_stress_batch', 'mohr_coulomb_shear_strength_batch',
    'settings_fingerprint', 'settings_set_fraction', 'settings_validate',
    'unit_weight_dry_batch', 'unit_weight_saturated_batch', 'void_ratio_from_porosity_batch',
}
lost = m.absent(sorted(requested), {'r': m.names(m.ROOT, 'r')})
assert not m.check(lost, [r for r in m.exceptions(m.ROOT) if r[0] == 'r'], set())
gaps = {n for lang, n in m.read_gaps(m.ROOT / m.GAPS) if lang == 'r'}
assert not requested & gaps, sorted(requested & gaps)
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
