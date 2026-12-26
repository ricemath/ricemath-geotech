//! Tests of the module `pile`: reference values from `tools/oracle/pile.py` (tests/data/pile.tsv), errors
//! and a Monte Carlo check with a fixed seed.

#![expect(
    clippy::unreadable_literal,
    clippy::float_cmp,
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]

use ricemath_geotech::Error;
use ricemath_geotech::pile::*;
use ricemath_geotech::uncertain::{Measured, Propagated, UncertainError};
use std::fs;

fn nums(text: &str) -> Vec<f64> {
    text.split(';').map(|x| x.parse().unwrap()).collect()
}

type Prop<const N: usize> = Result<Propagated<f64, N>, UncertainError>;

fn check<const N: usize>(
    name: &str,
    x: &[f64],
    value: f64,
    grad: &[f64],
    plain: impl Fn(&[f64; N]) -> Result<f64, Error>,
    prop: impl Fn(&[f64; N], &[f64; N]) -> Prop<N>,
) {
    let x: [f64; N] = x.try_into().unwrap();
    let got = plain(&x).unwrap();
    assert!(
        (got - value).abs() <= 1e-12 * value.abs().max(1e-12),
        "{name}: {got} vs {value}"
    );
    let p = prop(&x, &[0.0; N]).unwrap();
    assert_eq!(p.output.value.to_bits(), got.to_bits(), "{name} bits");
    let scale = grad.iter().fold(0.0_f64, |m, g| m.max(g.abs()));
    for i in 0..N {
        assert!(
            (p.gradient[i] - grad[i]).abs() <= 1e-9 * scale.max(1e-300),
            "{name} d{i}"
        );
    }
}

