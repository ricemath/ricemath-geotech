//! Tests of the module `bearing`: reference values from `tools/oracle/bearing.py` (tests/data/bearing.tsv),
//! the numbers of the task, errors, warnings and a Monte Carlo check with a fixed seed.

#![expect(
    clippy::cognitive_complexity,
    clippy::std_instead_of_core,
    reason = "kept to keep the result bits and the C boundary as they are"
)]
#![expect(
    clippy::unreadable_literal,
    clippy::many_single_char_names,
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]

use ricemath_geotech::Error;
use ricemath_geotech::bearing::*;
use ricemath_geotech::settings::{Settings, UfcTable52};
use ricemath_geotech::uncertain::{Measured, UncertainError, WarningKind};
use std::fs;

const S: Settings = Settings::DEFAULT;
const DEG30: f64 = 30.0 * std::f64::consts::PI / 180.0;

fn rel_ok(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol * want.abs().max(1e-300) || (got == 0.0 && want == 0.0)
}

fn rows() -> Vec<(String, Vec<f64>, f64, Vec<f64>)> {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/bearing.tsv"
    ))
    .unwrap();
    let num = |t: &str| {
        t.split(';')
            .map(|x| x.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    text.lines()
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (
                f[0].to_string(),
                num(f[1]),
                f[2].parse().unwrap(),
                num(f[3]),
            )
        })
        .collect()
}

fn check_gradient(name: &str, x: &[f64], got: &[f64], want: &[f64]) {
    for i in 0..want.len() {
        if want[i].is_nan() {
            continue;
        }
        let scale = want
            .iter()
            .filter(|w| w.is_finite())
            .fold(0.0_f64, |a, w| a.max(w.abs()));
        assert!(
            rel_ok(got[i], want[i], 1e-9) || (got[i] - want[i]).abs() < 1e-12 * scale,
            "{name} {x:?} d{i}: {} vs {}",
            got[i],
            want[i]
        );
    }
}

