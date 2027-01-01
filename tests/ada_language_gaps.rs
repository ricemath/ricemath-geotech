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
    let code = r"
import importlib.util
spec = importlib.util.spec_from_file_location('coverage', 'tools/check_language_functions.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
names = set('critical_hydraulic_gradient_batch darcy_velocity_batch effective_vertical_stress_batch mohr_coulomb_shear_strength_batch settings_apply_yaml settings_default settings_fingerprint settings_get settings_info settings_info_count settings_set settings_set_fraction settings_set_named settings_validate settings_yaml unit_weight_dry_batch unit_weight_saturated_batch void_ratio_from_porosity_batch'.split())
lost = m.absent(sorted(names), {'ada': m.names(m.ROOT, 'ada')})
assert not m.check(lost, [r for r in m.exceptions(m.ROOT) if r[0] == 'ada' and r[1] in names], set())
assert not names & {n for lang, n in m.read_gaps(m.ROOT / m.GAPS) if lang == 'ada'}
";
    let output = Command::new("python3")
        .args(["-I", "-c", code])
        .current_dir(root)
        .output()
        .expect("run Ada coverage check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn ada_replay_and_canonical_settings_match_rust() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("ada").is_dir() {
        println!("Ada repository tests absent: skip native replay");
        return;
    }
    // Given native Ada, when its replay suite runs, then oracle and error cases pass.
    build_ada_tests(root);
    let replay = Command::new("./tests/bin/tests")
        .current_dir(root.join("ada"))
        .output()
        .expect("run native Ada replay");
    println!("{}", String::from_utf8_lossy(&replay.stdout));
    assert!(
        replay.status.success(),
        "{}",
        String::from_utf8_lossy(&replay.stderr)
    );
    // Given canonical Rust YAML, when Ada reads it, then text and fingerprint match exactly.
    let defaults = ricemath_geotech::settings::Settings::DEFAULT;
    let mut changed = defaults;
    changed
        .set_fraction("constants.speed_of_light", 1, 3)
        .expect("valid fraction");
    changed
        .set_fraction("unit_weight_water", 4, 3)
        .expect("valid water weight");
    changed
        .set_fraction("constants.planck_constant", 743, 336)
        .expect("valid fraction");
    let mut cases = vec![defaults, changed];
    for offset in 1..=12 {
        let mut nearby = defaults;
        let value =
            f64::from_bits(defaults.constants.gravitational_constant.value().to_bits() + offset);
        nearby
            .set(
                "constants.gravitational_constant",
                ricemath_geotech::uncertain::Measured::exact(value),
            )
            .expect("positive finite neighbor");
        cases.push(nearby);
    }
    let native_default = Command::new("./tests/bin/settings_probe")
        .current_dir(root.join("ada"))
        .output()
        .expect("native default settings");
    assert!(native_default.status.success());
    let default_text = String::from_utf8(native_default.stdout).expect("UTF-8 settings");
    assert_eq!(
        default_text
            .split_once('\n')
            .expect("native default YAML")
            .1,
        defaults.yaml().to_string()
    );
    for settings in cases {
        let yaml = settings.yaml().to_string();
        let result = Command::new("./tests/bin/settings_probe")
            .arg(&yaml)
            .current_dir(root.join("ada"))
            .output()
            .expect("read and write canonical settings");
        assert!(result.status.success(), "Ada parser rejected Rust YAML");
        let text = String::from_utf8(result.stdout).expect("Ada output is UTF-8");
        let (fingerprint, actual_yaml) = text.split_once('\n').expect("fingerprint and YAML");
        assert_eq!(actual_yaml, yaml);
        assert_eq!(fingerprint.trim(), settings.fingerprint().to_string());
    }
}

fn build_ada_tests(root: &std::path::Path) {
    let build = Command::new("nice")
        .args([
            "-n",
            "10",
            "gprbuild",
            "-q",
            "-j2",
            "-P",
            "tests/ricemath_geotech_tests.gpr",
            "tests.adb",
            "settings_probe.adb",
        ])
        .current_dir(root.join("ada"))
        .env("GPR_PROJECT_PATH", "/usr/share/gpr")
        .output()
        .expect("build native Ada tests");
    assert!(
        build.status.success(),
        "{}{}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
}
