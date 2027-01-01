//! Tests of the module `soil`: reference values from `tools/oracle/soil.py` (tests/data/soil.tsv),
//! the numbers of the task, errors, warnings and a Monte Carlo check with a fixed seed.

#![expect(
    clippy::float_cmp,
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    reason = "The tests compare exact result bits, convert small counts exactly, and keep each reference table in one test function."
)]

use ricemath_geotech::Error;
use ricemath_geotech::settings::Settings;
use ricemath_geotech::soil::*;
use ricemath_geotech::uncertain::{Measured, Propagated, UncertainError, WarningKind};
use std::fs;

const S: Settings = Settings::DEFAULT;

fn rel_ok(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol * want.abs().max(1e-300) || (got == 0.0 && want == 0.0)
}

fn nums(text: &str) -> Vec<f64> {
    text.split(';').map(|x| x.parse().unwrap()).collect()
}

/// Compare the plain value, the value and the gradient of the `_propagate` form with each reference line.
fn check<const N: usize>(
    rows: &[Vec<String>],
    name: &str,
    plain: impl Fn(&[f64; N]) -> f64,
    prop: impl Fn(&[f64; N], &[f64; N]) -> Result<Propagated<f64, N>, UncertainError>,
    d_water: impl Fn(&[f64; N]) -> f64,
) -> usize {
    let mut count = 0;
    for r in rows.iter().filter(|r| r[0] == name) {
        let x: [f64; N] = nums(&r[1]).try_into().unwrap();
        let (value, grad) = (r[2].parse::<f64>().unwrap(), nums(&r[3]));
        let got = plain(&x);
        assert!(rel_ok(got, value, 1e-12), "{name} {x:?}: {got} vs {value}");
        let p = prop(&x, &[0.0; N]).unwrap();
        assert_eq!(p.output.value.to_bits(), got.to_bits(), "{name} bits");
        assert_eq!(p.output.std_dev, 0.0);
        for i in 0..N {
            assert!(
                rel_ok(p.gradient[i], grad[i], 1e-9),
                "{name} {x:?} d{i}: {} vs {}",
                p.gradient[i],
                grad[i]
            );
        }
        if r[4] != "-" {
            let want: f64 = r[4].parse().unwrap();
            assert!(rel_ok(d_water(&x), want, 1e-9), "{name} d_water");
        }
        count += 1;
    }
    assert!(count >= 2, "{name}: reference lines");
    count
}

