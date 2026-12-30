//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//!
//! The functions of the C boundary `settings_align`, `settings_size`, `settings_default`, `settings_get`,
//! `settings_set`, `settings_set_fraction`, `settings_set_named`, `settings_validate`, `settings_yaml`,
//! `settings_fingerprint`, `settings_apply_yaml`, `settings_apply_env_text`, `settings_apply_env_var`,
//! `settings_info` and `settings_info_count` are the methods of `Settings` below.

use core::fmt::Debug;
use ricemath_geotech::bearing::*;
use ricemath_geotech::exact::fraction;
use ricemath_geotech::liquefaction::*;
use ricemath_geotech::pile::*;
use ricemath_geotech::settings::*;
use ricemath_geotech::settlement::*;
use ricemath_geotech::slope::*;
use ricemath_geotech::soil::*;
use ricemath_geotech::uncertain::*;
use ricemath_geotech::wall::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn soil_calls() -> Vec<(&'static str, String)> {
    pins! {
        void_ratio_from_porosity(0.4137);
        porosity_from_void_ratio(0.7053);
        void_ratio_from_volumes(0.0371, 0.0629);
        porosity_from_volumes(0.0371, 0.1013);
        degree_of_saturation(0.0213, 0.0371);
        water_content(0.0317, 0.1273);
        saturation_from_water_content(0.2317, 2.683, 0.7391);
        unit_weight_dry(2.683, 0.7391);
        unit_weight_moist(2.683, 0.7391, 0.6173);
        unit_weight_saturated(2.683, 0.7391);
        unit_weight_buoyant(2.683, 0.7391);
        unit_weights(2.683, 0.7391, 0.6173);
        unit_weights_with(&Settings::DEFAULT, 2.683, 0.7391, 0.6173);
        unit_weight_dry_with(&Settings::DEFAULT, 2.683, 0.7391);
        unit_weight_moist_with(&Settings::DEFAULT, 2.683, 0.7391, 0.6173);
        unit_weight_saturated_with(&Settings::DEFAULT, 2.683, 0.7391);
        unit_weight_buoyant_with(&Settings::DEFAULT, 2.683, 0.7391);
        relative_density_value(0.7391, 0.9137, 0.4713);
        relative_density(0.7391, 0.9137, 0.4713);
        effective_vertical_stress(183_417.3, 41_731.9);
        layered_vertical_stress(&[1.7, 2.3, 3.1], &[17_310.0, 18_970.0, 19_430.0], 3.3, 5.9);
        layered_vertical_stress_with(&Settings::DEFAULT, &[1.7, 2.3, 3.1], &[17_310.0, 18_970.0, 19_430.0], 3.3, 5.9);
        darcy_velocity(3.7e-6, 0.371);
        darcy_flow(3.7e-6, 0.371, 12.37);
        seepage_velocity(3.7e-6, 0.371, 0.4137);
        darcy_seepage(3.7e-6, 0.371, 12.37, 0.4137);
        equivalent_permeability(&[1.3, 2.7, 0.9], &[3.7e-6, 1.3e-7, 8.1e-5]);
        critical_hydraulic_gradient(2.683, 0.7391);
        exit_gradient_safety(0.9731, 0.4317);
        mohr_coulomb_shear_strength(13_700.0, 83_417.0, 0.5237);
        mohr_coulomb_safety(371_300.0, 93_700.0, 13_700.0, 0.5237);
    }
    .to_vec()
}

