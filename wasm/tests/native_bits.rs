//! The bits of the native calls of the reference rows, for the WebAssembly replay.
//!
//! The test writes `target/wasm-bits/native-bits.tsv` with one line per reference row (`tests/data/*.tsv`)
//! that names a scalar export of this crate with the same number of arguments: the file, the line of the row,
//! the function, the status and the bits of the result as 16 hex digits (`NaN` for any NaN, `-` for an error).
//! `wasm/tests/replay.mjs` reads this file and compares the bits of the WebAssembly calls with no tolerance.
//! The match table below is generated from the `export_scalar!` calls of `capi/src` for the names of the rows.
#![expect(
    clippy::format_push_string,
    clippy::multiple_unsafe_ops_per_block,
    clippy::too_many_lines,
    reason = "The fixed replay format requires formatted text, and its exhaustive export dispatch keeps all ABI cases together."
)]
use core::ptr::null_mut;
use ricemath_geotech_wasm::*;

/// The native call of the scalar export `name` with the arguments `a` and the output `out`.
/// `None` when no scalar export has this name and this number of arguments.
fn call(name: &str, a: &[f64], out: *mut f64) -> Option<i32> {
    // SAFETY: `out` points to a live `f64` of the caller, and the null detail pointer is allowed by every export.
    unsafe {
        Some(match (name, a) {
            ("void_ratio_from_porosity", [a0]) => {
                rm_geotech_void_ratio_from_porosity(*a0, out, null_mut())
            }
            ("porosity_from_void_ratio", [a0]) => {
                rm_geotech_porosity_from_void_ratio(*a0, out, null_mut())
            }
            ("void_ratio_from_volumes", [a0, a1]) => {
                rm_geotech_void_ratio_from_volumes(*a0, *a1, out, null_mut())
            }
            ("porosity_from_volumes", [a0, a1]) => {
                rm_geotech_porosity_from_volumes(*a0, *a1, out, null_mut())
            }
            ("degree_of_saturation", [a0, a1]) => {
                rm_geotech_degree_of_saturation(*a0, *a1, out, null_mut())
            }
            ("water_content", [a0, a1]) => rm_geotech_water_content(*a0, *a1, out, null_mut()),
            ("saturation_from_water_content", [a0, a1, a2]) => {
                rm_geotech_saturation_from_water_content(*a0, *a1, *a2, out, null_mut())
            }
            ("unit_weight_dry", [a0, a1]) => rm_geotech_unit_weight_dry(*a0, *a1, out, null_mut()),
            ("unit_weight_moist", [a0, a1, a2]) => {
                rm_geotech_unit_weight_moist(*a0, *a1, *a2, out, null_mut())
            }
            ("unit_weight_saturated", [a0, a1]) => {
                rm_geotech_unit_weight_saturated(*a0, *a1, out, null_mut())
            }
            ("unit_weight_buoyant", [a0, a1]) => {
                rm_geotech_unit_weight_buoyant(*a0, *a1, out, null_mut())
            }
            ("relative_density_value", [a0, a1, a2]) => {
                rm_geotech_relative_density_value(*a0, *a1, *a2, out, null_mut())
            }
            ("effective_vertical_stress", [a0, a1]) => {
                rm_geotech_effective_vertical_stress(*a0, *a1, out, null_mut())
            }
            ("darcy_velocity", [a0, a1]) => rm_geotech_darcy_velocity(*a0, *a1, out, null_mut()),
            ("darcy_flow", [a0, a1, a2]) => rm_geotech_darcy_flow(*a0, *a1, *a2, out, null_mut()),
            ("seepage_velocity", [a0, a1, a2]) => {
                rm_geotech_seepage_velocity(*a0, *a1, *a2, out, null_mut())
            }
            ("critical_hydraulic_gradient", [a0, a1]) => {
                rm_geotech_critical_hydraulic_gradient(*a0, *a1, out, null_mut())
            }
            ("exit_gradient_safety", [a0, a1]) => {
                rm_geotech_exit_gradient_safety(*a0, *a1, out, null_mut())
            }
            ("mohr_coulomb_shear_strength", [a0, a1, a2]) => {
                rm_geotech_mohr_coulomb_shear_strength(*a0, *a1, *a2, out, null_mut())
            }
            ("mohr_coulomb_safety", [a0, a1, a2, a3]) => {
                rm_geotech_mohr_coulomb_safety(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("rankine_ka", [a0, a1]) => rm_geotech_rankine_ka(*a0, *a1, out, null_mut()),
            ("rankine_kp", [a0, a1]) => rm_geotech_rankine_kp(*a0, *a1, out, null_mut()),
            ("rankine_tension_crack_depth", [a0, a1, a2]) => {
                rm_geotech_rankine_tension_crack_depth(*a0, *a1, *a2, out, null_mut())
            }
            ("coulomb_ka", [a0, a1, a2, a3]) => {
                rm_geotech_coulomb_ka(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("coulomb_kp", [a0, a1, a2, a3]) => {
                rm_geotech_coulomb_kp(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("at_rest_coefficient", [a0, a1]) => {
                rm_geotech_at_rest_coefficient(*a0, *a1, out, null_mut())
            }
            ("mononobe_okabe_ka", [a0, a1, a2, a3, a4, a5]) => {
                rm_geotech_mononobe_okabe_ka(*a0, *a1, *a2, *a3, *a4, *a5, out, null_mut())
            }
            ("mononobe_okabe_kp", [a0, a1, a2, a3, a4, a5]) => {
                rm_geotech_mononobe_okabe_kp(*a0, *a1, *a2, *a3, *a4, *a5, out, null_mut())
            }
            ("mononobe_okabe_force", [a0, a1, a2, a3, a4, a5, a6, a7]) => {
                rm_geotech_mononobe_okabe_force(
                    *a0,
                    *a1,
                    *a2,
                    *a3,
                    *a4,
                    *a5,
                    *a6,
                    *a7,
                    out,
                    null_mut(),
                )
            }
            ("overturning_safety_factor", [a0, a1]) => {
                rm_geotech_overturning_safety_factor(*a0, *a1, out, null_mut())
            }
            ("sliding_safety_factor", [a0, a1, a2, a3, a4, a5]) => {
                rm_geotech_sliding_safety_factor(*a0, *a1, *a2, *a3, *a4, *a5, out, null_mut())
            }
            ("eccentricity", [a0, a1, a2, a3]) => {
                rm_geotech_eccentricity(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("base_pressure_max", [a0, a1, a2]) => {
                rm_geotech_base_pressure_max(*a0, *a1, *a2, out, null_mut())
            }
            ("base_pressure_min", [a0, a1, a2]) => {
                rm_geotech_base_pressure_min(*a0, *a1, *a2, out, null_mut())
            }
            ("gross_factor_of_safety", [a0, a1]) => {
                rm_geotech_gross_factor_of_safety(*a0, *a1, out, null_mut())
            }
            ("net_factor_of_safety", [a0, a1, a2]) => {
                rm_geotech_net_factor_of_safety(*a0, *a1, *a2, out, null_mut())
            }
            ("point_load_stress", [a0, a1, a2]) => {
                rm_geotech_point_load_stress(*a0, *a1, *a2, out, null_mut())
            }
            ("line_load_stress", [a0, a1, a2]) => {
                rm_geotech_line_load_stress(*a0, *a1, *a2, out, null_mut())
            }
            ("strip_load_stress", [a0, a1, a2, a3]) => {
                rm_geotech_strip_load_stress(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("circular_load_stress", [a0, a1, a2]) => {
                rm_geotech_circular_load_stress(*a0, *a1, *a2, out, null_mut())
            }
            ("circular_load_stress_at", [a0, a1, a2, a3]) => {
                rm_geotech_circular_load_stress_at(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("rectangular_corner_stress", [a0, a1, a2, a3]) => {
                rm_geotech_rectangular_corner_stress(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("rectangular_load_stress", [a0, a1, a2, a3, a4, a5]) => {
                rm_geotech_rectangular_load_stress(*a0, *a1, *a2, *a3, *a4, *a5, out, null_mut())
            }
            ("primary_consolidation_settlement", [a0, a1, a2, a3, a4, a5, a6]) => {
                rm_geotech_primary_consolidation_settlement(
                    *a0,
                    *a1,
                    *a2,
                    *a3,
                    *a4,
                    *a5,
                    *a6,
                    out,
                    null_mut(),
                )
            }
            ("consolidation_time_factor", [a0, a1, a2]) => {
                rm_geotech_consolidation_time_factor(*a0, *a1, *a2, out, null_mut())
            }
            ("degree_of_consolidation", [a0]) => {
                rm_geotech_degree_of_consolidation(*a0, out, null_mut())
            }
            ("time_factor_from_degree", [a0]) => {
                rm_geotech_time_factor_from_degree(*a0, out, null_mut())
            }
            ("degree_of_consolidation_at_depth", [a0, a1]) => {
                rm_geotech_degree_of_consolidation_at_depth(*a0, *a1, out, null_mut())
            }
            ("degree_of_consolidation_hand", [a0]) => {
                rm_geotech_degree_of_consolidation_hand(*a0, out, null_mut())
            }
            ("immediate_elastic_settlement", [a0, a1, a2, a3, a4]) => {
                rm_geotech_immediate_elastic_settlement(*a0, *a1, *a2, *a3, *a4, out, null_mut())
            }
            ("corner_influence_factor", [a0]) => {
                rm_geotech_corner_influence_factor(*a0, out, null_mut())
            }
            ("secondary_compression_settlement", [a0, a1, a2, a3, a4]) => {
                rm_geotech_secondary_compression_settlement(
                    *a0,
                    *a1,
                    *a2,
                    *a3,
                    *a4,
                    out,
                    null_mut(),
                )
            }
            ("infinite_slope_safety", [a0, a1, a2, a3, a4]) => {
                rm_geotech_infinite_slope_safety(*a0, *a1, *a2, *a3, *a4, out, null_mut())
            }
            ("infinite_slope_safety_water", [a0, a1, a2, a3, a4, a5, a6, a7]) => {
                rm_geotech_infinite_slope_safety_water(
                    *a0,
                    *a1,
                    *a2,
                    *a3,
                    *a4,
                    *a5,
                    *a6,
                    *a7,
                    out,
                    null_mut(),
                )
            }
            ("pile_alpha_side", [a0, a1, a2, a3]) => {
                rm_geotech_pile_alpha_side(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("pile_beta", [a0, a1]) => rm_geotech_pile_beta(*a0, *a1, out, null_mut()),
            ("pile_beta_side", [a0, a1, a2, a3]) => {
                rm_geotech_pile_beta_side(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("pile_tip", [a0, a1, a2, a3, a4]) => {
                rm_geotech_pile_tip(*a0, *a1, *a2, *a3, *a4, out, null_mut())
            }
            ("pile_allowable_load", [a0, a1]) => {
                rm_geotech_pile_allowable_load(*a0, *a1, out, null_mut())
            }
            ("pile_alpha_transition", [a0, a1, a2, a3]) => {
                rm_geotech_pile_alpha_transition(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("pile_block_capacity", [a0, a1, a2, a3, a4]) => {
                rm_geotech_pile_block_capacity(*a0, *a1, *a2, *a3, *a4, out, null_mut())
            }
            ("pile_group_capacity", [a0, a1, a2, a3]) => {
                rm_geotech_pile_group_capacity(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("cyclic_stress_ratio", [a0, a1, a2, a3]) => {
                rm_geotech_cyclic_stress_ratio(*a0, *a1, *a2, *a3, out, null_mut())
            }
            ("magnitude_scaling_factor", [a0, a1]) => {
                rm_geotech_magnitude_scaling_factor(*a0, *a1, out, null_mut())
            }
            ("liquefaction_safety", [a0, a1, a2]) => {
                rm_geotech_liquefaction_safety(*a0, *a1, *a2, out, null_mut())
            }
            _ => return None,
        })
    }
}

#[test]
fn native_bits_of_the_reference_rows() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let dir = root.join("tests").join("data");
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
        .expect("tests/data")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "tsv"))
        .collect();
    files.sort();
    let mut text = String::from("file\trow\tfunction\tstatus\tbits\n");
    let mut rows = 0_usize;
    for path in files {
        let file = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        let body = std::fs::read_to_string(&path).expect("read");
        for (i, line) in body.lines().enumerate() {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 3 || f[0] == "name" {
                continue;
            }
            let args: Vec<f64> = f[1]
                .split(';')
                .map(|s| s.parse::<f64>().expect("argument"))
                .collect();
            let mut out = f64::NAN;
            let Some(status) = call(f[0], &args, &raw mut out) else {
                continue;
            };
            let bits = if status != RM_GEOTECH_OK {
                "-".to_string()
            } else if out.is_nan() {
                "NaN".to_string()
            } else {
                format!("{:016x}", out.to_bits())
            };
            text.push_str(&format!("{file}\t{}\t{}\t{status}\t{bits}\n", i + 1, f[0]));
            rows += 1;
        }
    }
    assert!(rows >= 50, "only {rows} native rows");
    let out_dir = root.join("target").join("wasm-bits");
    std::fs::create_dir_all(&out_dir).expect("target/wasm-bits");
    std::fs::write(out_dir.join("native-bits.tsv"), text).expect("write");
}
