//! Public COBOL call forms for the language-gap completion.

use std::path::Path;

#[test]
fn cobol_gap_forms_are_documented_and_tested() -> Result<(), Box<dyn core::error::Error>> {
    // Given the repository, when the public forms are read, then each completed gap has a tested CALL.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("cobol").is_dir() {
        println!("COBOL folder absent: skip repository documentation check");
        return Ok(());
    }
    let page = std::fs::read_to_string(root.join("cobol/README.md"))?;
    let invalid = std::fs::read_to_string(root.join("cobol/tests/invalid.cob"))?;
    let gaps = std::fs::read_to_string(root.join("tools/language_gaps/cobol.txt"))?;
    for name in [
        "critical_hydraulic_gradient_batch",
        "cyclic_stress_ratio_with",
        "cyclic_stress_ratio_with_u",
        "darcy_velocity_batch",
        "effective_vertical_stress_batch",
        "groundwater_bearing_correction_with",
        "layered_vertical_stress_with",
        "mohr_coulomb_shear_strength_batch",
        "settings_fingerprint",
        "settings_set_fraction",
        "settings_set_named",
        "settings_validate",
        "terzaghi_bearing_capacity_with",
        "unit_weight_buoyant_with",
        "unit_weight_dry_batch",
        "unit_weight_moist_with",
        "unit_weight_saturated_batch",
        "unit_weight_saturated_with",
        "unit_weights_with",
        "void_ratio_from_porosity_batch",
    ] {
        let symbol = if name.ends_with("_u") {
            format!("rm_geotech_cobol_{name}")
        } else {
            format!("rm_geotech_{name}")
        };
        let call = format!("CALL \"{symbol}\" USING");
        assert!(page.contains(&call), "undocumented COBOL call: {name}");
        assert!(invalid.contains(&call), "untested COBOL call: {name}");
        assert!(!gaps.lines().any(|line| line == name), "stale gap: {name}");
    }
    Ok(())
}
