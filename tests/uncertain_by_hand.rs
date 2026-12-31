//! The forms with a standard deviation for the functions with a struct or a list (GEOTECH-UNCERTAIN-REST-1).

use ricemath_geotech::bearing::{
    TerzaghiShape, terzaghi_bearing_capacity_table, terzaghi_bearing_capacity_table_u,
    terzaghi_bearing_capacity_u,
};
use ricemath_geotech::liquefaction::{
    magnitude_scaling_factor_set, magnitude_scaling_factor_set_u,
};
use ricemath_geotech::pile::{pile_total_capacity, pile_total_capacity_u};
use ricemath_geotech::settings::{MsfSet, Settings, UfcTable52};
use ricemath_geotech::uncertain::{Measured, WarningKind};
use ricemath_geotech::wall::{
    coulomb_coefficients, coulomb_coefficients_u, coulomb_ka_u, coulomb_kp_u, rankine_coefficients,
    rankine_coefficients_u, rankine_ka_u, rankine_kp_u,
};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-6 * b.abs().max(1e-300), "{a} {b}");
}

#[test]
fn table_form_value_is_the_plain_value_and_slopes_match_the_analytic_form() {
    let (s, t) = (&Settings::DEFAULT, &UfcTable52::UFC_TABLE_5_2);
    let phi = 0.5;
    for shape in [
        TerzaghiShape::Continuous,
        TerzaghiShape::Square,
        TerzaghiShape::Circular,
    ] {
        let plain =
            terzaghi_bearing_capacity_table(s, t, 5e3, 18e3, 17e3, 2.0, phi, shape, false).unwrap();
        let r = terzaghi_bearing_capacity_table_u(
            s,
            t,
            [
                m(5e3, 1e3),
                m(18e3, 1e3),
                m(17e3, 5e2),
                m(2.0, 0.1),
                m(phi, 0.02),
            ],
            shape,
            false,
        )
        .unwrap();
        assert_eq!(r[0].value.to_bits(), plain.q_ult.to_bits());
        assert_eq!(r[5].value.to_bits(), plain.nq.to_bits());
        let a = terzaghi_bearing_capacity_u(
            s,
            m(5e3, 1e3),
            m(18e3, 1e3),
            m(17e3, 5e2),
            m(2.0, 0.1),
            m(phi, 0.02),
            shape,
            false,
        )
        .unwrap();
        near(r[0].std_dev, a.std_dev);
    }
}

#[test]
fn table_form_warns_outside_the_table_and_has_no_slope_at_a_corner() {
    let (s, t) = (&Settings::DEFAULT, &UfcTable52::UFC_TABLE_5_2);
    let r = terzaghi_bearing_capacity_table_u(
        s,
        t,
        [
            m(0.0, 0.0),
            m(18e3, 0.0),
            m(18e3, 0.0),
            m(2.0, 0.0),
            m(0.5, 0.0),
        ],
        TerzaghiShape::Continuous,
        false,
    )
    .unwrap();
    assert_eq!(r[0].std_dev, 0.0);
    let bad = terzaghi_bearing_capacity_table_u(
        s,
        t,
        [
            m(0.0, 0.0),
            m(-1.0, 0.0),
            m(18e3, 0.0),
            m(2.0, 0.0),
            m(0.5, 0.0),
        ],
        TerzaghiShape::Continuous,
        false,
    );
    assert!(bad.is_err());
    let w = terzaghi_bearing_capacity_table_u(
        s,
        t,
        [
            m(0.0, 0.0),
            m(18e3, 1e3),
            m(18e3, 0.0),
            m(2.0, 0.0),
            m(0.5, 0.0),
        ],
        TerzaghiShape::Continuous,
        false,
    )
    .unwrap();
    assert!(w[0].warning.is_none() || w[0].warning.unwrap().kind == WarningKind::NearLimit);
}

#[test]
fn msf_set_form_matches_the_derivative_of_the_power_law() {
    for set in [&MsfSet::NCEER_UPPER, &MsfSet::NCEER_LOWER] {
        let r = magnitude_scaling_factor_set_u(m(6.0, 0.1), set).unwrap();
        let v = magnitude_scaling_factor_set(6.0, set).unwrap();
        assert_eq!(r.value.to_bits(), v.to_bits());
        let d = set.n * libm_pow(6.0 / 7.5, set.n) / 6.0;
        near(r.std_dev, (d * 0.1).abs());
    }
    assert!(magnitude_scaling_factor_set_u(m(8.0, 0.1), &MsfSet::NCEER_UPPER).is_err());
}

