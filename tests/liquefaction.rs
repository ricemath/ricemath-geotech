//! Tests of the module `liquefaction`: reference values from `tools/oracle/liquefaction.py`
//! (tests/data/liquefaction.tsv), the number of the task, sets, settings, errors and a Monte Carlo check.

#![expect(
    clippy::unreadable_literal,
    clippy::float_cmp,
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]

use ricemath_geotech::Error;
use ricemath_geotech::liquefaction::*;
use ricemath_geotech::settings::{MsfSet, Settings, named_set_value};
use ricemath_geotech::uncertain::Measured;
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

fn grad_ok(got: &[f64], want: &[f64], what: &str) {
    let scale = want.iter().fold(0.0_f64, |m, g| m.max(g.abs()));
    for i in 0..want.len() {
        assert!(
            (got[i] - want[i]).abs() <= 1e-9 * scale,
            "{what} d{i}: {} vs {}",
            got[i],
            want[i]
        );
    }
}

#[test]
fn reference_values_and_gradients() {
    let text = fs::read_to_string(format!(
        "{}/tests/data/liquefaction.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut n = 0;
    for line in text.lines().skip(1) {
        let r: Vec<&str> = line.split('\t').collect();
        let (x, v, g) = (nums(r[1]), r[2].parse::<f64>().unwrap(), nums(r[3]));
        match r[0] {
            "cyclic_stress_ratio" => {
                let got = cyclic_stress_ratio(x[1], x[2], x[3], x[4]).unwrap();
                near(got, v, 1e-12, r[0]);
                let p =
                    cyclic_stress_ratio_propagate(&[x[0], x[1], x[2], x[3], x[4]], &[0.0; 5], None)
                        .unwrap();
                assert_eq!(p.output.value.to_bits(), got.to_bits());
                grad_ok(&p.gradient, &g, r[0]);
            }
            "magnitude_scaling_factor" => {
                let got = magnitude_scaling_factor(x[0], x[1]).unwrap();
                near(got, v, 1e-12, r[0]);
                let p = magnitude_scaling_factor_propagate(&[x[0], x[1]], &[0.0; 2], None).unwrap();
                assert_eq!(p.output.value.to_bits(), got.to_bits());
                grad_ok(&p.gradient, &g, r[0]);
            }
            "liquefaction_safety" => {
                let got = liquefaction_safety(x[0], x[1], x[2]).unwrap();
                near(got, v, 1e-12, r[0]);
                let p =
                    liquefaction_safety_propagate(&[x[0], x[1], x[2]], &[0.0; 3], None).unwrap();
                assert_eq!(p.output.value.to_bits(), got.to_bits());
                grad_ok(&p.gradient, &g, r[0]);
            }
            other => panic!("{other}"),
        }
        n += 1;
    }
    assert_eq!(n, 8);
}

#[test]
fn number_of_the_task_and_sets() {
    assert_eq!(magnitude_scaling_factor(7.5, -2.56).unwrap(), 1.0);
    near(
        magnitude_scaling_factor(6.0, -2.56).unwrap(),
        1.7704743258,
        1e-10,
        "task",
    );
    let lo = magnitude_scaling_factor_set(6.0, &MsfSet::NCEER_LOWER).unwrap();
    assert_eq!(lo, magnitude_scaling_factor(6.0, -2.56).unwrap());
    // the upper set holds for M at or below 7.5 only; the lower set has no such limit
    assert!(magnitude_scaling_factor_set(7.5, &MsfSet::NCEER_UPPER).is_ok());
    assert!(matches!(
        magnitude_scaling_factor_set(8.0, &MsfSet::NCEER_UPPER),
        Err(Error::OutOfRange { argument: "m" })
    ));
    assert!(magnitude_scaling_factor_set(8.0, &MsfSet::NCEER_LOWER).is_ok());
    // the sets equal the rows of spec/calibrations/shipped.tsv
    for s in [MsfSet::NCEER_LOWER, MsfSet::NCEER_UPPER] {
        assert_eq!(named_set_value(s.key, "n").unwrap().value(), s.n);
        assert_eq!(MsfSet::by_key(s.key), Some(s));
    }
}

#[test]
fn setting_equivalent_stress_fraction() {
    assert_eq!(
        Settings::DEFAULT
            .get("equivalent_stress_fraction")
            .unwrap()
            .value(),
        0.65
    );
    let mut s = Settings::DEFAULT;
    s.set("equivalent_stress_fraction", Measured::exact(0.5))
        .unwrap();
    let a = cyclic_stress_ratio_with(&s, 0.2, 100e3, 60e3, 0.95).unwrap();
    let b = cyclic_stress_ratio(0.2, 100e3, 60e3, 0.95).unwrap();
    near(a / b, 0.5 / 0.65, 1e-14, "ratio");
    assert!(
        s.set("equivalent_stress_fraction", Measured::exact(0.0))
            .is_err()
    );
    assert!(
        s.set("equivalent_stress_fraction", Measured::exact(1.1))
            .is_err()
    );
}

#[test]
fn errors() {
    assert!(matches!(
        cyclic_stress_ratio(0.2, 100e3, 0.0, 0.9),
        Err(Error::OutOfRange {
            argument: "sigma_v_eff"
        })
    ));
    assert!(matches!(
        cyclic_stress_ratio(0.2, 100e3, 60e3, 1.2),
        Err(Error::OutOfRange { argument: "r_d" })
    ));
    assert!(matches!(
        magnitude_scaling_factor(0.0, -2.56),
        Err(Error::OutOfRange { argument: "m" })
    ));
    assert!(matches!(
        liquefaction_safety(0.2, 1.0, 0.0),
        Err(Error::OutOfRange { argument: "csr" })
    ));
}

#[test]
fn monte_carlo_with_fixed_seed() {
    let (a, sv, se, rd) = (0.25, 120e3, 70e3, 0.7);
    let sd = [0.03, 0.0, 5e3, 0.04];
    let u = cyclic_stress_ratio_u(
        Measured::new(a, sd[0]).unwrap(),
        Measured::exact(sv),
        Measured::new(se, sd[2]).unwrap(),
        Measured::new(rd, sd[3]).unwrap(),
    )
    .unwrap();
    let mut s = 12345_u64;
    let mut rnd = || {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((s >> 11) as f64 + 0.5) / (1_u64 << 53) as f64
    };
    let (mut sum, mut sum2, n) = (0.0, 0.0, 40000);
    for _ in 0..n {
        let mut z = || (-2.0 * rnd().ln()).sqrt() * (2.0 * core::f64::consts::PI * rnd()).cos();
        let f =
            cyclic_stress_ratio(a + sd[0] * z(), sv, se + sd[2] * z(), rd + sd[3] * z()).unwrap();
        sum += f;
        sum2 += f * f;
    }
    let mean = sum / f64::from(n);
    let sdv = (sum2 / f64::from(n) - mean * mean).sqrt();
    assert!(
        (sdv - u.std_dev).abs() < 0.05 * u.std_dev,
        "{sdv} vs {}",
        u.std_dev
    );
}