#[test]
fn reference_values_and_derivatives() {
    let mut count = 0;
    for (name, x, value, grad) in rows() {
        let n = name.as_str();
        match n {
            "terzaghi_strip" | "terzaghi_square_local" | "terzaghi_circle" => {
                let (shape, local) = match n {
                    "terzaghi_strip" => (TerzaghiShape::Continuous, false),
                    "terzaghi_square_local" => (TerzaghiShape::Square, true),
                    _ => (TerzaghiShape::Circular, false),
                };
                let plain =
                    terzaghi_bearing_capacity(x[0], x[1], x[2], x[3], x[4], shape, local).unwrap();
                assert!(
                    rel_ok(plain.q_ult, value, 1e-12),
                    "{n} {x:?}: {} vs {value}",
                    plain.q_ult
                );
                let p = terzaghi_bearing_capacity_propagate(
                    &S,
                    x[..5].try_into().unwrap(),
                    &[0.0; 5],
                    None,
                    shape,
                    local,
                )
                .unwrap();
                assert_eq!(p.output.value.to_bits(), plain.q_ult.to_bits());
                assert_eq!(p.output.std_dev, 0.0);
                check_gradient(n, &x, &p.gradient, &grad);
            }
            "meyerhof" => {
                let plain =
                    meyerhof_bearing_capacity(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7])
                        .unwrap();
                assert!(
                    rel_ok(plain.q_ult, value, 1e-12),
                    "{n} {x:?}: {} vs {value}",
                    plain.q_ult
                );
                let p = meyerhof_bearing_capacity_propagate(
                    x[..8].try_into().unwrap(),
                    &[0.0; 8],
                    None,
                )
                .unwrap();
                assert_eq!(p.output.value.to_bits(), plain.q_ult.to_bits());
                check_gradient(n, &x, &p.gradient, &grad);
            }
            "hansen" => {
                let plain = hansen_bearing_capacity(
                    x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9], x[10], x[11],
                )
                .unwrap();
                assert!(
                    rel_ok(plain.q_ult, value, 1e-12),
                    "{n} {x:?}: {} vs {value}",
                    plain.q_ult
                );
                let p = hansen_bearing_capacity_propagate(
                    x[..12].try_into().unwrap(),
                    &[0.0; 12],
                    None,
                )
                .unwrap();
                assert_eq!(p.output.value.to_bits(), plain.q_ult.to_bits());
                check_gradient(n, &x, &p.gradient, &grad);
            }
            "general" => {
                let plain = general_bearing_capacity(
                    x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9],
                )
                .unwrap();
                assert!(rel_ok(plain.q_ult, value, 1e-12));
                let p = general_bearing_capacity_propagate(
                    x[..10].try_into().unwrap(),
                    &[0.0; 10],
                    None,
                )
                .unwrap();
                check_gradient(n, &x, &p.gradient, &grad);
            }
            "groundwater_surcharge" | "groundwater_weight" => {
                let r = groundwater_bearing_correction(x[0], x[1], x[2], x[3], x[4]).unwrap();
                let (got, g) = {
                    let p = groundwater_bearing_correction_propagate(
                        &S,
                        x[..5].try_into().unwrap(),
                        &[0.0; 5],
                        None,
                    )
                    .unwrap();
                    if n.ends_with("surcharge") {
                        (r.surcharge, p.surcharge)
                    } else {
                        (r.weight, p.weight)
                    }
                };
                assert!(rel_ok(got, value, 1e-12), "{n} {x:?}");
                assert_eq!(g.output.value.to_bits(), got.to_bits());
                check_gradient(n, &x, &g.gradient, &grad);
            }
            "gross_factor_of_safety" => {
                let got = gross_factor_of_safety(x[0], x[1]).unwrap();
                assert!(rel_ok(got, value, 1e-12));
                let p = gross_factor_of_safety_propagate(&[x[0], x[1]], &[0.0; 2], None).unwrap();
                check_gradient(n, &x, &p.gradient, &grad);
            }
            "net_factor_of_safety" => {
                let got = net_factor_of_safety(x[0], x[1], x[2]).unwrap();
                assert!(rel_ok(got, value, 1e-12));
                let p =
                    net_factor_of_safety_propagate(&[x[0], x[1], x[2]], &[0.0; 3], None).unwrap();
                check_gradient(n, &x, &p.gradient, &grad);
            }
            "effective_footing_b" | "effective_footing_l" => {
                let f = effective_footing(x[0], x[1], x[2], x[3]).unwrap();
                let got = if n.ends_with('b') { f.b } else { f.l };
                assert!(rel_ok(got, value, 1e-12));
                let p = effective_footing_propagate(&[x[0], x[1], x[2], x[3]], &[0.0; 4], None)
                    .unwrap();
                let g = if n.ends_with('b') {
                    p[0].gradient
                } else {
                    p[1].gradient
                };
                check_gradient(n, &x, &g, &grad);
            }
            _ => panic!("unknown case {n}"),
        }
        count += 1;
    }
    assert_eq!(count, 37);
}

#[test]
fn numbers_of_the_task_at_30_degrees() {
    let t = terzaghi_bearing_capacity(0.0, 0.0, 1.0, 1.0, DEG30, TerzaghiShape::Continuous, false)
        .unwrap();
    assert!(rel_ok(t.nq, 22.4557416185, 1e-10));
    assert!(rel_ok(t.nc, 37.1624345974, 1e-10));
    assert!(rel_ok(t.ng, 20.0, 1e-12), "the node of Table 5-2");
    let m = meyerhof_bearing_capacity(0.0, 0.0, 1.0, 1.0, 1.0, 0.0, DEG30, 0.0).unwrap();
    assert!(rel_ok(m.nq, 18.4011222187, 1e-10));
    assert!(rel_ok(m.nc, 30.1396277915, 1e-10));
    assert!(rel_ok(m.ng, 15.668040821, 1e-9));
    let h = hansen_bearing_capacity(0.0, 0.0, 1.0, 1.0, 1.0, 0.0, DEG30, 1.0, 0.0, 0.0, 0.0, 0.0)
        .unwrap();
    assert!(rel_ok(h.nq, 18.4011222187, 1e-10));
    assert!(rel_ok(h.nc, 30.1396277915, 1e-10));
    assert!(rel_ok(h.ng, 15.0698138958, 1e-9));
    // A strip, c = 0, q = 18 kPa, g = 18 kN/m^3, B = 2 m, vertical load, no depth factor.
    let s = hansen_bearing_capacity(
        0.0,
        18.0e3,
        18.0e3,
        2.0,
        f64::INFINITY,
        0.0,
        DEG30,
        1.0,
        0.0,
        0.0,
        0.0,
        0.0,
    )
    .unwrap();
    assert!(rel_ok(s.q_ult, 602.47685006e3, 1e-10), "{}", s.q_ult);
    assert_eq!(s.q_ult, s.term_c + s.term_q + s.term_g);
}

