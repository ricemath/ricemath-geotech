//! Tests of the method of slices in the module `slope`: reference values and gradients from
//! `tools/oracle/slices.py` (tests/data/slices.tsv), the one-slice limit, errors, and a Monte Carlo check
//! with a fixed seed.

#![expect(
    clippy::unreadable_literal,
    clippy::float_cmp,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::many_single_char_names,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]

use ricemath_geotech::Error;
use ricemath_geotech::slope::*;
use std::fs;

fn nums(text: &str) -> Vec<f64> {
    text.split(';').map(|x| x.parse().unwrap()).collect()
}

fn to_slices(v: &[f64]) -> Vec<Slice> {
    v.chunks(6)
        .map(|c| Slice {
            weight: c[0],
            width: c[1],
            alpha: c[2],
            u: c[3],
            c: c[4],
            phi: c[5],
        })
        .collect()
}

fn flat(s: &[Slice]) -> Vec<f64> {
    s.iter()
        .flat_map(|s| [s.weight, s.width, s.alpha, s.u, s.c, s.phi])
        .collect()
}

fn near(got: f64, want: f64, tol: f64, what: &str) {
    assert!(
        (got - want).abs() <= tol * want.abs().max(1e-12),
        "{what}: {got} vs {want}"
    );
}

#[test]
fn reference_values_and_gradients() {
    let text = fs::read_to_string(format!(
        "{}/tests/data/slices.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut n = 0;
    for line in text.lines().skip(1) {
        let r: Vec<&str> = line.split('\t').collect();
        let (x, v): (Vec<f64>, f64) = (nums(r[1]), r[2].parse().unwrap());
        let (value, grad) = match r[0] {
            "fellenius_slices" | "bishop_simplified_slices" => {
                let s = to_slices(&x);
                let zero = vec![Slice::default(); s.len()];
                let mut g = vec![Slice::default(); s.len()];
                let u = if r[0] == "fellenius_slices" {
                    near(fellenius_slices(&s).unwrap(), v, 1e-9, r[0]);
                    fellenius_slices_propagate(&s, &zero, &mut g).unwrap()
                } else {
                    let o = bishop_simplified_slices(&s, 100, 1e-13).unwrap();
                    assert!(o.converged);
                    near(o.factor, v, 1e-9, r[0]);
                    bishop_simplified_slices_propagate(&s, &zero, 100, 1e-13, &mut g).unwrap()
                };
                (u.value, Some(flat(&g)))
            }
            name @ ("circle_fellenius" | "circle_bishop") => {
                let mut s = vec![Slice::default(); x[11] as usize];
                circle_slices(
                    x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9], x[10], &mut s,
                )
                .unwrap();
                let f = if name == "circle_fellenius" {
                    fellenius_slices(&s).unwrap()
                } else {
                    bishop_simplified_slices(&s, 100, 1e-13).unwrap().factor
                };
                (f, None)
            }
            other => panic!("{other}"),
        };
        near(value, v, 1e-9, r[0]);
        if let Some(g) = grad {
            let want = nums(r[3]);
            let scale = want.iter().fold(0.0_f64, |m, g| m.max(g.abs()));
            for i in 0..want.len() {
                assert!(
                    (g[i] - want[i]).abs() <= 1e-8 * scale,
                    "{} d{i}: {} vs {}",
                    r[0],
                    g[i],
                    want[i]
                );
            }
        }
        n += 1;
    }
    assert_eq!(n, 8);
}

#[test]
fn one_slice_gives_tan_phi_over_tan_alpha() {
    let s = Slice {
        weight: 100.0,
        width: 1.0,
        alpha: 0.4,
        u: 0.0,
        c: 0.0,
        phi: 0.5,
    };
    let want = 0.5_f64.tan() / 0.4_f64.tan();
    near(fellenius_slices(&[s]).unwrap(), want, 1e-14, "fellenius");
    let o = bishop_simplified_slices(&[s], 100, 1e-14).unwrap();
    near(o.factor, want, 1e-12, "bishop");
    assert!(!o.low_m_a);
}

#[test]
fn low_m_a_flag_and_no_convergence() {
    // a steep base that rises against the slide gives m_a below 0.2
    let s = [
        Slice {
            weight: 100.0,
            width: 1.0,
            alpha: -1.3,
            u: 0.0,
            c: 0.0,
            phi: 0.2,
        },
        Slice {
            weight: 1000.0,
            width: 1.0,
            alpha: 0.5,
            u: 0.0,
            c: 0.0,
            phi: 0.2,
        },
    ];
    let o = bishop_simplified_slices(&s, 200, 1e-12).unwrap();
    assert!(o.low_m_a);
    let o = bishop_simplified_slices(&s, 1, 1e-300).unwrap();
    assert!(!o.converged);
    assert_eq!(o.iterations, 1);
}

#[test]
fn errors() {
    let ok = Slice {
        weight: 100.0,
        width: 1.0,
        alpha: 0.4,
        u: 0.0,
        c: 0.0,
        phi: 0.5,
    };
    assert!(matches!(
        fellenius_slices(&[]),
        Err(Error::OutOfRange { argument: "slices" })
    ));
    let w = Slice { width: 0.0, ..ok };
    assert!(matches!(
        fellenius_slices(&[w]),
        Err(Error::OutOfRange { argument: "width" })
    ));
    let a = Slice { alpha: -0.4, ..ok };
    assert!(matches!(
        fellenius_slices(&[a]),
        Err(Error::OutOfRange { argument: "slices" })
    ));
    assert!(matches!(
        bishop_simplified_slices(&[ok], 0, 1e-9),
        Err(Error::OutOfRange {
            argument: "max_iterations"
        })
    ));
    let mut s = [Slice::default(); 4];
    assert!(matches!(
        circle_slices(
            5.0, 0.6, 3.0, 9.0, 9.5, -1.0, 7.0, 18e3, 5e3, 0.5, 2.0, &mut s
        ),
        Err(Error::OutOfRange { argument: "ru" })
    ));
    // circle above the ground: no slice
    assert!(matches!(
        circle_slices(
            5.0, 0.6, 3.0, 30.0, 9.5, -1.0, 7.0, 18e3, 5e3, 0.5, 0.0, &mut s
        ),
        Err(Error::OutOfRange { .. })
    ));
}

#[test]
fn monte_carlo_with_fixed_seed() {
    let mut base = vec![Slice::default(); 10];
    circle_slices(
        5.0, 0.6, 3.0, 9.0, 9.5, -1.0, 7.0, 18e3, 5e3, 0.5, 0.2, &mut base,
    )
    .unwrap();
    // 5 % on the cohesion and 0.03 rad on the friction angle of each slice, independent
    let sd: Vec<Slice> = base
        .iter()
        .map(|s| Slice {
            c: 0.05 * s.c,
            phi: 0.03,
            ..Slice::default()
        })
        .collect();
    let mut g = vec![Slice::default(); base.len()];
    let u = bishop_simplified_slices_propagate(&base, &sd, 100, 1e-13, &mut g).unwrap();
    let mut seed = 777_u64;
    let mut rnd = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((seed >> 11) as f64 + 0.5) / (1_u64 << 53) as f64
    };
    let (mut sum, mut sum2, n) = (0.0, 0.0, 4000);
    for _ in 0..n {
        let mut s = base.clone();
        for (k, x) in s.iter_mut().enumerate() {
            let mut z = || (-2.0 * rnd().ln()).sqrt() * (2.0 * core::f64::consts::PI * rnd()).cos();
            x.c += sd[k].c * z();
            x.phi += sd[k].phi * z();
        }
        let f = bishop_simplified_slices(&s, 100, 1e-12).unwrap().factor;
        sum += f;
        sum2 += f * f;
    }
    let mean = sum / f64::from(n);
    let sdv = (sum2 / f64::from(n) - mean * mean).sqrt();
    assert!(
        (sdv - u.std_dev).abs() < 0.1 * u.std_dev,
        "{sdv} vs {}",
        u.std_dev
    );
}