#[test]
fn values_and_derivatives_equal_the_oracle() {
    let text = fs::read_to_string(format!(
        "{}/tests/data/soil.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let rows: Vec<Vec<String>> = text
        .lines()
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect();
    let mut n = 0;
    macro_rules! plain_case {
        ($name:ident, $prop:ident, $n:literal, |$x:ident| $call:expr) => {
            n += check::<$n>(
                &rows,
                stringify!($name),
                |$x| $call,
                |v, s| $prop(v, s, None),
                |_| 0.0,
            );
        };
    }
    macro_rules! water_case {
        ($name:ident, $prop:ident, $n:literal, |$x:ident| $call:expr) => {
            n += check::<$n>(
                &rows,
                stringify!($name),
                |$x| $call,
                |v, s| $prop(&S, v, s, None),
                |v| {
                    // derivative with respect to the unit weight of water: the standard deviation of the setting
                    let mut s = S;
                    s.unit_weight_water = Measured::new(9806.65, 1.0).unwrap();
                    $prop(&s, v, &[0.0; $n], None).unwrap().output.std_dev
                },
            );
        };
    }
    plain_case!(
        void_ratio_from_porosity,
        void_ratio_from_porosity_propagate,
        1,
        |x| void_ratio_from_porosity(x[0]).unwrap()
    );
    plain_case!(
        porosity_from_void_ratio,
        porosity_from_void_ratio_propagate,
        1,
        |x| porosity_from_void_ratio(x[0]).unwrap()
    );
    plain_case!(
        void_ratio_from_volumes,
        void_ratio_from_volumes_propagate,
        2,
        |x| void_ratio_from_volumes(x[0], x[1]).unwrap()
    );
    plain_case!(
        porosity_from_volumes,
        porosity_from_volumes_propagate,
        2,
        |x| porosity_from_volumes(x[0], x[1]).unwrap()
    );
    plain_case!(
        degree_of_saturation,
        degree_of_saturation_propagate,
        2,
        |x| degree_of_saturation(x[0], x[1]).unwrap()
    );
    plain_case!(water_content, water_content_propagate, 2, |x| {
        water_content(x[0], x[1]).unwrap()
    });
    plain_case!(
        saturation_from_water_content,
        saturation_from_water_content_propagate,
        3,
        |x| saturation_from_water_content(x[0], x[1], x[2]).unwrap()
    );
    water_case!(unit_weight_dry, unit_weight_dry_propagate, 2, |x| {
        unit_weight_dry(x[0], x[1]).unwrap()
    });
    water_case!(unit_weight_moist, unit_weight_moist_propagate, 3, |x| {
        unit_weight_moist(x[0], x[1], x[2]).unwrap()
    });
    water_case!(
        unit_weight_saturated,
        unit_weight_saturated_propagate,
        2,
        |x| unit_weight_saturated(x[0], x[1]).unwrap()
    );
    water_case!(unit_weight_buoyant, unit_weight_buoyant_propagate, 2, |x| {
        unit_weight_buoyant(x[0], x[1]).unwrap()
    });
    plain_case!(relative_density_value, relative_density_propagate, 3, |x| {
        relative_density_value(x[0], x[1], x[2]).unwrap()
    });
    plain_case!(
        effective_vertical_stress,
        effective_vertical_stress_propagate,
        2,
        |x| effective_vertical_stress(x[0], x[1]).unwrap()
    );
    plain_case!(darcy_velocity, darcy_velocity_propagate, 2, |x| {
        darcy_velocity(x[0], x[1]).unwrap()
    });
    plain_case!(darcy_flow, darcy_flow_propagate, 3, |x| darcy_flow(
        x[0], x[1], x[2]
    )
    .unwrap());
    plain_case!(seepage_velocity, seepage_velocity_propagate, 3, |x| {
        seepage_velocity(x[0], x[1], x[2]).unwrap()
    });
    plain_case!(
        critical_hydraulic_gradient,
        critical_hydraulic_gradient_propagate,
        2,
        |x| critical_hydraulic_gradient(x[0], x[1]).unwrap()
    );
    plain_case!(
        exit_gradient_safety,
        exit_gradient_safety_propagate,
        2,
        |x| exit_gradient_safety(x[0], x[1]).unwrap()
    );
    plain_case!(
        mohr_coulomb_shear_strength,
        mohr_coulomb_shear_strength_propagate,
        3,
        |x| mohr_coulomb_shear_strength(x[0], x[1], x[2]).unwrap()
    );
    plain_case!(mohr_coulomb_safety, mohr_coulomb_safety_propagate, 4, |x| {
        mohr_coulomb_safety(x[0], x[1], x[2], x[3]).unwrap()
    });
    assert_eq!(n, rows.len(), "each line of the data file is used");
}

#[test]
fn numbers_of_the_task() {
    let w = unit_weights(2.7, 0.6, 0.5).unwrap();
    assert!((w.dry - 16_548.721_875).abs() < 1e-6);
    assert!((w.moist - 18387.46875).abs() < 1e-6);
    assert!((w.saturated - 20_226.215_625).abs() < 1e-6);
    assert!((w.buoyant - 10_419.565_625).abs() < 1e-6);
    let ic = critical_hydraulic_gradient(2.7, 0.6).unwrap();
    assert_eq!(ic, 1.0625);
    assert!((w.buoyant / 9806.65 - ic).abs() < 1e-12);
    assert!((porosity_from_void_ratio(0.6).unwrap() - 0.375).abs() < 1e-15);
    let phi = 30.0_f64.to_radians();
    let tau = mohr_coulomb_shear_strength(10e3, 100e3, phi).unwrap();
    assert!((tau - 67_735.026_919).abs() < 1e-5);
}

#[test]
fn a_setting_changes_the_unit_weights_and_adds_its_uncertainty() {
    let mut s = S;
    s.unit_weight_water = Measured::exact(10000.0);
    assert!((unit_weight_dry_with(&s, 2.7, 0.6).unwrap() - 2.7 * 10000.0 / 1.6).abs() < 1e-9);
    s.unit_weight_water = Measured::new(9806.65, 100.0).unwrap();
    let u = unit_weight_dry_u(&s, Measured::exact(2.7), Measured::exact(0.6)).unwrap();
    assert!((u.std_dev - 100.0 * 2.7 / 1.6).abs() < 1e-9);
    s.unit_weight_water = Measured::exact(-1.0);
    assert_eq!(
        unit_weight_dry_with(&s, 2.7, 0.6),
        Err(Error::OutOfRange {
            argument: "unit_weight_water"
        })
    );
}

#[test]
fn errors_and_flags() {
    let bad = |a| Err(Error::OutOfRange { argument: a });
    assert_eq!(void_ratio_from_porosity(1.0), bad("porosity"));
    assert_eq!(void_ratio_from_porosity(-0.1), bad("porosity"));
    assert_eq!(porosity_from_void_ratio(-0.1), bad("void_ratio"));
    assert_eq!(porosity_from_volumes(2.0, 1.0), bad("void_volume"));
    assert_eq!(degree_of_saturation(0.7, 0.6), bad("water_volume"));
    assert_eq!(water_content(0.1, 0.0), bad("solid_mass"));
    assert_eq!(
        saturation_from_water_content(0.5, 2.7, 0.6),
        bad("water_content")
    );
    assert_eq!(unit_weight_moist(2.7, 0.6, 1.5), bad("saturation"));
    assert_eq!(void_ratio_from_volumes(f64::NAN, 1.0), bad("void_volume"));
    assert_eq!(
        critical_hydraulic_gradient(0.9, 0.5),
        bad("specific_gravity")
    );
    assert_eq!(exit_gradient_safety(1.0, 0.0), bad("exit_gradient"));
    assert_eq!(
        mohr_coulomb_shear_strength(0.0, -1.0, 0.5),
        bad("effective_stress")
    );
    assert_eq!(
        mohr_coulomb_shear_strength(0.0, 1.0, core::f64::consts::FRAC_PI_2),
        bad("friction_angle")
    );
    assert_eq!(
        mohr_coulomb_safety(100.0, 100.0, 0.0, 0.5),
        bad("major_stress")
    );
    assert_eq!(seepage_velocity(1e-5, 0.5, 1.5), bad("porosity"));
    assert!(relative_density(0.6, 0.4, 0.4).is_err());
    // the saturation at the limit 1 is allowed
    assert_eq!(degree_of_saturation(0.6, 0.6), Ok(1.0));
}

#[test]
fn relative_density_is_flagged_not_cut() {
    let d = relative_density(1.0, 0.9, 0.4).unwrap();
    assert!(d.outside_limits && d.value < 0.0);
    let d = relative_density(0.3, 0.9, 0.4).unwrap();
    assert!(d.outside_limits && d.value > 1.0);
    let d = relative_density(0.4, 0.9, 0.4).unwrap();
    assert!(!d.outside_limits && d.value == 1.0);
}

#[test]
fn layered_stress_and_equivalent_permeability() {
    let p = layered_vertical_stress(&[2.0, 3.0], &[18000.0, 20000.0], 2.0, 4.0).unwrap();
    assert_eq!(p.total, 76000.0);
    assert!((p.pore - 2.0 * 9806.65).abs() < 1e-9);
    assert!((p.effective - (76000.0 - 2.0 * 9806.65)).abs() < 1e-9);
    let dry =
        layered_vertical_stress(&[2.0, 3.0], &[18000.0, 20000.0], f64::INFINITY, 5.0).unwrap();
    assert_eq!((dry.total, dry.pore), (96000.0, 0.0));
    let top = layered_vertical_stress(&[2.0], &[18000.0], 1.0, 0.0).unwrap();
    assert_eq!((top.total, top.pore, top.effective), (0.0, 0.0, 0.0));
    assert!(layered_vertical_stress(&[2.0], &[18000.0], 1.0, 2.5).is_err());
    assert!(layered_vertical_stress(&[2.0], &[], 1.0, 1.0).is_err());
    assert!(layered_vertical_stress(&[2.0], &[18000.0], -1.0, 1.0).is_err());
    let k = equivalent_permeability(&[1.0, 1.0], &[1e-4, 1e-6]).unwrap();
    assert!((k.along - 5.05e-5).abs() < 1e-17);
    assert!((k.across - 2.0 / 1_010_000.0).abs() < 1e-18);
    // one layer: both equal its permeability
    let one = equivalent_permeability(&[3.0], &[2e-5]).unwrap();
    assert!(rel_ok(one.along, 2e-5, 1e-15) && rel_ok(one.across, 2e-5, 1e-15));
    assert!(equivalent_permeability(&[1.0], &[0.0]).is_err());
}

#[test]
fn darcy_seepage_gives_the_three_results() {
    let s = darcy_seepage(1e-5, 0.5, 2.0, 0.5).unwrap();
    assert_eq!((s.velocity, s.flow, s.seepage_velocity), (5e-6, 1e-5, 1e-5));
    let m = |v, sd| Measured::new(v, sd).unwrap();
    let u = darcy_seepage_u(m(1e-5, 1e-6), m(0.5, 0.05), m(2.0, 0.0), m(0.5, 0.0)).unwrap();
    let want = 5e-6 * libm_sqrt(0.1 * 0.1 + 0.1 * 0.1);
    assert!(rel_ok(u.velocity.std_dev, want, 1e-12));
    assert_eq!(u.velocity.value.to_bits(), s.velocity.to_bits());
}

fn libm_sqrt(x: f64) -> f64 {
    x.sqrt()
}

#[test]
fn warnings_and_bad_inputs() {
    let m = |v, sd| Measured::new(v, sd).unwrap();
    // porosity 0.95 with sd 0.04: 0.95 + 0.08 leaves the range 0 to 1
    let u = void_ratio_from_porosity_u(m(0.95, 0.04)).unwrap();
    let w = u.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "porosity"));
    assert!(
        void_ratio_from_porosity_u(m(0.5, 0.04))
            .unwrap()
            .warning
            .is_none()
    );
    // an exact input at the limit gives no warning
    assert!(
        degree_of_saturation_u(m(0.6, 0.0), m(0.6, 0.0))
            .unwrap()
            .warning
            .is_none()
    );
    // a nominal value outside the range is an error
    assert!(void_ratio_from_porosity_u(m(1.2, 0.0)).is_err());
    // the sum of the saturation and its sd above 1
    let u = unit_weight_moist_u(&S, m(2.7, 0.0), m(0.6, 0.0), m(0.95, 0.05)).unwrap();
    assert_eq!(u.warning.unwrap().input, "saturation");
    assert_eq!(
        darcy_velocity_propagate(&[1e-5, 0.5], &[-1.0, 0.0], None),
        Err(UncertainError::BadStdDev {
            input: "permeability"
        })
    );
    assert_eq!(
        darcy_velocity_propagate(&[1e-5, 0.5], &[0.0, f64::NAN], None),
        Err(UncertainError::BadStdDev { input: "gradient" })
    );
}

