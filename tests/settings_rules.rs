//! Tests of spec/settings.md section 6 and of spec/uncertainty.md for the types.

use ricemath_geotech::Error;
use ricemath_geotech::config::ConfigErrorKind as K;
use ricemath_geotech::settings::{Constants, Settings};
use ricemath_geotech::uncertain::{
    Budget, Measured, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
    linear_from_log10, log10_from_linear,
};

#[test]
fn error_spans_name_the_wrong_text() {
    let text = "geotech:\n  constants.gravity: 1\n";
    let e = Settings::from_yaml(text).unwrap_err();
    assert_eq!((e.kind, e.line), (K::UnknownKey, 2));
    assert_eq!(&text[e.start as usize..e.end as usize], "constants.gravity");
    let text = "geotech:\n  constants.speed_of_light: fast\n";
    let e = Settings::from_yaml(text).unwrap_err();
    assert_eq!(&text[e.start as usize..e.end as usize], "fast");
    let text = "geotech:\n  constants.speed_of_light: 3e8\ngeotech:\n";
    let e = Settings::from_yaml(text).unwrap_err();
    assert_eq!((e.kind, e.line), (K::DuplicateSection, 3));
    let text = "A=1\nRICEMATH_GEOTECH_NOPE=1\n";
    let mut s = Settings::DEFAULT;
    let e = s.apply_env_text(text).unwrap_err();
    assert_eq!(
        &text[e.start as usize..e.end as usize],
        "RICEMATH_GEOTECH_NOPE"
    );
}

#[test]
fn error_on_a_missing_value_and_a_missing_equals() {
    assert_eq!(
        Settings::from_yaml("geotech:\n  constants:\n")
            .unwrap_err()
            .kind,
        K::BadSyntax
    );
    assert_eq!(
        Settings::from_yaml("geotech:\n  constants\n")
            .unwrap_err()
            .kind,
        K::BadSyntax
    );
    assert_eq!(
        Settings::from_yaml("geotech:\n  constants: [a]\n")
            .unwrap_err()
            .kind,
        K::NotSupported
    );
    assert_eq!(
        Settings::from_yaml("geotech:\n  constants: 'a\n")
            .unwrap_err()
            .kind,
        K::BadSyntax
    );
    assert_eq!(
        Settings::default()
            .apply_env_text("RICEMATH_GEOTECH_X\n")
            .unwrap_err()
            .kind,
        K::BadSyntax
    );
}

#[test]
fn a_failed_apply_changes_nothing() {
    let mut s = Settings::DEFAULT;
    let text = "geotech:\n  constants.speed_of_light: 3e8\n  constants.nope: 1\n";
    assert!(s.apply_yaml(text).is_err());
    assert_eq!(s, Settings::DEFAULT);
}

#[test]
fn block_lines_are_applied_after_the_set_in_any_order() {
    let text = "geotech:\n  constants.speed_of_light: 3e8\n  constants: codata2022\n";
    let s = Settings::from_yaml(text).unwrap();
    assert_eq!(s.constants.speed_of_light.value(), 3e8);
}

#[test]
fn written_text_gives_the_same_settings_back() {
    let d = Settings::DEFAULT;
    assert_eq!(Settings::from_yaml(&d.yaml().to_string()).unwrap(), d);
    let mut s = d;
    s.set(
        "constants.speed_of_light",
        Measured::new(3.0e8, 12.5).unwrap(),
    )
    .unwrap();
    s.set("constants.gravitational_constant", Measured::exact(6.7e-11))
        .unwrap();
    s.set("constants.planck_constant_sd", Measured::exact(1e-40))
        .unwrap();
    assert_eq!(Settings::from_yaml(&s.yaml().to_string()).unwrap(), s);
}

#[test]
fn fingerprint_changes_with_a_value() {
    let d = Settings::DEFAULT;
    assert_eq!(d.fingerprint(), Settings::default().fingerprint());
    let mut s = d;
    s.set("constants.speed_of_light", Measured::exact(3.0e8))
        .unwrap();
    assert_ne!(d.fingerprint(), s.fingerprint());
}

