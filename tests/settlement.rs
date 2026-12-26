//! Tests of the module `settlement`: reference values and derivatives from `tools/oracle/settlement.py`
//! (tests/data/settlement.tsv), the numbers of the task, errors, warnings and a Monte Carlo check with a
//! fixed seed.

#![expect(
    clippy::std_instead_of_core,
    reason = "kept to keep the result bits and the C boundary as they are"
)]
#![expect(
    clippy::unreadable_literal,
    clippy::cast_precision_loss,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]

use ricemath_geotech::Error;
use ricemath_geotech::settlement::*;
use ricemath_geotech::uncertain::{Measured, Propagated, UncertainError, WarningKind};
use std::fs;

fn rel_ok(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol * want.abs().max(1e-300) || (got == 0.0 && want == 0.0)
}

fn nums(text: &str) -> Vec<f64> {
    text.split(';').map(|x| x.parse().unwrap()).collect()
}

fn data() -> Vec<Vec<String>> {
    let text = fs::read_to_string(format!(
        "{}/tests/data/settlement.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    text.lines()
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

/// Compare the plain value, and the value and the gradient of the `_propagate` form, with each line.
fn check<const N: usize>(
    name: &str,
    vtol: f64,
    gtol: f64,
    plain: impl Fn(&[f64; N]) -> Result<f64, Error>,
    prop: impl Fn(
        &[f64; N],
        &[f64; N],
        Option<&[[f64; N]; N]>,
    ) -> Result<Propagated<f64, N>, UncertainError>,
) {
    let rows = data();
    let mut count = 0;
    for r in rows.iter().filter(|r| r[0] == name) {
        let x: [f64; N] = nums(&r[1]).try_into().unwrap();
        let (value, grad) = (r[2].parse::<f64>().unwrap(), nums(&r[3]));
        let got = plain(&x).unwrap();
        assert!(rel_ok(got, value, vtol), "{name} {x:?}: {got} vs {value}");
        let p = prop(&x, &[0.0; N], None).unwrap();
        assert_eq!(p.output.value.to_bits(), got.to_bits(), "{name} bits");
        assert_eq!(p.output.std_dev, 0.0);
        for i in 0..N {
            assert!(
                rel_ok(p.gradient[i], grad[i], gtol) || (p.gradient[i] - grad[i]).abs() < 1e-13,
                "{name} {x:?} d{i}: {} vs {}",
                p.gradient[i],
                grad[i]
            );
        }
        count += 1;
    }
    assert!(count >= 2, "{name}: {count} lines");
}

#[test]
fn point_and_line_against_the_oracle() {
    check(
        "point_load_stress",
        1e-12,
        1e-9,
        |x| point_load_stress(x[0], x[1], x[2]),
        point_load_stress_propagate,
    );
    check(
        "line_load_stress",
        1e-12,
        1e-9,
        |x| line_load_stress(x[0], x[1], x[2]),
        line_load_stress_propagate,
    );
    check(
        "strip_load_stress",
        1e-12,
        1e-9,
        |x| strip_load_stress(x[0], x[1], x[2], x[3]),
        strip_load_stress_propagate,
    );
}

#[test]
fn circle_against_the_oracle() {
    check(
        "circular_load_stress",
        1e-12,
        1e-9,
        |x| circular_load_stress(x[0], x[1], x[2]),
        circular_load_stress_propagate,
    );
    check(
        "circular_load_stress_at",
        1e-9,
        1e-7,
        |x| circular_load_stress_at(x[0], x[1], x[2], x[3]),
        circular_load_stress_at_propagate,
    );
}

#[test]
fn circle_error_is_small_against_q() {
    for r in data().iter().filter(|r| r[0] == "circular_load_stress_at") {
        let x = nums(&r[1]);
        let want: f64 = r[2].parse().unwrap();
        let got = circular_load_stress_at(x[0], x[1], x[2], x[3]).unwrap();
        assert!((got - want).abs() < 1e-11 * x[0], "{x:?}: {got} vs {want}");
    }
}

#[test]
fn rectangles_against_the_oracle() {
    check(
        "rectangular_corner_stress",
        1e-12,
        1e-9,
        |x| rectangular_corner_stress(x[0], x[1], x[2], x[3]),
        rectangular_corner_stress_propagate,
    );
    check(
        "rectangular_load_stress",
        1e-11,
        1e-8,
        |x| rectangular_load_stress(x[0], x[1], x[2], x[3], x[4], x[5]),
        rectangular_load_stress_propagate,
    );
}

#[test]
fn consolidation_against_the_oracle() {
    check(
        "primary_consolidation_settlement",
        1e-12,
        1e-9,
        |x| primary_consolidation_settlement(x[0], x[1], x[2], x[3], x[4], x[5], x[6]),
        primary_consolidation_settlement_propagate,
    );
    check(
        "consolidation_time_factor",
        1e-12,
        1e-9,
        |x| consolidation_time_factor(x[0], x[1], x[2]),
        consolidation_time_factor_propagate,
    );
    check(
        "degree_of_consolidation",
        1e-13,
        1e-9,
        |x| degree_of_consolidation(x[0]),
        degree_of_consolidation_propagate,
    );
    check(
        "time_factor_from_degree",
        1e-12,
        1e-9,
        |x| time_factor_from_degree(x[0]),
        time_factor_from_degree_propagate,
    );
    check(
        "degree_of_consolidation_at_depth",
        1e-11,
        1e-9,
        |x| degree_of_consolidation_at_depth(x[0], x[1]),
        degree_of_consolidation_at_depth_propagate,
    );
    check(
        "degree_of_consolidation_hand",
        1e-12,
        1e-9,
        |x| degree_of_consolidation_hand(x[0]),
        degree_of_consolidation_hand_propagate,
    );
}

#[test]
fn settlement_against_the_oracle() {
    check(
        "immediate_elastic_settlement",
        1e-12,
        1e-9,
        |x| immediate_elastic_settlement(x[0], x[1], x[2], x[3], x[4]),
        immediate_elastic_settlement_propagate,
    );
    check(
        "corner_influence_factor",
        1e-12,
        1e-9,
        |x| corner_influence_factor(x[0]),
        corner_influence_factor_propagate,
    );
    check(
        "secondary_compression_settlement",
        1e-12,
        1e-9,
        |x| secondary_compression_settlement(x[0], x[1], x[2], x[3], x[4]),
        secondary_compression_settlement_propagate,
    );
}

#[test]
fn numbers_of_the_task() {
    let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-11, "{a} vs {b}");
    close(
        rectangular_corner_stress(1.0, 1.0, 1.0, 1.0).unwrap(),
        0.17522148257,
    );
    close(
        rectangular_corner_stress(1.0, 3.0, 3.0, 1.0).unwrap(),
        0.243939619959,
    );
    close(circular_load_stress(1.0, 1.0, 1.0).unwrap(), 0.646446609407);
    close(degree_of_consolidation(0.197).unwrap(), 0.500338122825);
    close(degree_of_consolidation(0.848).unwrap(), 0.899978924188);
    close(corner_influence_factor(1.0).unwrap(), 0.561099852339);
    close(centre_influence_factor(1.0).unwrap(), 2.0 * 0.561099852339);
    close(
        primary_consolidation_settlement(4.0, 0.8, 0.3, 0.05, 100e3, 100e3, 150e3).unwrap(),
        0.102858186523,
    );
}

#[test]
fn influence_is_below_one_quarter_and_atan2_is_used() {
    for m in [0.1, 1.0, 3.0, 10.0, 100.0, 1e4] {
        let i = rectangular_corner_stress(1.0, m, m, 1.0).unwrap();
        assert!(i < 0.25, "{m}: {i}");
    }
    assert!(rectangular_corner_stress(1.0, 1e4, 1e4, 1.0).unwrap() > 0.2499);
}

#[test]
fn circle_form_with_r_zero_is_the_centre_form() {
    for (z, a) in [(1.0, 1.0), (0.3, 2.0), (5.0, 0.5)] {
        let c = circular_load_stress(7.0, z, a).unwrap();
        let at = circular_load_stress_at(7.0, z, 0.0, a).unwrap();
        assert!((c - at).abs() < 1e-12 * c.abs(), "{z} {a}");
    }
}

#[test]
fn four_rectangles_with_a_shared_corner_give_the_sum() {
    let (z, q) = (1.7, 90e3);
    let whole = rectangular_load_stress(q, 5.0, 8.0, 2.0, 3.0, z).unwrap();
    let parts = rectangular_corner_stress(q, 2.0, 3.0, z).unwrap()
        + rectangular_corner_stress(q, 3.0, 3.0, z).unwrap()
        + rectangular_corner_stress(q, 2.0, 5.0, z).unwrap()
        + rectangular_corner_stress(q, 3.0, 5.0, z).unwrap();
    assert!((whole - parts).abs() < 1e-9 * whole);
}

#[test]
fn degree_forms_agree_at_the_switch_and_invert() {
    let lo = degree_of_consolidation(0.2 * (1.0 - 1e-15)).unwrap();
    let hi = degree_of_consolidation(0.2).unwrap();
    assert!((lo - hi).abs() < 1e-14);
    for t in [1e-6, 0.01, 0.197, 0.848, 2.0] {
        let u = degree_of_consolidation(t).unwrap();
        let back = time_factor_from_degree(u).unwrap();
        assert!((back - t).abs() < 1e-9 * t, "{t} {back}");
    }
    assert_eq!(degree_of_consolidation(0.0).unwrap(), 0.0);
    assert_eq!(degree_of_consolidation(100.0).unwrap(), 1.0);
}

#[test]
fn hand_form_error_is_the_measured_value() {
    let want: f64 = data().iter().find(|r| r[0] == "hand_error").unwrap()[2]
        .parse()
        .unwrap();
    let mut worst = 0.0_f64;
    for i in 1..4000 {
        let t = f64::from(i) / 1000.0;
        worst = worst.max(
            (degree_of_consolidation_hand(t).unwrap() - degree_of_consolidation(t).unwrap()).abs(),
        );
    }
    assert!(worst <= want * 1.0001 + 1e-12, "{worst} vs {want}");
    assert!(worst < 0.01, "{worst}");
}

#[test]
fn ring_integral_accuracy_near_the_edge() {
    // continuity across r = a and a sum rule: the stress at the edge is about half of the centre value
    // for a small depth
    let below = circular_load_stress_at(1.0, 0.02, 0.9999, 1.0).unwrap();
    let on = circular_load_stress_at(1.0, 0.02, 1.0, 1.0).unwrap();
    let above = circular_load_stress_at(1.0, 0.02, 1.0001, 1.0).unwrap();
    assert!(below > on && on > above, "{below} {on} {above}");
    assert!((on - 0.5).abs() < 0.01);
}

#[test]
fn errors() {
    let oor = |a: &'static str| Err(Error::OutOfRange { argument: a });
    assert_eq!(point_load_stress(1.0, 1.0, 0.0), oor("z"));
    assert_eq!(point_load_stress(1.0, -1.0, 1.0), oor("r"));
    assert_eq!(line_load_stress(1.0, f64::NAN, 1.0), oor("x"));
    assert_eq!(strip_load_stress(1.0, 0.0, 1.0, 0.0), oor("b"));
    assert_eq!(circular_load_stress_at(1.0, 1.0, 1.0, 0.0), oor("a"));
    assert_eq!(rectangular_corner_stress(1.0, 0.0, 1.0, 1.0), oor("b"));
    assert_eq!(
        rectangular_load_stress(1.0, 1.0, 1.0, 0.0, 0.0, -1.0),
        oor("z")
    );
    assert_eq!(
        primary_consolidation_settlement(4.0, 0.8, 0.3, 0.05, 100e3, 10e3, 90e3),
        oor("pc")
    );
    assert_eq!(consolidation_time_factor(1.0, 1.0, 0.0), oor("h_dr"));
    assert_eq!(degree_of_consolidation(-0.1), oor("tv"));
    assert_eq!(time_factor_from_degree(1.0), oor("u"));
    assert_eq!(degree_of_consolidation_at_depth(2.5, 0.1), oor("z_over_h"));
    assert_eq!(
        immediate_elastic_settlement(1.0, 1.0, 1.0, 0.6, 1.0),
        oor("nu")
    );
    assert_eq!(corner_influence_factor(0.0), oor("l_over_b"));
    assert_eq!(
        secondary_compression_settlement(0.02, 1.0, 4.0, 10.0, 5.0),
        oor("t2")
    );
}

#[test]
fn warnings_and_unavailable() {
    let m = |v, s| Measured::new(v, s).unwrap();
    // near the limit of z
    let u = point_load_stress_u(m(1000.0, 0.0), m(0.5, 0.0), m(1.0, 0.6)).unwrap();
    assert_eq!(u.warning.unwrap().kind, WarningKind::NearLimit);
    // preconsolidation seam: the value is continuous, the larger standard deviation is used
    let near = primary_consolidation_settlement_u(
        m(4.0, 0.0),
        m(0.8, 0.0),
        m(0.3, 0.0),
        m(0.05, 0.0),
        m(100e3, 0.0),
        m(50e3, 2e3),
        m(150e3, 0.0),
    )
    .unwrap();
    assert_eq!(near.warning.unwrap().input, "d_sigma");
    let cc_slope = 4.0 / 1.8 * 0.3 / (150e3 * std::f64::consts::LN_10) * 2e3;
    assert!((near.std_dev - cc_slope).abs() < 1e-12);
    let far = primary_consolidation_settlement_u(
        m(4.0, 0.0),
        m(0.8, 0.0),
        m(0.3, 0.0),
        m(0.05, 0.0),
        m(100e3, 0.0),
        m(20e3, 2e3),
        m(150e3, 0.0),
    )
    .unwrap();
    assert!(far.warning.is_none());
    // the hand form has a step at its seam: Unavailable inside two standard deviations
    let t = 0.36 * std::f64::consts::FRAC_PI_4;
    let e = degree_of_consolidation_hand_u(m(t, 0.001)).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    assert!(degree_of_consolidation_hand_u(m(t, 0.0)).is_ok());
    // the slope at tv = 0 is not finite
    assert!(matches!(
        degree_of_consolidation_u(m(0.0, 0.1)).unwrap_err(),
        UncertainError::Unavailable(_)
    ));
    assert!(matches!(
        degree_of_consolidation_propagate(&[0.3], &[-1.0], None).unwrap_err(),
        UncertainError::BadStdDev { input: "tv" }
    ));
    assert!(matches!(
        consolidation_time_factor_propagate(
            &[1.0, 1.0, 1.0],
            &[0.1; 3],
            Some(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 2.0]])
        )
        .unwrap_err(),
        UncertainError::BadCorrelation { .. }
    ));
}