#[test]
fn nc_limit_for_small_phi_is_pi_plus_2() {
    let want = std::f64::consts::PI + 2.0;
    for phi in [0.0, 1e-12, 1e-8, 1e-5, 1e-3] {
        let m = meyerhof_bearing_capacity(1.0, 0.0, 1.0, 1.0, 1.0, 0.0, phi, 0.0).unwrap();
        let h = hansen_bearing_capacity(1.0, 0.0, 1.0, 1.0, 1.0, 0.0, phi, 1.0, 0.0, 0.0, 0.0, 0.0)
            .unwrap();
        let tol = if phi == 0.0 { 1e-14 } else { 3.0 * phi + 1e-12 };
        assert!(rel_ok(m.nc, want, tol), "meyerhof {phi}: {}", m.nc);
        if phi == 0.0 {
            assert!(rel_ok(h.nc, want, 1e-14));
        }
    }
    // Terzaghi: 3 pi/2 + 1, continuous across 0.
    let want_t = 1.5 * std::f64::consts::PI + 1.0;
    let t0 = terzaghi_bearing_capacity(1.0, 0.0, 1.0, 1.0, 0.0, TerzaghiShape::Continuous, false)
        .unwrap();
    let t1 = terzaghi_bearing_capacity(1.0, 0.0, 1.0, 1.0, 1e-9, TerzaghiShape::Continuous, false)
        .unwrap();
    assert!(rel_ok(t0.nc, want_t, 1e-14) && rel_ok(t1.nc, want_t, 1e-8));
    assert_eq!(t0.nq, 1.0);
}

#[test]
fn local_shear_uses_the_setting_and_other_functions_do_not() {
    let a = terzaghi_bearing_capacity(
        10.0e3,
        20.0e3,
        18.0e3,
        2.0,
        DEG30,
        TerzaghiShape::Square,
        true,
    )
    .unwrap();
    let mut s = Settings::DEFAULT;
    s.set("local_shear_fraction", Measured::exact(0.5)).unwrap();
    let b = terzaghi_bearing_capacity_with(
        &s,
        10.0e3,
        20.0e3,
        18.0e3,
        2.0,
        DEG30,
        TerzaghiShape::Square,
        true,
    )
    .unwrap();
    assert_ne!(a.q_ult, b.q_ult);
    assert_eq!(
        a.q_ult,
        terzaghi_bearing_capacity_with(
            &S,
            10.0e3,
            20.0e3,
            18.0e3,
            2.0,
            DEG30,
            TerzaghiShape::Square,
            true
        )
        .unwrap()
        .q_ult
    );
    // General local shear: c and tan(phi) are 2/3 of the full values.
    let full = terzaghi_bearing_capacity(
        0.0,
        0.0,
        18.0e3,
        2.0,
        (2.0_f64 / 3.0 * DEG30.tan()).atan(),
        TerzaghiShape::Square,
        false,
    )
    .unwrap();
    let loc = terzaghi_bearing_capacity(0.0, 0.0, 18.0e3, 2.0, DEG30, TerzaghiShape::Square, true)
        .unwrap();
    assert!(rel_ok(loc.q_ult, full.q_ult, 1e-12));
    // The setting has a standard deviation: it enters the `_u` form.
    let mut sd = Settings::DEFAULT;
    sd.set("local_shear_fraction_sd", Measured::exact(0.05))
        .unwrap();
    let m = |v: f64| Measured::exact(v);
    let u = terzaghi_bearing_capacity_u(
        &sd,
        m(10.0e3),
        m(20.0e3),
        m(18.0e3),
        m(2.0),
        m(DEG30),
        TerzaghiShape::Square,
        true,
    )
    .unwrap();
    assert!(u.std_dev > 0.0);
    let u0 = terzaghi_bearing_capacity_u(
        &sd,
        m(10.0e3),
        m(20.0e3),
        m(18.0e3),
        m(2.0),
        m(DEG30),
        TerzaghiShape::Square,
        false,
    )
    .unwrap();
    assert_eq!(u0.std_dev, 0.0);
}

