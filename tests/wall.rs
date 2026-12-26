//! Tests of the module `wall`: reference values from `tools/oracle/wall.py` (tests/data/wall.tsv),
//! the numbers of the task, errors, warnings and a Monte Carlo check with a fixed seed.

#![expect(
    clippy::unreadable_literal,
    reason = "kept to keep the result bits and the C boundary as they are"
)]
#![expect(
    clippy::lossy_float_literal,
    
    = "kept to keep the result bits and the C boundary as they are"
)]
#![e(
    clippy::unreadable_literal,
    clippy::many_single_char_names,
    clippy::float_cmp,
    clippy::cast_precision_loss,
    clippy::similar_names,
    clippy::too_many_lines,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]

use ricemath_geotech::Error;
use ricemath_geotech::uncertain::{Measured, Propagated, UncertainError, WarningKind};
use ricemath_geotech::wall::*;
use std::fs;

fn nums(text: &str) -> Vec<f64> {
    text.split(';').map(|x| x.parse().unwrap()).collect()
}

fn near(got: f64, want: f64, tol: f64, what: &str) {
    assert!(
        (got - want).abs() <= tol * want.abs().max(1e-12),
        "{what}: {got} vs {want}"
    );
}

fn deg(x: f64) -> f64 {
    x.to_radians()
}

/// Compare the plain value, the value and the gradient of the `_propagate` form with a reference line.
fn check<const N: usize>(
    name: &str,
    x: &[f64],
    value: f64,
    grad: &[f64],
    plain: impl Fn(&[f64; N]) -> Result<f64, Error>,
    prop: impl Fn(&[f64; N], &[f64; N]) -> Result<Propagated<f64, N>, UncertainError>,
) {
    let x: [f64; N] = x.try_into().unwrap();
    let got = plain(&x).unwrap();
    near(got, value, 1e-9, name);
    let p = prop(&x, &[0.0; N]).unwrap();
    assert_eq!(p.output.value.to_bits(), got.to_bits(), "{name} bits");
    assert_eq!(p.output.std_dev, 0.0);
    let scale = grad.iter().fold(0.0_f64, |m, g| m.max(g.abs()));
    for i in 0..N {
        assert!(
            (p.gradient[i] - grad[i]).abs() <= 1e-9 * scale.max(1e-300),
            "{name} {x:?} d{i}: {} vs {}",
            p.gradient[i],
            grad[i]
        );
    }
}

fn lateral_output(s: &str) -> LateralOutput {
    match s {
        "top" => LateralOutput::TopPressure,
        "bottom" => LateralOutput::BottomPressure,
        "kept" => LateralOutput::ForceKept,
        "arm_kept" => LateralOutput::ArmKept,
        "cut" => LateralOutput::ForceCut,
        "arm_cut" => LateralOutput::ArmCut,
        _ => panic!("output {s}"),
    }
}