/// A small generator with a fixed seed (splitmix64) and normal numbers (Box-Muller through the std library).
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.next().max(1e-300), self.next());
        (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }
}

fn mc_sd(n: usize, f: impl Fn(&mut Rng) -> f64) -> f64 {
    let mut rng = Rng(12345);
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let v = f(&mut rng);
        s += v;
        s2 += v * v;
    }
    let mean = s / n as f64;
    (s2 / n as f64 - mean * mean).sqrt()
}

#[test]
fn monte_carlo_with_a_fixed_seed() {
    // rectangular corner stress, independent inputs
    let (q, b, l, z) = (100e3, 2.0, 3.0, 1.5);
    let sd = [5e3, 0.05, 0.05, 0.05];
    let lin = rectangular_corner_stress_propagate(&[q, b, l, z], &sd, None)
        .unwrap()
        .output
        .std_dev;
    let mc = mc_sd(40_000, |r| {
        rectangular_corner_stress(
            q + sd[0] * r.normal(),
            b + sd[1] * r.normal(),
            l + sd[2] * r.normal(),
            z + sd[3] * r.normal(),
        )
        .unwrap()
    });
    assert!((mc - lin).abs() < 0.03 * lin, "{mc} vs {lin}");
    // secondary compression with correlated t1 and t2 (correlation 0.8)
    let corr = [
        [1.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 1.0, 0.8],
        [0.0, 0.0, 0.0, 0.8, 1.0],
    ];
    let (vals, sds) = (
        [0.02, 1.0, 4.0, 10.0, 1000.0],
        [0.002, 0.0, 0.0, 1.0, 100.0],
    );
    let lin = secondary_compression_settlement_propagate(&vals, &sds, Some(&corr))
        .unwrap()
        .output
        .std_dev;
    let mc = mc_sd(40_000, |r| {
        let (g1, g2) = (r.normal(), r.normal());
        let (e1, e2) = (g1, 0.8 * g1 + 0.6 * g2);
        secondary_compression_settlement(
            vals[0] + sds[0] * r.normal(),
            vals[1],
            vals[2],
            vals[3] + sds[3] * e1,
            vals[4] + sds[4] * e2,
        )
        .unwrap()
    });
    assert!((mc - lin).abs() < 0.03 * lin, "{mc} vs {lin}");
    // degree of consolidation
    let lin = degree_of_consolidation_propagate(&[0.3], &[0.03], None)
        .unwrap()
        .output
        .std_dev;
    let mc = mc_sd(40_000, |r| {
        degree_of_consolidation(0.3 + 0.03 * r.normal()).unwrap()
    });
    assert!((mc - lin).abs() < 0.03 * lin, "{mc} vs {lin}");
}
