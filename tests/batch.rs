//! Batch calls: bit-identical to the plain functions, lengths, bad elements, length errors.
#![expect(
    clippy::cognitive_complexity,
    reason = "kept to keep the result bits and the C boundary as they are"
)]
use ricemath_geotech::batch::*;
use ricemath_geotech::settings::Settings;
use ricemath_geotech::{Error, soil};

const LENGTHS: [usize; 6] = [0, 1, 63, 64, 65, 200];

/// Deterministic inputs from the index: no typed fixture values.
fn col(n: usize, lo: f64, step: f64) -> Vec<f64> {
    (0..n)
        .map(|i| lo + step * f64::from(u8::try_from(i % 37).unwrap()))
        .collect()
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

#[test]
fn kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}

#[test]
fn all_functions_equal_plain_bits() {
    let s = Settings::DEFAULT;
    for n in LENGTHS {
        let a = col(n, 0.1, 0.013);
        let b = col(n, 1.5, 0.07);
        let c = col(n, 0.05, 0.02);
        let mut out = vec![0.0; n];

        assert!(
            void_ratio_from_porosity_batch(&a, &mut out)
                .unwrap()
                .is_none()
        );
        for i in 0..n {
            assert!(same(out[i], soil::void_ratio_from_porosity(a[i]).unwrap()));
        }
        assert!(
            effective_vertical_stress_batch(&b, &a, &mut out)
                .unwrap()
                .is_none()
        );
        for i in 0..n {
            assert!(same(
                out[i],
                soil::effective_vertical_stress(b[i], a[i]).unwrap()
            ));
        }
        assert!(darcy_velocity_batch(&b, &a, &mut out).unwrap().is_none());
        for i in 0..n {
            assert!(same(out[i], soil::darcy_velocity(b[i], a[i]).unwrap()));
        }
        assert!(
            critical_hydraulic_gradient_batch(&b, &a, &mut out)
                .unwrap()
                .is_none()
        );
        for i in 0..n {
            assert!(same(
                out[i],
                soil::critical_hydraulic_gradient(b[i], a[i]).unwrap()
            ));
        }
        assert!(
            unit_weight_dry_batch(&s, &b, &a, &mut out)
                .unwrap()
                .is_none()
        );
        for i in 0..n {
            assert!(same(
                out[i],
                soil::unit_weight_dry_with(&s, b[i], a[i]).unwrap()
            ));
        }
        assert!(
            unit_weight_saturated_batch(&s, &b, &a, &mut out)
                .unwrap()
                .is_none()
        );
        for i in 0..n {
            assert!(same(
                out[i],
                soil::unit_weight_saturated_with(&s, b[i], a[i]).unwrap()
            ));
        }
        assert!(
            mohr_coulomb_shear_strength_batch(&b, &b, &c, &mut out)
                .unwrap()
                .is_none()
        );
        for i in 0..n {
            assert!(same(
                out[i],
                soil::mohr_coulomb_shear_strength(b[i], b[i], c[i]).unwrap()
            ));
        }
    }
}

#[test]
fn bad_element_only_affects_itself() {
    for n in [1usize, 65, 200] {
        let k = n - 1;
        for bad in [f64::NAN, f64::INFINITY, -1.0] {
            let mut gs = col(n, 2.0, 0.01);
            let e = col(n, 0.3, 0.01);
            gs[k] = bad;
            let mut out = vec![0.0; n];
            let r = unit_weight_dry_batch(&Settings::DEFAULT, &gs, &e, &mut out).unwrap();
            let first = r.expect("bad element");
            assert_eq!(first.index, k);
            assert_eq!(
                Err(first.error),
                soil::unit_weight_dry(bad, e[k]),
                "error of the plain function"
            );
            assert!(out[k].is_nan());
            for i in 0..k {
                assert!(same(out[i], soil::unit_weight_dry(gs[i], e[i]).unwrap()));
            }
        }
    }
}

#[test]
fn first_bad_index_is_reported() {
    let mut p = col(200, 0.1, 0.01);
    p[70] = 2.0;
    p[150] = 2.0;
    let mut out = vec![0.0; 200];
    let r = void_ratio_from_porosity_batch(&p, &mut out)
        .unwrap()
        .unwrap();
    assert_eq!(r.index, 70);
    assert!(matches!(r.error, Error::OutOfRange { .. }));
    assert!(out[70].is_nan() && out[150].is_nan());
}

#[test]
fn length_errors() {
    let a = [1.0; 3];
    let mut out = [0.0; 4];
    assert_eq!(
        void_ratio_from_porosity_batch(&a, &mut out),
        Err(BatchError::LengthMismatch {
            argument: "porosity",
            expected: 4,
            found: 3
        })
    );
    assert_eq!(
        darcy_velocity_batch(&[1.0; 4], &a, &mut out),
        Err(BatchError::LengthMismatch {
            argument: "gradient",
            expected: 4,
            found: 3
        })
    );
    assert_eq!(
        mohr_coulomb_shear_strength_batch(&[1.0; 4], &[1.0; 4], &a, &mut out),
        Err(BatchError::LengthMismatch {
            argument: "friction_angle",
            expected: 4,
            found: 3
        })
    );
    assert!(
        BatchError::LengthMismatch {
            argument: "x",
            expected: 1,
            found: 2
        }
        .to_string()
        .contains("length 2")
    );
}