#[test]
fn reference_values_and_gradients() {
    let text = fs::read_to_string(format!(
        "{}/tests/data/wall.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for line in text.lines().skip(1) {
        let r: Vec<&str> = line.split('\t').collect();
        let (name, x, value, grad) = (r[0], nums(r[1]), r[2].parse::<f64>().unwrap(), nums(r[3]));
        *seen.entry(name.to_string()).or_default() += 1;
        if let Some(rest) = name.strip_prefix("lateral_") {
            let (out, mode) = rest.rsplit_once('_').unwrap();
            let (o, active) = (lateral_output(out), mode == "active");
            check::<5>(
                name,
                &x,
                value,
                &grad,
                |v| {
                    let f = rankine_lateral_force(v[0], v[1], v[2], v[3], v[4], active)?;
                    Ok(match o {
                        LateralOutput::TopPressure => f.top_pressure,
                        LateralOutput::BottomPressure => f.bottom_pressure,
                        LateralOutput::ForceKept => f.force_kept,
                        LateralOutput::ArmKept => f.arm_kept.unwrap(),
                        LateralOutput::ForceCut => f.force_cut,
                        _ => f.arm_cut.unwrap(),
                    })
                },
                |v, s| rankine_lateral_force_propagate(o, active, v, s, None),
            );
            continue;
        }
        match name {
            "rankine_ka" => check::<2>(
                name,
                &x,
                value,
                &grad,
                |v| rankine_ka(v[0], v[1]),
                |v, s| rankine_ka_propagate(v, s, None),
            ),
            "rankine_kp" => check::<2>(
                name,
                &x,
                value,
                &grad,
                |v| rankine_kp(v[0], v[1]),
                |v, s| rankine_kp_propagate(v, s, None),
            ),
            "rankine_tension_crack_depth" => check::<3>(
                name,
                &x,
                value,
                &grad,
                |v| rankine_tension_crack_depth(v[0], v[1], v[2]),
                |v, s| rankine_tension_crack_depth_propagate(v, s, None),
            ),
            "coulomb_ka" => check::<4>(
                name,
                &x,
                value,
                &grad,
                |v| coulomb_ka(v[0], v[1], v[2], v[3]),
                |v, s| coulomb_ka_propagate(v, s, None),
            ),
            "coulomb_kp" => check::<4>(
                name,
                &x,
                value,
                &grad,
                |v| coulomb_kp(v[0], v[1], v[2], v[3]),
                |v, s| coulomb_kp_propagate(v, s, None),
            ),
            "at_rest_coefficient" => check::<2>(
                name,
                &x,
                value,
                &grad,
                |v| at_rest_coefficient(v[0], v[1]),
                |v, s| at_rest_coefficient_propagate(v, s, None),
            ),
            "mononobe_okabe_ka" => check::<6>(
                name,
                &x,
                value,
                &grad,
                |v| mononobe_okabe_ka(v[0], v[1], v[2], v[3], v[4], v[5]),
                |v, s| mononobe_okabe_ka_propagate(v, s, None),
            ),
            "mononobe_okabe_kp" => check::<6>(
                name,
                &x,
                value,
                &grad,
                |v| mononobe_okabe_kp(v[0], v[1], v[2], v[3], v[4], v[5]),
                |v, s| mononobe_okabe_kp_propagate(v, s, None),
            ),
            "mononobe_okabe_force" => check::<8>(
                name,
                &x,
                value,
                &grad,
                |v| mononobe_okabe_force(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]),
                |v, s| mononobe_okabe_force_propagate(v, s, None),
            ),
            "overturning_safety_factor" => check::<2>(
                name,
                &x,
                value,
                &grad,
                |v| overturning_safety_factor(v[0], v[1]),
                |v, s| overturning_safety_factor_propagate(v, s, None),
            ),
            "sliding_safety_factor" => check::<6>(
                name,
                &x,
                value,
                &grad,
                |v| sliding_safety_factor(v[0], v[1], v[2], v[3], v[4], v[5]),
                |v, s| sliding_safety_factor_propagate(v, s, None),
            ),
            "eccentricity" => check::<4>(
                name,
                &x,
                value,
                &grad,
                |v| eccentricity(v[0], v[1], v[2], v[3]),
                |v, s| eccentricity_propagate(v, s, None),
            ),
            "base_pressure_max" => check::<3>(
                name,
                &x,
                value,
                &grad,
                |v| base_pressure_max(v[0], v[1], v[2]),
                |v, s| base_pressure_max_propagate(v, s, None),
            ),
            "base_pressure_min" => check::<3>(
                name,
                &x,
                value,
                &grad,
                |v| base_pressure_min(v[0], v[1], v[2]),
                |v, s| base_pressure_min_propagate(v, s, None),
            ),
            _ => panic!("no test for {name}"),
        }
    }
    assert!(
        seen.len() >= 25,
        "functions in the reference file: {}",
        seen.len()
    );
    assert!(seen.values().all(|&n| n >= 2) || seen.len() > 20);
}