#[test]
fn set_get_and_validate() {
    let mut s = Settings::DEFAULT;
    assert_eq!(
        s.set("constants.x", Measured::exact(1.0)).unwrap_err().kind,
        K::UnknownKey
    );
    assert_eq!(
        s.set("constants.speed_of_light", Measured::exact(f64::NAN))
            .unwrap_err()
            .kind,
        K::OutOfRange
    );
    assert_eq!(
        s.set("constants.speed_of_light_sd", Measured::exact(-1.0))
            .unwrap_err()
            .kind,
        K::NegativeStdDev
    );
    s.set("constants.speed_of_light_sd", Measured::exact(2.0))
        .unwrap();
    assert_eq!(s.get("constants.speed_of_light_sd").unwrap().value(), 2.0);
    assert_eq!(s.get("constants.speed_of_light").unwrap().std_dev(), 2.0);
    assert!(s.get("nope").is_none() && s.get("constants").is_none());
    assert_eq!(
        s.set_named("constants", "x").unwrap_err().kind,
        K::UnknownSet
    );
    assert_eq!(
        s.set_named("nope", "codata2022").unwrap_err().kind,
        K::UnknownKey
    );
    s.set_named("constants", "codata2022").unwrap();
    assert_eq!(s, Settings::DEFAULT);
    s.constants.planck_constant = Measured::exact(-1.0);
    assert_eq!(s.validate().unwrap_err().kind, K::OutOfRange);
    s.constants = Constants::CODATA2022;
    assert!(s.validate().is_ok());
}

#[test]
fn env_variable() {
    let mut s = Settings::DEFAULT;
    assert!(!s.apply_env_var("PATH", "/bin").unwrap());
    assert!(
        s.apply_env_var("RICEMATH_GEOTECH_CONSTANTS__SPEED_OF_LIGHT_SD", "5")
            .unwrap()
    );
    assert_eq!(s.constants.speed_of_light.std_dev(), 5.0);
    assert_eq!(
        s.apply_env_var("RICEMATH_GEOTECH_CONSTANTS__NOPE", "5")
            .unwrap_err()
            .kind,
        K::UnknownKey
    );
}

#[test]
fn measured_and_errors() {
    assert!(Measured::new(1.0, -1.0).is_err());
    assert!(Measured::new(1.0, f64::NAN).is_err());
    assert!(Measured::new(1.0, f64::INFINITY).is_err());
    assert_eq!(Measured::new(1.0, 0.0).unwrap(), Measured::exact(1.0));
    assert_eq!(
        UncertainError::BadStdDev { input: "" }.to_string(),
        "std_dev is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadCorrelation {
            reason: "is not symmetric"
        }
        .to_string(),
        "correlation matrix is not symmetric"
    );
    assert_eq!(
        UncertainError::Unavailable(Unavailable { reason: "r" }).to_string(),
        "unavailable: r"
    );
    let plain = Error::NotFinite { argument: "q" };
    assert_eq!(UncertainError::from(plain).to_string(), plain.to_string());
}

#[test]
fn display_of_results() {
    let w = Warning {
        kind: WarningKind::OutsideCalibration,
        input: "x",
    };
    assert_eq!(w.to_string(), "outside_calibration: x");
    let u = Uncertain {
        value: 1.5,
        std_dev: 0.25,
        warning: Some(w),
    };
    assert_eq!(
        u.to_string(),
        "1.5 +/- 0.25 (warning: outside_calibration: x)"
    );
    let b = Budget {
        value: 1.0,
        from_inputs: 0.0,
        from_settings: 0.0,
        scatter: 0.0,
        total: 0.0,
        warning: None,
    };
    assert_eq!(b.total, 0.0);
}

#[test]
fn log10_helpers() {
    let (v, lo, hi) = linear_from_log10(Measured::new(2.0, 0.3).unwrap());
    assert!((v - 100.0).abs() < 1e-9 && lo < v && v < hi);
    let m = log10_from_linear(1000.0, 100.0).unwrap();
    assert!((m.value() - 3.0).abs() < 1e-12);
    assert!((m.std_dev() - 100.0 / (1000.0 * core::f64::consts::LN_10)).abs() < 1e-15);
    assert!(log10_from_linear(0.0, 1.0).is_err());
    assert!(log10_from_linear(1.0, -1.0).is_err());
}