fn bearing_calls() -> Vec<(&'static str, String)> {
    let s = &Settings::DEFAULT;
    pins! {
        terzaghi_bearing_capacity(13_700.0, 17_310.0, 18_970.0, 1.73, 0.5237, TerzaghiShape::Continuous, false);
        terzaghi_bearing_capacity(13_700.0, 17_310.0, 18_970.0, 1.73, 0.5237, TerzaghiShape::Square, true);
        terzaghi_bearing_capacity(13_700.0, 17_310.0, 18_970.0, 1.73, 0.5237, TerzaghiShape::Circular, false);
        terzaghi_bearing_capacity_with(s, 13_700.0, 17_310.0, 18_970.0, 1.73, 0.4713, TerzaghiShape::Square, false);
        terzaghi_bearing_capacity_table(s, &UfcTable52::UFC_TABLE_5_2, 13_700.0, 17_310.0, 18_970.0, 1.73, 0.5237, TerzaghiShape::Continuous, false);
        meyerhof_bearing_capacity(13_700.0, 17_310.0, 18_970.0, 1.73, 2.91, 1.13, 0.5237, 0.0731);
        hansen_bearing_capacity(13_700.0, 17_310.0, 18_970.0, 1.73, 2.91, 1.13, 0.5237, 371_300.0, 41_300.0, 3_170.0, 0.0371, 0.0529);
        general_bearing_capacity(13_700.0, 17_310.0, 18_970.0, 1.73, 21.3, 11.7, 9.3, 1.31, 1.17, 0.83);
        groundwater_bearing_correction(17_310.0, 19_430.0, 1.13, 1.73, 0.87);
        groundwater_bearing_correction_with(s, 17_310.0, 19_430.0, 1.13, 1.73, 2.37);
        effective_footing(1.73, 2.91, 0.137, 0.213);
        gross_factor_of_safety(1_371_300.0, 413_700.0);
        net_factor_of_safety(1_371_300.0, 413_700.0, 21_370.0);
    }
    .to_vec()
}

fn wall_calls() -> Vec<(&'static str, String)> {
    let forces = [
        WallForce {
            vertical: 137_310.0,
            horizontal: 0.0,
            arm_x: 0.713,
            arm_y: 0.0,
        },
        WallForce {
            vertical: 0.0,
            horizontal: 41_730.0,
            arm_x: 0.0,
            arm_y: 1.371,
        },
    ];
    pins! {
        rankine_coefficients(0.5237, 0.1037);
        rankine_ka(0.5237, 0.1037);
        rankine_kp(0.5237, 0.1037);
        rankine_lateral_force(0.2931, 18_970.0, 4.73, 7_310.0, 13_700.0, true);
        rankine_lateral_force(3.1371, 18_970.0, 4.73, 0.0, 0.0, false);
        rankine_tension_crack_depth(7_310.0, 18_970.0, 0.3173);
        at_rest_coefficient(0.5237, 2.37);
        coulomb_coefficients(0.5237, 0.2731, 0.0731, 0.0937);
        coulomb_ka(0.5237, 0.2731, 0.0731, 0.0937);
        coulomb_kp(0.5237, 0.2031, 0.0731, 0.0937);
        mononobe_okabe_ka(0.5237, 0.2731, 0.0731, 0.0937, 0.1137, 0.0537);
        mononobe_okabe_kp(0.5237, 0.2031, 0.0731, 0.0937, 0.1137, 0.0537);
        mononobe_okabe_force(0.5237, 0.2731, 0.0731, 0.0937, 0.1137, 0.0537, 18_970.0, 4.73);
        overturning_safety_factor(371_300.0, 137_700.0);
        sliding_safety_factor(137_310.0, 0.4713, 3_170.0, 2.31, 21_370.0, 41_730.0);
        eccentricity(2.31, 371_300.0, 137_700.0, 137_310.0);
        base_pressure_max(137_310.0, 2.31, 0.371);
        base_pressure_min(137_310.0, 2.31, 0.371);
        retaining_wall_stability(&forces, 2.31, 0.4713, 3_170.0, 21_370.0);
    }
    .to_vec()
}