#[test]
fn numbers_of_the_task() {
    let phi = deg(30.0);
    let k = rankine_coefficients(phi, 0.0).unwrap();
    near(k.ka, 1.0 / 3.0, 1e-12, "ka");
    near(k.kp, 3.0, 1e-12, "kp");
    near(
        rankine_ka(phi, deg(10.0)).unwrap(),
        0.349519833814,
        1e-11,
        "ka slope",
    );
    // The level case is continuous with the slope case.
    near(
        rankine_ka(phi, 1e-9).unwrap(),
        rankine_ka(phi, 0.0).unwrap(),
        1e-9,
        "continuity",
    );
    near(
        coulomb_ka(phi, deg(20.0), 0.0, 0.0).unwrap(),
        0.297313857205,
        1e-11,
        "coulomb",
    );
    near(
        coulomb_ka(phi, 0.0, 0.0, 0.0).unwrap(),
        1.0 / 3.0,
        1e-12,
        "coulomb delta 0",
    );
    near(
        mononobe_okabe_ka(phi, deg(20.0), 0.0, 0.0, 0.2, 0.0).unwrap(),
        0.453961994183,
        1e-11,
        "MO",
    );
    near(
        mononobe_okabe_ka(phi, deg(20.0), 0.0, 0.0, 0.0, 0.0).unwrap(),
        coulomb_ka(phi, deg(20.0), 0.0, 0.0).unwrap(),
        1e-13,
        "MO kh 0",
    );
    near(at_rest_coefficient(phi, 4.0).unwrap(), 1.0, 1e-12, "K0");
    let c = coulomb_coefficients(phi, deg(10.0), 0.0, 0.0).unwrap();
    assert!(c.ka < 0.33 && c.kp > 3.0);
}

#[test]
fn base_pressure_forms_agree_at_b_over_6() {
    let (v, b) = (150e3, 3.0);
    let e = b / 6.0;
    let below = base_pressure_max(v, b, e * (1.0 - 1e-12)).unwrap();
    let above = base_pressure_max(v, b, e * (1.0 + 1e-12)).unwrap();
    near(below, above, 1e-9, "seam");
    near(below, 2.0 * v / b, 1e-9, "value");
    assert_eq!(base_pressure_min(v, b, e * (1.0 + 1e-6)).unwrap(), 0.0);
}

#[test]
fn wall_stability_sums() {
    let forces = [
        WallForce {
            vertical: 200_000.0,
            horizontal: 0.0,
            arm_x: 1.5,
            arm_y: 0.0,
        },
        WallForce {
            vertical: 0.0,
            horizontal: 50_000.0,
            arm_x: 0.0,
            arm_y: 1.5,
        },
    ];
    let r = retaining_wall_stability(&forces, 3.0, deg(30.0), 0.0, 10_000.0).unwrap();
    near(r.resisting_moment, 300_000.0, 1e-12, "Mr");
    near(r.overturning_moment, 75_000.0, 1e-12, "Mo");
    near(r.overturning, 4.0, 1e-12, "FS ot");
    near(
        r.sliding,
        (200_000.0 * deg(30.0).tan() + 10_000.0) / 50_000.0,
        1e-12,
        "FS sl",
    );
    near(r.eccentricity, 1.5 - 225_000.0 / 200_000.0, 1e-12, "e");
    near(
        r.q_max,
        200_000.0 / 3.0 * (1.0 + 6.0 * r.eccentricity / 3.0),
        1e-12,
        "qmax",
    );
    // partial contact
    let forces = [
        WallForce {
            vertical: 100_000.0,
            horizontal: 0.0,
            arm_x: 1.5,
            arm_y: 0.0,
        },
        WallForce {
            vertical: 0.0,
            horizontal: 40_000.0,
            arm_x: 0.0,
            arm_y: 2.5,
        },
    ];
    let r = retaining_wall_stability(&forces, 3.0, deg(30.0), 0.0, 0.0).unwrap();
    assert!(r.eccentricity > 0.5 && r.q_min == 0.0);
    near(
        r.q_max,
        2.0 * 100_000.0 / (3.0 * (1.5 - r.eccentricity)),
        1e-12,
        "partial",
    );
}

#[test]
fn tension_zone_two_answers() {
    let f = rankine_lateral_force(1.0 / 3.0, 18_000.0, 5.0, 10_000.0, 0.0, true).unwrap();
    assert!(f.top_pressure < 0.0);
    let zc = rankine_tension_crack_depth(10_000.0, 18_000.0, 1.0 / 3.0).unwrap();
    let cut = 0.5 * f.bottom_pressure * (5.0 - zc);
    near(f.force_cut, cut, 1e-9, "cut");
    assert!(f.force_kept < f.force_cut);
    near(f.arm_cut.unwrap(), (5.0 - zc) / 3.0, 1e-9, "arm");
}

