//! Assigned Ada language coverage, also safe in an unpacked crate.
use std::process::Command;

#[test]
fn assigned_ada_functions_have_no_gap() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("ada").is_dir() || !root.join("tools/check_language_functions.py").is_file() {
        println!("Ada repository checks absent: skip language coverage");
        return;
    }
    // Given the Ada package, when coverage is checked, then all assigned C functions are covered.
    let code = r#"
import importlib.util
spec = importlib.util.spec_from_file_location('coverage', 'tools/check_language_functions.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
names = set('critical_hydraulic_gradient_batch darcy_velocity_batch effective_vertical_stress_batch mohr_coulomb_shear_strength_batch settings_apply_yaml settings_default settings_fingerprint settings_get settings_info settings_info_count settings_set settings_set_fraction settings_set_named settings_validate settings_yaml unit_weight_dry_batch unit_weight_saturated_batch void_ratio_from_porosity_batch'.split())
lost = m.absent(sorted(names), {'ada': m.names(m.ROOT, 'ada')})
assert not m.check(lost, m.exceptions(m.ROOT), set())
assert not names & {n for lang, n in m.read_gaps(m.ROOT / m.GAPS) if lang == 'ada'}
"#;
    let output = Command::new("python3").args(["-I", "-c", code]).current_dir(root).output().expect("run Ada coverage check");
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}