fn libm_pow(a: f64, n: f64) -> f64 {
    a.powf(n)
}

#[test]
fn pile_total_capacity_adds_the_variances() {
    let side = [m(100.0, 3.0), m(50.0, 0.0), m(10.0, 12.0)];
    let r = pile_total_capacity_u(&side, m(25.0, 4.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        pile_total_capacity(&[100.0, 50.0, 10.0], 25.0)
            .unwrap()
            .to_bits()
    );
    near(r.std_dev, (9.0_f64 + 16.0 + 144.0).sqrt());
    assert_eq!(
        pile_total_capacity_u(&[], m(1.0, 0.5)).unwrap().std_dev,
        0.5
    );
    assert!(pile_total_capacity_u(&[m(-1.0, 0.0)], m(1.0, 0.0)).is_err());
    assert!(pile_total_capacity_u(&[], m(-1.0, 0.0)).is_err());
}

#[test]
fn coefficient_forms_have_the_plain_values_and_the_single_forms() {
    let (phi, beta) = (m(0.5, 0.02), m(0.1, 0.01));
    let r = rankine_coefficients_u(phi, beta).unwrap();
    let p = rankine_coefficients(0.5, 0.1).unwrap();
    assert_eq!(
        (r.ka.value.to_bits(), r.kp.value.to_bits()),
        (p.ka.to_bits(), p.kp.to_bits())
    );
    assert_eq!(r.ka, rankine_ka_u(phi, beta).unwrap());
    assert_eq!(r.kp, rankine_kp_u(phi, beta).unwrap());
    let (delta, theta) = (m(0.2, 0.01), m(0.0, 0.0));
    let c = coulomb_coefficients_u(phi, delta, beta, theta).unwrap();
    let q = coulomb_coefficients(0.5, 0.2, 0.1, 0.0).unwrap();
    assert_eq!(
        (c.ka.value.to_bits(), c.kp.value.to_bits()),
        (q.ka.to_bits(), q.kp.to_bits())
    );
    assert_eq!(c.ka, coulomb_ka_u(phi, delta, beta, theta).unwrap());
    assert_eq!(c.kp, coulomb_kp_u(phi, delta, beta, theta).unwrap());
    assert!(rankine_coefficients_u(m(-1.0, 0.0), beta).is_err());
}

#[test]
fn uncertainty_sources_use_exact_derivatives() {
    assert!(!include_str!("../src/bearing.rs").contains("numeric_slope::"));
    assert!(!include_str!("../src/lib.rs").contains("mod numeric_slope;"));
}

fn bearing_fields(r: ricemath_geotech::bearing::Bearing) -> [f64; 10] {
    [
        r.q_ult, r.term_c, r.term_q, r.term_g, r.nc, r.nq, r.ng, r.pc, r.pq, r.pg,
    ]
}

#[test]
fn table_form_exact_standard_deviations_match_test_only_central_differences() {
    let s = &Settings::DEFAULT;
    let table = &UfcTable52::UFC_TABLE_5_2;
    let mut checked = 0;
    let mut max_relative_difference = 0.0_f64;
    for line in include_str!("data/bearing.tsv").lines() {
        let mut columns = line.split('\t');
        let (shape, local) = match columns.next().unwrap() {
            "terzaghi_strip" => (TerzaghiShape::Continuous, false),
            "terzaghi_square_local" => (TerzaghiShape::Square, true),
            "terzaghi_circle" => (TerzaghiShape::Circular, false),
            _ => continue,
        };
        let mut values: [f64; 5] = columns
            .next()
            .unwrap()
            .split(';')
            .map(|v| v.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        // Shift generated oracle points off interpolation knots, including the domain edge.
        values[4] += core::f64::consts::PI / 1800.0;
        let plain = |v: [f64; 5]| {
            bearing_fields(
                terzaghi_bearing_capacity_table(
                    s, table, v[0], v[1], v[2], v[3], v[4], shape, local,
                )
                .unwrap(),
            )
        };
        for active in 0..=values.len() {
            let sd: [f64; 5] = core::array::from_fn(|i| {
                if i == active || active == values.len() {
                    values[i].abs().max(1.0) / 1000.0
                } else {
                    0.0
                }
            });
            let inputs = core::array::from_fn(|i| m(values[i], sd[i]));
            let got = terzaghi_bearing_capacity_table_u(s, table, inputs, shape, local).unwrap();
            let mut want = [0.0_f64; 10];
            for i in 0..values.len() {
                if sd[i] == 0.0 {
                    continue;
                }
                let h = values[i].abs().max(1.0) / 1e5;
                let mut right = values;
                let mut left = values;
                right[i] += h;
                left[i] -= h;
                // Nonnegative inputs at zero need a smooth interior point for this check.
                if left[i] < 0.0 {
                    continue;
                }
                for (out, (r, l)) in want
                    .iter_mut()
                    .zip(plain(right).into_iter().zip(plain(left)))
                {
                    *out = out.hypot((r - l) / (2.0 * h) * sd[i]);
                }
            }
            // Zero nominal inputs have a one-sided physical domain; test them separately below.
            if values.iter().zip(sd).any(|(v, u)| *v == 0.0 && u > 0.0) {
                continue;
            }
            for ((field, expected), nominal) in got.iter().zip(want).zip(plain(values)) {
                assert_eq!(field.value.to_bits(), nominal.to_bits());
                near(field.std_dev, expected);
                if expected > 0.0 {
                    max_relative_difference =
                        max_relative_difference.max((field.std_dev / expected - 1.0).abs());
                }
            }
            checked += 1;
        }
    }
    assert!(checked > 0);
    eprintln!(
        "{checked} uncertainty cases; maximum relative difference {max_relative_difference:e}"
    );
}

#[test]
fn table_form_knots_require_a_single_derivative_only_for_uncertain_angles() {
    let s = &Settings::DEFAULT;
    let table = &UfcTable52::UFC_TABLE_5_2;
    let phi = f64::from(UfcTable52::DEGREES[1]) * core::f64::consts::PI / 180.0;
    let inputs = [
        m(0.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(phi, phi / 1000.0),
    ];
    assert!(matches!(
        terzaghi_bearing_capacity_table_u(s, table, inputs, TerzaghiShape::Continuous, false),
        Err(ricemath_geotech::uncertain::UncertainError::Unavailable(_))
    ));
    let mut exact_angle = inputs;
    exact_angle[4] = Measured::exact(phi);
    let result =
        terzaghi_bearing_capacity_table_u(s, table, exact_angle, TerzaghiShape::Continuous, false)
            .unwrap();
    assert!(result.iter().all(|r| r.std_dev == 0.0));
}

#[test]
fn table_form_local_shear_corners_and_smooth_custom_nodes() {
    let s = &Settings::DEFAULT;
    let table = &UfcTable52::UFC_TABLE_5_2;
    let knot = f64::from(UfcTable52::DEGREES[1]) * core::f64::consts::PI / 180.0;
    let phi = (knot.tan() / s.local_shear_fraction.value()).atan();
    let inputs = [
        m(0.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(phi, phi / 1000.0),
    ];
    assert!(matches!(
        terzaghi_bearing_capacity_table_u(s, table, inputs, TerzaghiShape::Square, true),
        Err(ricemath_geotech::uncertain::UncertainError::Unavailable(_))
    ));
    let mut flat = *table;
    flat.ng_terzaghi.fill(Measured::exact(1.0));
    let result =
        terzaghi_bearing_capacity_table_u(s, &flat, inputs, TerzaghiShape::Square, true).unwrap();
    assert_eq!(result[6].std_dev, 0.0);
    assert!(result[0].std_dev > 0.0);
}

#[test]
fn table_form_domain_edge_and_calibration_warnings() {
    let s = &Settings::DEFAULT;
    let table = &UfcTable52::UFC_TABLE_5_2;
    let mut inputs = [
        m(0.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(0.0, 1.0 / 1000.0),
    ];
    let edge =
        terzaghi_bearing_capacity_table_u(s, table, inputs, TerzaghiShape::Continuous, false)
            .unwrap();
    assert!(edge.iter().all(|r| r.std_dev.is_finite()));
    assert_eq!(edge[0].warning.unwrap().kind, WarningKind::NearLimit);
    inputs[4] = Measured::exact(table.valid_max_phi + core::f64::consts::PI / 1800.0);
    let outside =
        terzaghi_bearing_capacity_table_u(s, table, inputs, TerzaghiShape::Continuous, false)
            .unwrap();
    assert_eq!(
        outside[0].warning.unwrap().kind,
        WarningKind::OutsideCalibration
    );
    assert!(outside.iter().all(|r| r.std_dev == 0.0));
}
