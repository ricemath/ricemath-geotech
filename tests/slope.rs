//! Tests of the module `slope`: reference values from `tools/oracle/slope.py` (tests/data/slope.tsv),
//! the number of the task, errors and a Monte Carlo check with a fixed seed.

#![expect(
    clippy::unreadable_literal,
    clippy::float_cmp,
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]

use ricemath_geotech::Error;
use ricemath_geotech::slope::*;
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

fn check<const N: usize>(
    name: &str,
    x: &[f64],
    value: f64,
    grad: &[f64],
    plain: impl Fn(&[f64; N]) -> Result<f64, Error>,
    prop: impl Fn(
        &[f64; N],
        &[f64; N],
    ) -> Result<
        ricemath_geotech::uncertain::Propagated<f64, N>,
        ricemath_geotech::uncertain::UncertainError,
    >,
) {
    let x: [f64; N] = x.try_into().unwrap();
    let got = plain(&x).unwrap();
    near(got, value, 1e-9, name);
    let p = prop(&x, &[0.0; N]).unwrap();
    assert_eq!(p.output.value.to_bits(), got.to_bits(), "{name} bits");
    let scale = grad.iter().fold(0.0_f64, |m, g| m.max(g.abs()));
    for i in 0..N {
        assert!(
            (p.gradient[i] - grad[i]).abs() <= 1e-9 * scale.max(1e-300),
            "{name} d{i}: {} vs {}",
            p.gradient[i],
            grad[i]
        );
    }
}

#[test]
fn reference_values_and_gradients() {
    let text = fs::read_to_string(format!(
        "{}/tests/data/slope.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut n = 0;
    for line in text.lines().skip(1) {
        let r: Vec<&str> = line.split('\t').collect();
        let (x, v, g) = (nums(r[1]), r[2].parse().unwrap(), nums(r[3]));
        match r[0] {
            "infinite_slope_safety" => check::<5>(
                r[0],
                &x,
                v,
                &g,
                |a| infinite_slope_safety(a[0], a[1], a[2], a[3], a[4]),
                |a, s| infinite_slope_safety_propagate(a, s, None),
            ),
            "infinite_slope_safety_water" => check::<8>(
                r[0],
                &x,
                v,
                &g,
                |a| infinite_slope_safety_water(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]),
                |a, s| infinite_slope_safety_water_propagate(a, s, None),
            ),
            other => panic!("{other}"),
        }
        n += 1;
    }
    assert_eq!(n, 7);
}

#[test]
fn number_of_the_task_and_limits() {
    let (b, p) = (20.0_f64.to_radians(), 30.0_f64.to_radians());
    near(
        infinite_slope_safety(b, 5.0, 18e3, 5e3, p).unwrap(),
        1.7591150307,
        1e-10,
        "task",
    );
    // m = 0 is the dry case
    let dry = infinite_slope_safety(b, 5.0, 18e3, 5e3, p).unwrap();
    let wet0 = infinite_slope_safety_water(b, 5.0, 18e3, 20e3, 9810.0, 5e3, p, 0.0).unwrap();
    near(wet0, dry, 1e-12, "m=0");
    // m = 1 is the seepage case
    let w1 = infinite_slope_safety_water(b, 5.0, 18e3, 20e3, 9810.0, 5e3, p, 1.0).unwrap();
    let want =
        5e3 / (20e3 * 5.0 * b.cos().powi(2) * b.tan()) + (10190.0 / 20e3) * p.tan() / b.tan();
    near(w1, want, 1e-12, "m=1");
}

#[test]
fn errors() {
    let p = 0.5;
    assert!(matches!(
        infinite_slope_safety(0.0, 5.0, 18e3, 0.0, p),
        Err(Error::OutOfRange { argument: "beta" })
    ));
    assert!(matches!(
        infinite_slope_safety(0.3, -1.0, 18e3, 0.0, p),
        Err(Error::OutOfRange { argument: "h" })
    ));
    assert!(matches!(
        infinite_slope_safety_water(0.3, 5.0, 18e3, 20e3, 9810.0, 0.0, p, 1.5),
        Err(Error::OutOfRange { argument: "m" })
    ));
}

#[test]
fn monte_carlo_with_fixed_seed() {
    let (b, h, g, c, p) = (20.0_f64.to_radians(), 5.0, 18e3, 5e3, 30.0_f64.to_radians());
    let sd = [0.02, 0.0, 0.0, 1e3, 0.03];
    let u = infinite_slope_safety_u(
        Measured::new(b, sd[0]).unwrap(),
        Measured::exact(h),
        Measured::exact(g),
        Measured::new(c, sd[3]).unwrap(),
        Measured::new(p, sd[4]).unwrap(),
    )
    .unwrap();
    let mut s = 12345_u64;
    let mut rnd = || {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((s >> 11) as f64 + 0.5) / (1_u64 << 53) as f64
    };
    let (mut sum, mut sum2, n) = (0.0, 0.0, 20000);
    for _ in 0..n {
        let mut z = || (-2.0 * rnd().ln()).sqrt() * (2.0 * core::f64::consts::PI * rnd()).cos();
        let f =
            infinite_slope_safety(b + sd[0] * z(), h, g, c + sd[3] * z(), p + sd[4] * z()).unwrap();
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