fn settlement_calls() -> Vec<(&'static str, String)> {
    pins! {
        point_load_stress(371_300.0, 1.73, 2.37);
        line_load_stress(37_130.0, 1.73, 2.37);
        strip_load_stress(137_300.0, 1.73, 2.37, 3.13);
        circular_load_stress(137_300.0, 2.37, 1.73);
        circular_load_stress_at(137_300.0, 2.37, 0.97, 1.73);
        rectangular_corner_stress(137_300.0, 1.73, 2.91, 2.37);
        rectangular_load_stress(137_300.0, 1.73, 2.91, 0.37, 0.53, 2.37);
        primary_consolidation_settlement(4.37, 0.9137, 0.3173, 0.0537, 73_100.0, 41_300.0, 91_300.0);
        consolidation_time_factor(2.7e-7, 3.1e7, 2.13);
        degree_of_consolidation(0.3173);
        degree_of_consolidation(1.371);
        time_factor_from_degree(0.4713);
        degree_of_consolidation_at_depth(0.371, 0.3173);
        degree_of_consolidation_hand(0.3173);
        immediate_elastic_settlement(137_300.0, 1.73, 13.7e6, 0.3173, 0.9137);
        corner_influence_factor(1.731);
        centre_influence_factor(2.317);
        secondary_compression_settlement(0.0137, 0.8173, 4.37, 3.7, 31.9);
    }
    .to_vec()
}

fn slope_calls() -> Vec<(&'static str, String)> {
    let slices = [
        Slice {
            weight: 21_370.0,
            width: 1.37,
            alpha: -0.1731,
            u: 3_170.0,
            c: 4_370.0,
            phi: 0.4713,
        },
        Slice {
            weight: 41_730.0,
            width: 1.37,
            alpha: 0.0731,
            u: 5_310.0,
            c: 4_370.0,
            phi: 0.4713,
        },
        Slice {
            weight: 31_370.0,
            width: 1.37,
            alpha: 0.3137,
            u: 2_130.0,
            c: 4_370.0,
            phi: 0.4713,
        },
    ];
    pins! {
        fellenius_slices(&slices);
        bishop_simplified_slices(&slices, 50, 1e-9);
        with(&[Slice::default(); 6], |out| circle_slices(5.37, 0.6137, 3.13, 9.17, 9.53, -1.0, 7.1, 18_970.0, 7_310.0, 0.4713, 0.213, out));
        infinite_slope_safety(0.3731, 3.17, 18_970.0, 4_370.0, 0.4713);
        infinite_slope_safety_water(0.3731, 3.17, 18_970.0, 19_430.0, 9_810.0, 4_370.0, 0.4713, 0.531);
    }
    .to_vec()
}

fn pile_calls() -> Vec<(&'static str, String)> {
    pins! {
        pile_alpha_side(0.713, 53_700.0, 1.27, 13.7);
        pile_alpha_transition(63_700.0, 101_325.0, 0.5137, 0.1731);
        pile_beta(0.8137, 0.3731);
        pile_beta_side(0.2731, 91_300.0, 1.27, 13.7);
        pile_tip(0.1273, 53_700.0, 9.1, 137_300.0, 21.3);
        pile_total_capacity(&[371_300.0, 213_700.0], 91_730.0);
        pile_block_capacity(3.73, 5.31, 13.7, 41_300.0, 713_700.0);
        pile_group_capacity(9.0, 913_700.0, 0.7131, 7_137_300.0);
        pile_allowable_load(913_700.0, 2.37);
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        cyclic_stress_ratio(0.2137, 183_417.0, 91_373.0, 0.9173);
        cyclic_stress_ratio_with(&Settings::DEFAULT, 0.2137, 183_417.0, 91_373.0, 0.9173);
        magnitude_scaling_factor(6.37, 1.731);
        magnitude_scaling_factor_set(6.37, &MsfSet::NCEER_LOWER);
        magnitude_scaling_factor_set(7.13, &MsfSet::NCEER_UPPER);
        liquefaction_safety(0.2731, 1.1731, 0.2317);
        fraction(22, 7);
        fraction(1, 0);
        linear_from_log10(Measured::new(-5.4317, 0.0731).unwrap());
        log10_from_linear(3.7e-6, 1.3e-7);
        named_set_value("codata2022", "speed_of_light");
        Settings::DEFAULT.fingerprint();
        Settings::DEFAULT.validate();
        Settings::DEFAULT.get("unit_weight_water");
        Settings::DEFAULT.yaml().to_string();
        Settings::from_yaml("geotech:\n").is_ok();
        Settings::info().len();
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [
        soil_calls(),
        bearing_calls(),
        wall_calls(),
        settlement_calls(),
        slope_calls(),
        pile_calls(),
        other_calls(),
    ]
    .concat()
    {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
