//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//!
//! The functions of the C boundary `settings_align`, `settings_size`, `settings_default`, `settings_get`,
//! `settings_set`, `settings_set_fraction`, `settings_set_named`, `settings_validate`, `settings_yaml`,
//! `settings_fingerprint`, `settings_apply_yaml`, `settings_apply_env_text`, `settings_apply_env_var`,
//! `settings_info` and `settings_info_count` are the methods of `Settings`; the ones with a number are below.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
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
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// The second form of `run`: NaN is a permitted input and result of this function, because its documentation says
/// so (`linear_from_log10` does not check the value of a measured number and has no error).
fn run_nan<R: Debug>(call: impl FnOnce() -> R) {
    let result = catch_unwind(AssertUnwindSafe(call));
    assert!(result.is_ok(), "panic in linear_from_log10");
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn soil_phase_and_weights() {
    let s = &Settings::DEFAULT;
    sweeps! {
        // name(argument = good value, ...) => call;
        void_ratio_from_porosity(a = 0.41) => void_ratio_from_porosity(a);
        porosity_from_void_ratio(a = 0.7) => porosity_from_void_ratio(a);
        void_ratio_from_volumes(a = 0.037, b = 0.063) => void_ratio_from_volumes(a, b);
        porosity_from_volumes(a = 0.037, b = 0.101) => porosity_from_volumes(a, b);
        degree_of_saturation(a = 0.021, b = 0.037) => degree_of_saturation(a, b);
        water_content(a = 0.031, b = 0.127) => water_content(a, b);
        saturation_from_water_content(a = 0.23, b = 2.68, c = 0.73) => saturation_from_water_content(a, b, c);
        unit_weight_dry(a = 2.68, b = 0.73) => unit_weight_dry(a, b);
        unit_weight_moist(a = 2.68, b = 0.73, c = 0.61) => unit_weight_moist(a, b, c);
        unit_weight_saturated(a = 2.68, b = 0.73) => unit_weight_saturated(a, b);
        unit_weight_buoyant(a = 2.68, b = 0.73) => unit_weight_buoyant(a, b);
        unit_weights(a = 2.68, b = 0.73, c = 0.61) => unit_weights(a, b, c);
        unit_weights_with(a = 2.68, b = 0.73, c = 0.61) => unit_weights_with(s, a, b, c);
        unit_weight_dry_with(a = 2.68, b = 0.73) => unit_weight_dry_with(s, a, b);
        unit_weight_moist_with(a = 2.68, b = 0.73, c = 0.61) => unit_weight_moist_with(s, a, b, c);
        unit_weight_saturated_with(a = 2.68, b = 0.73) => unit_weight_saturated_with(s, a, b);
        unit_weight_buoyant_with(a = 2.68, b = 0.73) => unit_weight_buoyant_with(s, a, b);
        relative_density_value(a = 0.73, b = 0.91, c = 0.47) => relative_density_value(a, b, c);
        relative_density(a = 0.73, b = 0.91, c = 0.47) => relative_density(a, b, c);
        effective_vertical_stress(a = 183_417.0, b = 41_731.0) => effective_vertical_stress(a, b);
        layered_vertical_stress(a = 1.7, b = 17_310.0, c = 3.3, d = 3.9) => layered_vertical_stress(&[a, 2.3], &[b, 18_970.0], c, d);
        layered_vertical_stress_with(a = 1.7, b = 17_310.0, c = 3.3, d = 3.9) => layered_vertical_stress_with(s, &[a, 2.3], &[b, 18_970.0], c, d);
        darcy_velocity(a = 3.7e-6, b = 0.37) => darcy_velocity(a, b);
        darcy_flow(a = 3.7e-6, b = 0.37, c = 12.3) => darcy_flow(a, b, c);
        seepage_velocity(a = 3.7e-6, b = 0.37, c = 0.41) => seepage_velocity(a, b, c);
        darcy_seepage(a = 3.7e-6, b = 0.37, c = 12.3, d = 0.41) => darcy_seepage(a, b, c, d);
        equivalent_permeability(a = 1.3, b = 3.7e-6, c = 2.7) => equivalent_permeability(&[a, c], &[b, 1.3e-7]);
        critical_hydraulic_gradient(a = 2.68, b = 0.73) => critical_hydraulic_gradient(a, b);
        exit_gradient_safety(a = 0.97, b = 0.43) => exit_gradient_safety(a, b);
        mohr_coulomb_shear_strength(a = 13_700.0, b = 83_417.0, c = 0.52) => mohr_coulomb_shear_strength(a, b, c);
        mohr_coulomb_safety(a = 371_300.0, b = 93_700.0, c = 13_700.0, d = 0.52) => mohr_coulomb_safety(a, b, c, d);
    }
}

#[test]
fn bearing_capacity() {
    let s = &Settings::DEFAULT;
    sweeps! {
        terzaghi_bearing_capacity(c = 13_700.0, q = 17_310.0, g = 18_970.0, b = 1.7, p = 0.52) => terzaghi_bearing_capacity(c, q, g, b, p, TerzaghiShape::Square, true);
        terzaghi_bearing_capacity_with(c = 13_700.0, q = 17_310.0, g = 18_970.0, b = 1.7, p = 0.47) => terzaghi_bearing_capacity_with(s, c, q, g, b, p, TerzaghiShape::Circular, false);
        terzaghi_bearing_capacity_table(c = 13_700.0, q = 17_310.0, g = 18_970.0, b = 1.7, p = 0.52) => terzaghi_bearing_capacity_table(s, &UfcTable52::UFC_TABLE_5_2, c, q, g, b, p, TerzaghiShape::Continuous, false);
        meyerhof_bearing_capacity(c = 13_700.0, q = 17_310.0, g = 18_970.0, b = 1.7, l = 2.9, df = 1.1, p = 0.52, t = 0.07) => meyerhof_bearing_capacity(c, q, g, b, l, df, p, t);
        hansen_bearing_capacity(c = 13_700.0, q = 17_310.0, g = 18_970.0, b = 1.7, l = 2.9, df = 1.1, p = 0.52, v = 371_300.0, h = 41_300.0, ca = 3_170.0, eta = 0.037, beta = 0.052) => hansen_bearing_capacity(c, q, g, b, l, df, p, v, h, ca, eta, beta);
        general_bearing_capacity(c = 13_700.0, q = 17_310.0, g = 18_970.0, b = 1.7, nc = 21.3, nq = 11.7, ng = 9.3, pc = 1.3, pq = 1.1, pg = 0.83) => general_bearing_capacity(c, q, g, b, nc, nq, ng, pc, pq, pg);
        groundwater_bearing_correction(g = 17_310.0, gs = 19_430.0, df = 1.1, b = 1.7, dw = 0.87) => groundwater_bearing_correction(g, gs, df, b, dw);
        groundwater_bearing_correction_with(g = 17_310.0, gs = 19_430.0, df = 1.1, b = 1.7, dw = 2.3) => groundwater_bearing_correction_with(s, g, gs, df, b, dw);
        effective_footing(b = 1.7, l = 2.9, eb = 0.13, el = 0.21) => effective_footing(b, l, eb, el);
        gross_factor_of_safety(a = 1_371_300.0, b = 413_700.0) => gross_factor_of_safety(a, b);
        net_factor_of_safety(a = 1_371_300.0, b = 413_700.0, c = 21_370.0) => net_factor_of_safety(a, b, c);
    }
}

#[test]
fn walls() {
    sweeps! {
        rankine_coefficients(p = 0.52, b = 0.1) => rankine_coefficients(p, b);
        rankine_ka(p = 0.52, b = 0.1) => rankine_ka(p, b);
        rankine_kp(p = 0.52, b = 0.1) => rankine_kp(p, b);
        rankine_lateral_force(k = 0.29, g = 18_970.0, h = 4.7, c = 7_310.0, q = 13_700.0) => rankine_lateral_force(k, g, h, c, q, true);
        rankine_lateral_force_passive(k = 3.1, g = 18_970.0, h = 4.7, c = 0.0, q = 0.0) => rankine_lateral_force(k, g, h, c, q, false);
        rankine_tension_crack_depth(c = 7_310.0, g = 18_970.0, k = 0.31) => rankine_tension_crack_depth(c, g, k);
        at_rest_coefficient(p = 0.52, o = 2.3) => at_rest_coefficient(p, o);
        coulomb_coefficients(p = 0.52, d = 0.27, b = 0.07, t = 0.09) => coulomb_coefficients(p, d, b, t);
        coulomb_ka(p = 0.52, d = 0.27, b = 0.07, t = 0.09) => coulomb_ka(p, d, b, t);
        coulomb_kp(p = 0.52, d = 0.2, b = 0.07, t = 0.09) => coulomb_kp(p, d, b, t);
        mononobe_okabe_ka(p = 0.52, d = 0.27, b = 0.07, t = 0.09, kh = 0.11, kv = 0.05) => mononobe_okabe_ka(p, d, b, t, kh, kv);
        mononobe_okabe_kp(p = 0.52, d = 0.2, b = 0.07, t = 0.09, kh = 0.11, kv = 0.05) => mononobe_okabe_kp(p, d, b, t, kh, kv);
        mononobe_okabe_force(p = 0.52, d = 0.27, b = 0.07, t = 0.09, kh = 0.11, kv = 0.05, g = 18_970.0, h = 4.7) => mononobe_okabe_force(p, d, b, t, kh, kv, g, h);
        overturning_safety_factor(a = 371_300.0, b = 137_700.0) => overturning_safety_factor(a, b);
        sliding_safety_factor(v = 137_310.0, f = 0.47, a = 3_170.0, b = 2.3, p = 21_370.0, h = 41_730.0) => sliding_safety_factor(v, f, a, b, p, h);
        eccentricity(b = 2.3, r = 371_300.0, o = 137_700.0, v = 137_310.0) => eccentricity(b, r, o, v);
        base_pressure_max(v = 137_310.0, b = 2.3, e = 0.37) => base_pressure_max(v, b, e);
        base_pressure_min(v = 137_310.0, b = 2.3, e = 0.37) => base_pressure_min(v, b, e);
        retaining_wall_stability(v = 137_310.0, x = 0.71, h = 41_730.0, y = 1.37, b = 2.3, f = 0.47, a = 3_170.0, p = 21_370.0) => retaining_wall_stability(
            &[WallForce { vertical: v, horizontal: 0.0, arm_x: x, arm_y: 0.0 }, WallForce { vertical: 0.0, horizontal: h, arm_x: 0.0, arm_y: y }],
            b, f, a, p);
    }
}

#[test]
fn settlement_and_stress() {
    sweeps! {
        point_load_stress(a = 371_300.0, b = 1.7, c = 2.4) => point_load_stress(a, b, c);
        line_load_stress(a = 37_130.0, b = 1.7, c = 2.4) => line_load_stress(a, b, c);
        strip_load_stress(a = 137_300.0, b = 1.7, c = 2.4, d = 3.1) => strip_load_stress(a, b, c, d);
        circular_load_stress(a = 137_300.0, b = 2.4, c = 1.7) => circular_load_stress(a, b, c);
        circular_load_stress_at(a = 137_300.0, b = 2.4, c = 0.97, d = 1.7) => circular_load_stress_at(a, b, c, d);
        rectangular_corner_stress(a = 137_300.0, b = 1.7, c = 2.9, d = 2.4) => rectangular_corner_stress(a, b, c, d);
        rectangular_load_stress(a = 137_300.0, b = 1.7, c = 2.9, d = 0.37, e = 0.53, f = 2.4) => rectangular_load_stress(a, b, c, d, e, f);
        primary_consolidation_settlement(h = 4.37, e0 = 0.91, cc = 0.31, cr = 0.05, s0 = 73_100.0, ds = 41_300.0, pc = 91_300.0) => primary_consolidation_settlement(h, e0, cc, cr, s0, ds, pc);
        consolidation_time_factor(a = 2.7e-7, b = 3.1e7, c = 2.1) => consolidation_time_factor(a, b, c);
        degree_of_consolidation(a = 0.31) => degree_of_consolidation(a);
        time_factor_from_degree(a = 0.47) => time_factor_from_degree(a);
        degree_of_consolidation_at_depth(a = 0.37, b = 0.31) => degree_of_consolidation_at_depth(a, b);
        degree_of_consolidation_hand(a = 0.31) => degree_of_consolidation_hand(a);
        immediate_elastic_settlement(a = 137_300.0, b = 1.7, c = 13.7e6, d = 0.31, e = 0.91) => immediate_elastic_settlement(a, b, c, d, e);
        corner_influence_factor(a = 1.73) => corner_influence_factor(a);
        centre_influence_factor(a = 2.3) => centre_influence_factor(a);
        secondary_compression_settlement(a = 0.0137, b = 0.81, c = 4.37, d = 3.7, e = 31.9) => secondary_compression_settlement(a, b, c, d, e);
    }
}

fn slice_list(a: [f64; 6]) -> [Slice; 3] {
    let good = Slice {
        weight: 21_370.0,
        width: 1.37,
        alpha: 0.07,
        u: 3_170.0,
        c: 4_370.0,
        phi: 0.47,
    };
    let bad = Slice {
        weight: a[0],
        width: a[1],
        alpha: a[2],
        u: a[3],
        c: a[4],
        phi: a[5],
    };
    [good, bad, good]
}

#[test]
fn slopes_and_piles() {
    sweeps! {
        fellenius_slices(w = 21_370.0, b = 1.37, al = 0.07, u = 3_170.0, c = 4_370.0, p = 0.47) => fellenius_slices(&slice_list([w, b, al, u, c, p]));
        bishop_simplified_slices(w = 21_370.0, b = 1.37, al = 0.07, u = 3_170.0, c = 4_370.0, p = 0.47) => bishop_simplified_slices(&slice_list([w, b, al, u, c, p]), 50, 1e-9);
        bishop_simplified_slices_tolerance(t = 1e-9, w = 21_370.0) => bishop_simplified_slices(&slice_list([w, 1.37, 0.07, 3_170.0, 4_370.0, 0.47]), 50, t);
        circle_slices(h = 5.37, b = 0.61, xc = 3.1, yc = 9.2, r = 9.5, xl = -1.0, xr = 7.1, g = 18_970.0, c = 7_310.0, p = 0.47, ru = 0.2) => {
            let mut out = [Slice::default(); 6];
            circle_slices(h, b, xc, yc, r, xl, xr, g, c, p, ru, &mut out).map(|()| out)
        };
        infinite_slope_safety(b = 0.37, h = 3.2, g = 18_970.0, c = 4_370.0, p = 0.47) => infinite_slope_safety(b, h, g, c, p);
        infinite_slope_safety_water(b = 0.37, h = 3.2, g = 18_970.0, gs = 19_430.0, gw = 9_810.0, c = 4_370.0, p = 0.47, m = 0.53) => infinite_slope_safety_water(b, h, g, gs, gw, c, p, m);
        pile_alpha_side(a = 0.71, c = 53_700.0, p = 1.27, l = 13.7) => pile_alpha_side(a, c, p, l);
        pile_alpha_transition(a = 63_700.0, b = 101_325.0, c = 0.51, d = 0.17) => pile_alpha_transition(a, b, c, d);
        pile_beta(k = 0.81, d = 0.37) => pile_beta(k, d);
        pile_beta_side(b = 0.27, s = 91_300.0, p = 1.27, l = 13.7) => pile_beta_side(b, s, p, l);
        pile_tip(a = 0.127, c = 53_700.0, nc = 9.1, s = 137_300.0, nq = 21.3) => pile_tip(a, c, nc, s, nq);
        pile_total_capacity(a = 371_300.0, t = 91_730.0) => pile_total_capacity(&[a, 213_700.0], t);
        pile_block_capacity(a = 3.7, b = 5.3, c = 13.7, d = 41_300.0, e = 713_700.0) => pile_block_capacity(a, b, c, d, e);
        pile_group_capacity(n = 9.0, s = 913_700.0, e = 0.71, b = 7_137_300.0) => pile_group_capacity(n, s, e, b);
        pile_allowable_load(a = 913_700.0, b = 2.3) => pile_allowable_load(a, b);
    }
}

#[test]
fn liquefaction_and_settings() {
    let s = &Settings::DEFAULT;
    sweeps! {
        cyclic_stress_ratio(a = 0.21, b = 183_417.0, c = 91_373.0, d = 0.91) => cyclic_stress_ratio(a, b, c, d);
        cyclic_stress_ratio_with(a = 0.21, b = 183_417.0, c = 91_373.0, d = 0.91) => cyclic_stress_ratio_with(s, a, b, c, d);
        magnitude_scaling_factor(m = 6.37, n = 1.73) => magnitude_scaling_factor(m, n);
        magnitude_scaling_factor_set(m = 6.37) => magnitude_scaling_factor_set(m, &MsfSet::NCEER_LOWER);
        liquefaction_safety(a = 0.27, b = 1.17, c = 0.23) => liquefaction_safety(a, b, c);
        log10_from_linear(a = 3.7e-6, b = 1.3e-7) => log10_from_linear(a, b);
        settings_set(a = 9_810.0, b = 1.0) => Measured::new(a, b).map_err(|_| ()).and_then(|m| {
            let mut copy = Settings::DEFAULT;
            copy.set("unit_weight_water", m).map_err(|_| ())?;
            Ok(copy.get("unit_weight_water"))
        });
    }
}

#[test]
fn nan_is_permitted_where_the_documentation_says_so() {
    for v in SPECIAL {
        for s in SPECIAL {
            if let Ok(m) = Measured::new(v, s) {
                run_nan(|| linear_from_log10(m));
            }
        }
    }
}

#[test]
fn whole_numbers() {
    const INTS: [i64; 5] = [0, -1, 1, i64::MIN, i64::MAX];
    for num in INTS {
        for den in INTS {
            let name = format!("fraction({num}, {den})");
            let r = catch_unwind(|| fraction(num, den));
            let r = r.unwrap_or_else(|_| panic!("panic in {name}"));
            assert!(r.is_none_or(|x| !x.is_nan()), "{name} gave NaN");
            let r = catch_unwind(|| {
                let mut s = Settings::DEFAULT;
                s.set_fraction("unit_weight_water", num, den)
                    .map(|()| s.get("unit_weight_water"))
            });
            let r = r.unwrap_or_else(|_| panic!("panic in set_fraction({num}, {den})"));
            if let Ok(Some(m)) = r {
                assert!(!m.value().is_nan(), "set_fraction({num}, {den}) gave NaN");
            }
        }
    }
    let slices = slice_list([21_370.0, 1.37, 0.07, 3_170.0, 4_370.0, 0.47]);
    for iterations in [0, 1, 2, u32::MAX] {
        let r = catch_unwind(|| bishop_simplified_slices(&slices, iterations, 1e-9));
        assert!(r.is_ok(), "panic in bishop_simplified_slices({iterations})");
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let s = &Settings::DEFAULT;
    let some = [1.0, 2.0];
    let calls: [(&str, bool); 11] = [
        (
            "layered_vertical_stress empty",
            layered_vertical_stress(&[], &[], 1.0, 1.0).is_ok(),
        ),
        (
            "layered_vertical_stress short",
            layered_vertical_stress(&some, &some[..1], 1.0, 1.0).is_ok(),
        ),
        (
            "layered_vertical_stress long",
            layered_vertical_stress(&some[..1], &some, 1.0, 1.0).is_ok(),
        ),
        (
            "layered_vertical_stress_with empty",
            layered_vertical_stress_with(s, &[], &[], 1.0, 1.0).is_ok(),
        ),
        (
            "equivalent_permeability empty",
            equivalent_permeability(&[], &[]).is_ok(),
        ),
        (
            "equivalent_permeability short",
            equivalent_permeability(&some, &some[..1]).is_ok(),
        ),
        (
            "equivalent_permeability long",
            equivalent_permeability(&some[..1], &some).is_ok(),
        ),
        ("fellenius_slices empty", fellenius_slices(&[]).is_ok()),
        (
            "bishop_simplified_slices empty",
            bishop_simplified_slices(&[], 10, 1e-9).is_ok(),
        ),
        (
            "retaining_wall_stability empty",
            retaining_wall_stability(&[], 1.0, 0.5, 0.0, 0.0).is_ok(),
        ),
        (
            "circle_slices empty",
            circle_slices(
                5.0,
                0.6,
                3.0,
                9.0,
                9.5,
                -1.0,
                7.0,
                18e3,
                5e3,
                0.5,
                0.0,
                &mut [],
            )
            .is_ok(),
        ),
    ];
    for (name, ok) in calls {
        assert!(!ok, "{name}: no error");
    }
}
