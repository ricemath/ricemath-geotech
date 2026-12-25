//! Tests of the module `exact`, of fractions in config text and of the gate check `tools/check_exact_numbers.py`.

use ricemath_geotech::config::ConfigErrorKind as K;
use ricemath_geotech::exact::fraction;
use ricemath_geotech::settings::Settings;
use ricemath_geotech::uncertain::Measured;
use std::fs;
use std::process::Command;

fn fixture() -> Vec<Vec<String>> {
    let path = format!(
        "{}/tests/fixtures/exact_numbers.tsv",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn hex(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

#[test]
fn fraction_gives_the_bits_of_each_line() {
    let rows = fixture();
    let mut n = 0;
    for r in rows.iter().filter(|r| r[1] != "-") {
        let (num, den) = (r[1].parse::<i64>().unwrap(), r[2].parse::<i64>().unwrap());
        assert_eq!(hex(fraction(num, den).unwrap()), r[3], "{}", r[0]);
        n += 1;
    }
    assert_eq!(n, 14);
}

#[test]
fn the_default_of_the_computed_constant_has_the_bits_of_its_line() {
    let rows = fixture();
    let r = rows
        .iter()
        .find(|r| r[0] == "stefan_boltzmann_constant")
        .unwrap();
    let m = Settings::DEFAULT
        .get("constants.stefan_boltzmann_constant")
        .unwrap();
    assert_eq!(hex(m.value()), r[3]);
    assert_eq!(m.std_dev(), 0.0);
}

#[test]
fn fraction_refuses_what_it_must() {
    assert_eq!(fraction(1, 0), None);
    assert_eq!(fraction(1, -2), None);
    assert_eq!(fraction(1, i64::MIN), None);
    assert_eq!(fraction(i64::MIN, 1), None);
    assert_eq!(fraction(i64::MAX, 1), None);
    assert_eq!(fraction((1 << 53) + 1, 1), None);
    assert_eq!(fraction(1, (1 << 53) + 1), None);
    assert_eq!(fraction(-(1 << 53), 1), Some(-9_007_199_254_740_992.0));
    assert_eq!(fraction(0, 7), Some(0.0));
}

#[test]
fn set_fraction_sets_an_exact_value() {
    let mut s = Settings::DEFAULT;
    s.set_fraction("constants.gravitational_constant", 1, 3)
        .unwrap();
    let m = s.get("constants.gravitational_constant").unwrap();
    assert_eq!((m.value(), m.std_dev()), (1.0 / 3.0, 0.0));
}

#[test]
fn set_fraction_errors_change_nothing() {
    let mut s = Settings::DEFAULT;
    let kind = |r: Result<(), ricemath_geotech::config::ConfigError>| r.unwrap_err().kind;
    assert_eq!(
        kind(s.set_fraction("constants.speed_of_light", 1, 0)),
        K::BadNumber
    );
    assert_eq!(
        kind(s.set_fraction("constants.speed_of_light", 1 << 54, 1)),
        K::BadNumber
    );
    assert_eq!(kind(s.set_fraction("constants.nope", 1, 3)), K::UnknownKey);
    assert_eq!(
        kind(s.set_fraction("constants.speed_of_light", -1, 3)),
        K::OutOfRange
    );
    assert_eq!(s, Settings::DEFAULT);
}

#[test]
fn exact_values_are_written_as_fractions_and_read_back() {
    let mut s = Settings::DEFAULT;
    s.set_fraction("constants.gravitational_constant", 1, 3)
        .unwrap();
    s.set_fraction("constants.planck_constant", 743, 336)
        .unwrap();
    s.set_fraction("constants.boltzmann_constant", 46, 25515)
        .unwrap();
    let text = s.yaml().to_string();
    assert!(text.contains("gravitational_constant: 1/3  #"), "{text}");
    assert!(text.contains("planck_constant: 743/336  #"), "{text}");
    assert!(text.contains("boltzmann_constant: 46/25515  #"), "{text}");
    let back = Settings::from_yaml(&text).unwrap();
    assert_eq!(back, s);
    for k in [
        "gravitational_constant",
        "planck_constant",
        "boltzmann_constant",
    ] {
        let key = format!("constants.{k}");
        assert_eq!(
            back.get(&key).unwrap().value().to_bits(),
            s.get(&key).unwrap().value().to_bits()
        );
    }
}

#[test]
fn decimals_and_measured_values_are_written_as_before() {
    let mut s = Settings::DEFAULT;
    s.set("constants.gravitational_constant", Measured::exact(0.1))
        .unwrap();
    s.set("constants.planck_constant", Measured::exact(6.91))
        .unwrap();
    s.set(
        "constants.boltzmann_constant",
        Measured::new(1.0 / 3.0, 0.5).unwrap(),
    )
    .unwrap();
    let text = s.yaml().to_string();
    assert!(text.contains("gravitational_constant: 0.1  #"), "{text}");
    assert!(text.contains("planck_constant: 6.91  #"), "{text}");
    assert!(
        text.contains("boltzmann_constant: 0.3333333333333333  #"),
        "{text}"
    );
    assert!(text.contains("boltzmann_constant_sd: 0.5  #"), "{text}");
    assert_eq!(Settings::from_yaml(&text).unwrap(), s);
    assert!(
        Settings::DEFAULT
            .yaml()
            .to_string()
            .contains("stefan_boltzmann_constant: 0.00000005670374419184429")
    );
}

fn run_check(args: &[&str]) -> (bool, String) {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("python3")
        .arg("-I")
        .arg(format!("{root}/tools/check_exact_numbers.py"))
        .args(args)
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn the_check_self_test_passes() {
    let (ok, out) = run_check(&["--self-test"]);
    assert!(ok, "{out}");
}

#[test]
fn the_check_names_file_line_and_literal() {
    let dir = std::env::temp_dir().join(format!("exact_check_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("sample.rs");
    fs::write(
        &file,
        "pub fn third() -> f64 {\n    0.3333333333333333\n}\n",
    )
    .unwrap();
    let path = file.to_str().unwrap();
    let (ok, out) = run_check(&["--file", path]);
    assert!(!ok);
    assert!(
        out.contains(path) && out.contains(":2:") && out.contains("0.3333333333333333"),
        "{out}"
    );
    fs::write(
        &file,
        "pub fn third() -> f64 {\n    0.3333333333333333 // exact-ok: a test of the check\n}\n",
    )
    .unwrap();
    assert!(run_check(&["--file", path]).0);
    let _ = fs::remove_file(&file);
    let _ = fs::remove_dir(&dir);
}