#[test]
fn table_5_2_interpolation_in_ln_ng() {
    let t = UfcTable52::UFC_TABLE_5_2;
    // Midway between the nodes 21 and 22 degrees (5.1 and 5.9): the geometric mean.
    let phi = 21.5_f64.to_radians();
    let r = terzaghi_bearing_capacity(0.0, 0.0, 1.0, 1.0, phi, TerzaghiShape::Continuous, false)
        .unwrap();
    assert!(rel_ok(r.ng, (5.1_f64 * 5.9).sqrt(), 1e-12));
    // Between 0 and 2 degrees Ng is linear from 0.
    let r = terzaghi_bearing_capacity(
        0.0,
        0.0,
        1.0,
        1.0,
        1.0_f64.to_radians(),
        TerzaghiShape::Continuous,
        false,
    )
    .unwrap();
    assert!(rel_ok(r.ng, 0.075, 1e-12));
    // A table of the caller is used.
    let mut alt = t;
    alt.ng_terzaghi[20] = Measured::exact(40.0);
    let r = terzaghi_bearing_capacity_table(
        &S,
        &alt,
        0.0,
        0.0,
        1.0,
        1.0,
        DEG30,
        TerzaghiShape::Continuous,
        false,
    )
    .unwrap();
    assert!(rel_ok(r.ng, 40.0, 1e-12));
}

#[test]
fn shape_and_inclination_rules() {
    // Meyerhof: no shape factor together with an inclined load.
    let a = meyerhof_bearing_capacity(0.0, 20.0e3, 18.0e3, 2.0, 4.0, 0.0, DEG30, 0.1).unwrap();
    assert_eq!(a.pq, (1.0 - 2.0 * 0.1 / std::f64::consts::PI).powi(2));
    let v = meyerhof_bearing_capacity(0.0, 20.0e3, 18.0e3, 2.0, 4.0, 0.0, DEG30, 0.0).unwrap();
    assert!(v.pq > 1.0);
    // Terzaghi shape factors of Table 5-5.
    let sq =
        terzaghi_bearing_capacity(1.0, 0.0, 1.0, 1.0, 0.3, TerzaghiShape::Square, false).unwrap();
    assert_eq!((sq.pc, sq.pq, sq.pg), (1.3, 1.0, 0.8));
    let ci =
        terzaghi_bearing_capacity(1.0, 0.0, 1.0, 1.0, 0.3, TerzaghiShape::Circular, false).unwrap();
    assert_eq!(ci.pg, 0.6);
    // Hansen phi = 0 uses the additive form of Eq. 5-21: 1 + sc + dc - ic - bc - gc.
    let h = hansen_bearing_capacity(
        50.0e3, 0.0, 0.0, 2.0, 2.0, 0.5, 0.0, 1.0e6, 0.0, 0.0, 0.0, 0.0,
    )
    .unwrap();
    assert!(rel_ok(h.pc, 1.0 + 0.2 + 0.4 * 0.25, 1e-14));
    assert_eq!((h.nq, h.ng, h.pq), (1.0, 0.0, 1.0));
    // Hansen: the depth parameter k is atan(Df/B) for Df/B of 1 or more.
    let d = hansen_bearing_capacity(1.0, 0.0, 0.0, 1.0, 1.0, 2.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0)
        .unwrap();
    assert!(rel_ok(d.pc, 1.0 + 0.2 + 0.4 * 2.0_f64.atan(), 1e-14));
}