#[test]
fn errors() {
    let phi = deg(30.0);
    assert!(matches!(
        rankine_ka(phi, deg(31.0)),
        Err(Error::OutOfRange { argument: "beta" })
    ));
    assert!(rankine_ka(f64::NAN, 0.0).is_err());
    // phi - beta - psi < 0: no equilibrium
    assert!(matches!(
        mononobe_okabe_ka(phi, 0.0, 0.0, 0.0, 0.7, 0.0),
        Err(Error::OutOfRange {
            argument: "phi-beta-psi"
        })
    ));
    assert!(at_rest_coefficient(phi, 0.5).is_err());
    assert!(base_pressure_max(1.0, 3.0, 1.5).is_err());
    assert!(retaining_wall_stability(&[], 3.0, 0.5, 0.0, 0.0).is_err());
    assert!(rankine_tension_crack_depth(1.0, 0.0, 0.3).is_err());
}

#[test]
fn warnings_and_unavailable() {
    let phi = Measured::new(deg(30.0), deg(1.0)).unwrap();
    // beta near 0 (lower limit): near_limit
    let u = rankine_ka_u(phi, Measured::new(deg(0.5), deg(1.0)).unwrap()).unwrap();
    assert_eq!(u.warning.unwrap().kind, WarningKind::NearLimit);
    let u = rankine_ka_u(phi, Measured::exact(deg(10.0))).unwrap();
    assert!(u.warning.is_none() && u.std_dev > 0.0);
    // beta = phi: the derivative of the square root is not finite
    let r = rankine_ka_u(phi, Measured::exact(deg(30.0)));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let r = rankine_ka_propagate(&[deg(30.0), 0.1], &[f64::NAN, 0.0], None);
    assert!(matches!(r, Err(UncertainError::BadStdDev { input: "phi" })));
    assert!(Measured::new(1.0, -1.0).is_err());
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    let r = rankine_ka_propagate(&[deg(30.0), 0.1], &[0.01, 0.01], Some(&bad));
    assert!(matches!(r, Err(UncertainError::BadCorrelation { .. })));
}

/// A small generator with a fixed seed (xorshift) and the Box-Muller transform.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 1.0) / 9007199254740993.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }
}

#[test]
fn monte_carlo_matches_first_order() {
    let mut rng = Rng(0x2545F4914F6CDD1D);
    let (phi, delta, kh) = (deg(32.0), deg(16.0), 0.15);
    let (sp, sd, sk) = (deg(1.0), deg(1.0), 0.02);
    let got = mononobe_okabe_ka_u(
        Measured::new(phi, sp).unwrap(),
        Measured::new(delta, sd).unwrap(),
        Measured::exact(0.0),
        Measured::exact(0.0),
        Measured::new(kh, sk).unwrap(),
        Measured::exact(0.0),
    )
    .unwrap();
    let n = 20_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let k = mononobe_okabe_ka(
            phi + sp * rng.normal(),
            delta + sd * rng.normal(),
            0.0,
            0.0,
            kh + sk * rng.normal(),
            0.0,
        )
        .unwrap();
        s += k;
        s2 += k * k;
    }
    let mean = s / f64::from(n);
    let sd_mc = ((s2 / f64::from(n) - mean * mean).max(0.0)).sqrt();
    near(sd_mc, got.std_dev, 0.05, "std_dev");
    near(mean, got.value, 0.01, "mean");
}

#[test]
fn correlated_inputs_change_the_deviation() {
    let v = [deg(30.0), deg(10.0)];
    let s = [deg(1.0), deg(1.0)];
    let plain = rankine_ka_propagate(&v, &s, None).unwrap().output.std_dev;
    let r = [[1.0, 0.8], [0.8, 1.0]];
    let corr = rankine_ka_propagate(&v, &s, Some(&r)).unwrap();
    assert!((corr.output.std_dev - plain).abs() > 1e-6);
    let g = corr.gradient;
    let var = (g[0] * s[0]).powi(2) + (g[1] * s[1]).powi(2) + 2.0 * 0.8 * g[0] * g[1] * s[0] * s[1];
    near(corr.output.std_dev, var.sqrt(), 1e-12, "formula");
}
