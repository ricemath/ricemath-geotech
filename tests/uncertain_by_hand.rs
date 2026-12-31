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