#[test]
fn general_form_adds_the_three_terms() {
    let r = general_bearing_capacity(10.0e3, 20.0e3, 18.0e3, 2.0, 30.0, 18.0, 15.0, 1.1, 1.2, 0.9)
        .unwrap();
    assert_eq!(r.term_c, 10.0e3 * 30.0 * 1.1);
    assert_eq!(r.term_q, 20.0e3 * 18.0 * 1.2);
    assert_eq!(r.term_g, 0.5 * 18.0e3 * 2.0 * 15.0 * 0.9);
    assert_eq!(r.q_ult, r.term_c + r.term_q + r.term_g);
}

#[test]
fn groundwater_cases() {
    let gw = S.unit_weight_water.value();
    let buoyant = 20.0e3 - gw;
    let above = groundwater_bearing_correction(18.0e3, 20.0e3, 2.0, 1.5, 1.0).unwrap();
    assert!(rel_ok(above.surcharge, 18.0e3 * 1.0 + buoyant * 1.0, 1e-14));
    assert!(rel_ok(above.weight, buoyant, 1e-14));
    let between = groundwater_bearing_correction(18.0e3, 20.0e3, 2.0, 1.5, 2.75).unwrap();
    assert!(rel_ok(
        between.weight,
        buoyant + 0.5 * (18.0e3 - buoyant),
        1e-14
    ));
    assert_eq!(between.surcharge, 36.0e3);
    let deep = groundwater_bearing_correction(18.0e3, 20.0e3, 2.0, 1.5, 3.5).unwrap();
    assert_eq!((deep.surcharge, deep.weight), (36.0e3, 18.0e3));
    // The value is continuous at both limits.
    let a = groundwater_bearing_correction(18.0e3, 20.0e3, 2.0, 1.5, 2.0).unwrap();
    assert!(rel_ok(a.weight, buoyant, 1e-14));
    assert!(groundwater_bearing_correction(18.0e3, 5.0e3, 2.0, 1.5, 2.0).is_err());
    // The unit weight of water is a setting.
    let mut s = Settings::DEFAULT;
    s.set("unit_weight_water", Measured::exact(10.0e3)).unwrap();
    let c = groundwater_bearing_correction_with(&s, 18.0e3, 20.0e3, 2.0, 1.5, 1.0).unwrap();
    assert_eq!(c.weight, 10.0e3);
}

#[test]
fn effective_footing_and_factor_of_safety() {
    let f = effective_footing(2.0, 3.0, 0.25, 0.5).unwrap();
    assert_eq!((f.b, f.l), (1.5, 2.0));
    assert!(effective_footing(2.0, 3.0, 1.0, 0.0).is_err());
    assert_eq!(gross_factor_of_safety(600.0, 200.0).unwrap(), 3.0);
    assert!(net_factor_of_safety(600.0, 40.0, 50.0).is_err());
    let u = effective_footing_u(
        Measured::new(2.0, 0.1).unwrap(),
        Measured::exact(3.0),
        Measured::new(0.2, 0.05).unwrap(),
        Measured::exact(0.0),
    )
    .unwrap();
    assert!(rel_ok(
        u.0.std_dev,
        (0.1_f64 * 0.1 + 4.0 * 0.05 * 0.05).sqrt(),
        1e-14
    ));
    assert_eq!(u.1.std_dev, 0.0);
}