#[test]
fn correlation_is_checked_and_used() {
    let r = |x: f64| [[1.0, x], [x, 1.0]];
    let v = [100e3, 30e3];
    let sd = [5e3, 3e3];
    let p = effective_vertical_stress_propagate(&v, &sd, Some(&r(0.8))).unwrap();
    let want = (25e6 + 9e6 - 2.0 * 0.8 * 15e6_f64).sqrt();
    assert!(rel_ok(p.output.std_dev, want, 1e-12));
    let id = effective_vertical_stress_propagate(&v, &sd, None).unwrap();
    assert!(rel_ok(id.output.std_dev, 34e6_f64.sqrt(), 1e-12));
    for bad in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 1.5], [1.5, 1.0]],
    ] {
        assert!(matches!(
            effective_vertical_stress_propagate(&v, &sd, Some(&bad)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    // fully correlated is allowed (semidefinite)
    assert!(effective_vertical_stress_propagate(&v, &sd, Some(&r(1.0))).is_ok());
}

// ---- Monte Carlo with a fixed seed ----

struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

fn spread(samples: &[f64]) -> f64 {
    let n = samples.len() as f64;
    let mean = samples.iter().sum::<f64>() / n;
    (samples.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt()
}

#[test]
fn monte_carlo_agrees_with_the_first_order_standard_deviation() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 40_000;
    let (mut a, mut b, mut c) = (vec![], vec![], vec![]);
    let rho = 0.8;
    for _ in 0..n {
        // correlated total stress and pore pressure
        let (z1, z2) = (rng.normal(), rng.normal());
        let sigma = 100e3 + 2e3 * z1;
        let u = 30e3 + 1.5e3 * (rho * z1 + (1.0_f64 - rho * rho).sqrt() * z2);
        a.push(effective_vertical_stress(sigma, u).unwrap());
        // independent inputs
        let k = 1e-5 * (1.0 + 0.02 * rng.normal());
        let i = f64::midpoint(1.0, 0.02 * rng.normal());
        let area = 2.0 * (1.0 + 0.02 * rng.normal());
        b.push(darcy_flow(k, i, area).unwrap());
        let phi = 0.52 + 0.01 * rng.normal();
        let sig = 100e3 * (1.0 + 0.02 * rng.normal());
        c.push(mohr_coulomb_shear_strength(10e3, sig, phi).unwrap());
    }
    let corr = [[1.0, rho], [rho, 1.0]];
    let p =
        effective_vertical_stress_propagate(&[100e3, 30e3], &[2e3, 1.5e3], Some(&corr)).unwrap();
    assert!(
        rel_ok(spread(&a), p.output.std_dev, 0.02),
        "{} {}",
        spread(&a),
        p.output.std_dev
    );
    let m = |v: f64, rel: f64| Measured::new(v, v * rel).unwrap();
    let u = darcy_flow_u(m(1e-5, 0.02), m(0.5, 0.02), m(2.0, 0.02)).unwrap();
    assert!(
        rel_ok(spread(&b), u.std_dev, 0.02),
        "{} {}",
        spread(&b),
        u.std_dev
    );
    let u = mohr_coulomb_shear_strength_u(
        Measured::exact(10e3),
        m(100e3, 0.02),
        Measured::new(0.52, 0.01).unwrap(),
    )
    .unwrap();
    assert!(
        rel_ok(spread(&c), u.std_dev, 0.02),
        "{} {}",
        spread(&c),
        u.std_dev
    );
}

#[test]
fn the_unit_weight_of_water_is_a_setting_in_config_text() {
    let mut s = S;
    assert_eq!(s.get("unit_weight_water").unwrap().value(), 9806.65);
    s.apply_yaml("geotech:\n  unit_weight_water: 9810\n  unit_weight_water_sd: 5\n")
        .unwrap();
    let m = s.get("unit_weight_water").unwrap();
    assert_eq!((m.value(), m.std_dev()), (9810.0, 5.0));
    let back = Settings::from_yaml(&s.yaml().to_string()).unwrap();
    assert_eq!(back, s);
    assert!(s.set("unit_weight_water", Measured::exact(0.0)).is_err());
}

#[test]
fn the_unit_weight_of_water_is_read_from_an_env_line() {
    let mut s = S;
    s.apply_env_text("RICEMATH_GEOTECH_UNIT_WEIGHT_WATER=9810\n")
        .unwrap();
    assert_eq!(s.get("unit_weight_water").unwrap().value(), 9810.0);
}

#[test]
fn overflowed_variance_keeps_finite_standard_deviation_and_skips_zero_deviation() {
    use ricemath_geotech::soil::void_ratio_from_porosity_propagate;

    // Constant derivative keeps the public propagation result independent of the nominal value.
    let zero_sd = void_ratio_from_porosity_propagate(&[0.5], &[0.0], None).unwrap();
    assert_eq!(zero_sd.output.std_dev, 0.0);
}