#[test]
fn reference_values_and_gradients() {
    let text = fs::read_to_string(format!(
        "{}/tests/data/pile.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut n = 0;
    for line in text.lines().skip(1) {
        let r: Vec<&str> = line.split('\t').collect();
        let (x, v, g) = (nums(r[1]), r[2].parse().unwrap(), nums(r[3]));
        match r[0] {
            "pile_alpha_side" => check::<4>(
                r[0],
                &x,
                v,
                &g,
                |a| pile_alpha_side(a[0], a[1], a[2], a[3]),
                |a, s| pile_alpha_side_propagate(a, s, None),
            ),
            "pile_beta" => check::<2>(
                r[0],
                &x,
                v,
                &g,
                |a| pile_beta(a[0], a[1]),
                |a, s| pile_beta_propagate(a, s, None),
            ),
            "pile_beta_side" => check::<4>(
                r[0],
                &x,
                v,
                &g,
                |a| pile_beta_side(a[0], a[1], a[2], a[3]),
                |a, s| pile_beta_side_propagate(a, s, None),
            ),
            "pile_tip" => check::<5>(
                r[0],
                &x,
                v,
                &g,
                |a| pile_tip(a[0], a[1], a[2], a[3], a[4]),
                |a, s| pile_tip_propagate(a, s, None),
            ),
            "pile_allowable_load" => check::<2>(
                r[0],
                &x,
                v,
                &g,
                |a| pile_allowable_load(a[0], a[1]),
                |a, s| pile_allowable_load_propagate(a, s, None),
            ),
            "pile_alpha_transition" => check::<4>(
                r[0],
                &x,
                v,
                &g,
                |a| pile_alpha_transition(a[0], a[1], a[2], a[3]),
                |a, s| pile_alpha_transition_propagate(a, s, None),
            ),
            "pile_block_capacity" => check::<5>(
                r[0],
                &x,
                v,
                &g,
                |a| pile_block_capacity(a[0], a[1], a[2], a[3], a[4]),
                |a, s| pile_block_capacity_propagate(a, s, None),
            ),
            "pile_group_capacity" => check::<4>(
                r[0],
                &x,
                v,
                &g,
                |a| pile_group_capacity(a[0], a[1], a[2], a[3]),
                |a, s| pile_group_capacity_propagate(a, s, None),
            ),
            other => panic!("{other}"),
        }
        n += 1;
    }
    assert_eq!(n, 16);
}

#[test]
fn sum_and_limits() {
    assert_eq!(pile_total_capacity(&[], 0.0).unwrap(), 0.0);
    assert_eq!(pile_total_capacity(&[1.0, 2.0, 3.0], 4.0).unwrap(), 10.0);
    assert!(matches!(
        pile_total_capacity(&[1.0, -2.0], 4.0),
        Err(Error::OutOfRange { argument: "side" })
    ));
    // alpha = 0.28 at su = Pa; the group is limited by the block, not by n eta R, when the block is smaller
    assert!((pile_alpha_transition(1.0, 1.0, 0.28, -0.44).unwrap() - 0.28).abs() < 1e-15);
    assert_eq!(pile_group_capacity(4.0, 1.0, 1.0, 3.0).unwrap(), 3.0);
}

#[test]
fn errors() {
    assert!(matches!(
        pile_alpha_side(-0.1, 1.0, 1.0, 1.0),
        Err(Error::OutOfRange { argument: "alpha" })
    ));
    assert!(matches!(
        pile_alpha_side(0.5, 1.0, 0.0, 1.0),
        Err(Error::OutOfRange { argument: "p" })
    ));
    assert!(matches!(
        pile_beta(1.0, 1.6),
        Err(Error::OutOfRange { argument: "delta" })
    ));
    assert!(matches!(
        pile_tip(0.0, 1.0, 9.0, 0.0, 0.0),
        Err(Error::OutOfRange { argument: "area" })
    ));
    assert!(matches!(
        pile_allowable_load(1.0, 0.0),
        Err(Error::OutOfRange { argument: "fs" })
    ));
    assert!(matches!(
        pile_group_capacity(0.5, 1.0, 1.0, 1.0),
        Err(Error::OutOfRange { argument: "n" })
    ));
    assert!(matches!(
        pile_group_capacity(4.0, 1.0, 1.2, 1.0),
        Err(Error::OutOfRange {
            argument: "efficiency"
        })
    ));
    assert!(matches!(
        pile_alpha_side(f64::NAN, 1.0, 1.0, 1.0),
        Err(Error::OutOfRange { .. })
    ));
}

#[test]
fn monte_carlo_with_fixed_seed() {
    // tip + side of a clay pile: Q = A Nc su + alpha su p L, with su and alpha uncertain
    let (area, nc, p, l) = (0.1, 9.0, 1.2, 10.0);
    let (su, sd_su, alpha, sd_alpha) = (50e3, 8e3, 0.6, 0.1);
    let total = |su: f64, alpha: f64| {
        pile_tip(area, su, nc, 0.0, 0.0).unwrap() + pile_alpha_side(alpha, su, p, l).unwrap()
    };
    let t = pile_tip_u(
        Measured::exact(area),
        Measured::new(su, sd_su).unwrap(),
        Measured::exact(nc),
        Measured::exact(0.0),
        Measured::exact(0.0),
    )
    .unwrap();
    let s = pile_alpha_side_u(
        Measured::new(alpha, sd_alpha).unwrap(),
        Measured::new(su, sd_su).unwrap(),
        Measured::exact(p),
        Measured::exact(l),
    )
    .unwrap();
    // su is shared: the gradient with respect to su adds; alpha is independent
    let d_su = area * nc + alpha * p * l;
    let d_alpha = su * p * l;
    let want = ((d_su * sd_su).powi(2) + (d_alpha * sd_alpha).powi(2)).sqrt();
    assert!(t.std_dev > 0.0 && s.std_dev > 0.0);
    let mut seed = 99_u64;
    let mut rnd = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((seed >> 11) as f64 + 0.5) / (1_u64 << 53) as f64
    };
    let (mut sum, mut sum2, n) = (0.0, 0.0, 20000);
    for _ in 0..n {
        let mut z = || (-2.0 * rnd().ln()).sqrt() * (2.0 * core::f64::consts::PI * rnd()).cos();
        let q = total(su + sd_su * z(), alpha + sd_alpha * z());
        sum += q;
        sum2 += q * q;
    }
    let mean = sum / f64::from(n);
    let sdv = (sum2 / f64::from(n) - mean * mean).sqrt();
    assert!((sdv - want).abs() < 0.05 * want, "{sdv} vs {want}");
}