#[test]
fn errors_and_warnings() {
    assert_eq!(
        meyerhof_bearing_capacity(0.0, 1.0, 1.0, -1.0, 2.0, 0.0, 0.5, 0.0),
        Err(Error::OutOfRange { argument: "b" })
    );
    assert_eq!(
        meyerhof_bearing_capacity(0.0, 1.0, 1.0, 3.0, 2.0, 0.0, 0.5, 0.0),
        Err(Error::OutOfRange { argument: "l" })
    );
    assert_eq!(
        meyerhof_bearing_capacity(0.0, 1.0, 1.0, 1.0, 2.0, 0.0, 0.3, 0.4),
        Err(Error::OutOfRange { argument: "theta" })
    );
    assert!(meyerhof_bearing_capacity(0.0, 1.0, 1.0, 1.0, 2.0, 0.0, 1.6, 0.0).is_err());
    assert!(
        hansen_bearing_capacity(0.0, 1.0, 1.0, 1.0, 2.0, 0.0, 0.5, 1.0, 10.0, 0.0, 0.0, 0.0)
            .is_err()
    );
    assert!(
        hansen_bearing_capacity(1.0, 1.0, 1.0, 1.0, 2.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0)
            .is_err()
    );
    assert!(
        general_bearing_capacity(f64::NAN, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0).is_err()
    );
    assert!(
        terzaghi_bearing_capacity(0.0, 1.0, 1.0, 1.0, 0.5, TerzaghiShape::Continuous, false)
            .is_ok()
    );
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    // near_limit: phi plus 2 standard deviations passes pi/2 - no; c minus 2 sd below 0 - yes.
    let u = general_bearing_capacity_u(
        m(1.0, 0.8),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
    )
    .unwrap();
    assert_eq!(u.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(u.warning.unwrap().input, "c");
    // outside_calibration: Terzaghi above the 50 degrees of Table 5-2.
    let w = terzaghi_bearing_capacity_u(
        &S,
        m(0.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(55.0_f64.to_radians(), 0.0),
        TerzaghiShape::Continuous,
        false,
    )
    .unwrap();
    assert_eq!(w.warning.unwrap().kind, WarningKind::OutsideCalibration);
    // Bad standard deviation and bad correlation.
    assert!(matches!(
        meyerhof_bearing_capacity_propagate(
            &[1.0, 1.0, 1.0, 1.0, 2.0, 0.0, 0.3, 0.0],
            &[-1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            None
        ),
        Err(UncertainError::BadStdDev { input: "c" })
    ));
    let mut r = [[0.0; 2]; 2];
    r[0][0] = 1.0;
    r[1][1] = 1.0;
    r[0][1] = 2.0;
    r[1][0] = 2.0;
    assert!(matches!(
        gross_factor_of_safety_propagate(&[2.0, 1.0], &[0.1, 0.1], Some(&r)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

/// A generator with a fixed seed (xorshift) and Box-Muller.
struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.uniform().ln()).sqrt() * (2.0 * std::f64::consts::PI * self.uniform()).cos()
    }
}

#[test]
fn monte_carlo_with_a_fixed_seed_and_correlated_inputs() {
    // Meyerhof with phi and c correlated (0.6); small relative spread so that first order is a good model.
    let v = [5.0e3, 20.0e3, 18.0e3, 2.0, 3.0, 1.0, 0.5, 0.0];
    let sd = [0.5e3, 1.0e3, 0.5e3, 0.02, 0.0, 0.0, 0.02, 0.0];
    let mut r = [[0.0; 8]; 8];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[0][6] = 0.6;
    r[6][0] = 0.6;
    let p = meyerhof_bearing_capacity_propagate(&v, &sd, Some(&r)).unwrap();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 20000;
    let (mut s1, mut s2) = (0.0, 0.0);
    let l = 0.8_f64; // Cholesky of the 2 x 2 block: z6 = 0.6 z0 + 0.8 w
    for _ in 0..n {
        let z: Vec<f64> = (0..8).map(|_| rng.normal()).collect();
        let mut x = v;
        for i in 0..8 {
            let zi = if i == 6 { 0.6 * z[0] + l * z[6] } else { z[i] };
            x[i] = v[i] + sd[i] * zi;
        }
        let q = meyerhof_bearing_capacity(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7])
            .unwrap()
            .q_ult;
        s1 += q;
        s2 += q * q;
    }
    let mean = s1 / f64::from(n);
    let std = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!(
        rel_ok(std, p.output.std_dev, 0.05),
        "{std} vs {}",
        p.output.std_dev
    );
    assert!(rel_ok(mean, p.output.value, 0.02));
}
