//! A test of the repository: it reads the data files of `spec/` and compares them with the code.

use ricemath_geotech::config::ConfigErrorKind;
use ricemath_geotech::settings::{Settings, named_set_value};
use std::fs;

fn rows(path: &str) -> Vec<Vec<String>> {
    let text = fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .skip(usize::from(!path.contains("config_cases")))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

#[test]
fn constants_equal_their_rows() {
    let rows = rows("spec/constants.tsv");
    assert_eq!(rows.len(), 6);
    for r in &rows {
        let m = named_set_value(&r[0], &r[1]).unwrap_or_else(|| panic!("no value for {}", r[1]));
        assert_eq!(m.value(), r[2].parse::<f64>().unwrap(), "value of {}", r[1]);
        assert_eq!(m.std_dev(), r[3].parse::<f64>().unwrap(), "sd of {}", r[1]);
        let key = format!("constants.{}", r[1]);
        assert_eq!(Settings::DEFAULT.get(&key), Some(m));
    }
}

#[test]
fn settings_info_equals_its_rows() {
    let rows = rows("spec/settings.tsv");
    let info = Settings::info();
    assert_eq!(rows.len(), info.len());
    for (r, i) in rows.iter().zip(info) {
        assert_eq!(r[0], i.key);
        assert_eq!(r[4], i.unit);
        assert_eq!(r[7], i.citation);
        assert_eq!(r[8], i.locator);
        assert_eq!(r[9], i.text);
    }
}

#[test]
fn shipped_sets_equal_their_rows() {
    let rows = rows("spec/calibrations/shipped.tsv");
    assert_eq!(rows.len(), 46);
    for r in &rows {
        let m = named_set_value(&r[0], &r[1]).unwrap_or_else(|| panic!("no value for {}", r[1]));
        let want: f64 = r[2].parse().unwrap();
        assert_eq!(m.value(), want, "{} {}", r[0], r[1]);
        assert_eq!(m.std_dev(), r[3].parse::<f64>().unwrap());
    }
}

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\t", "\t")
}

fn kind(name: &str) -> ConfigErrorKind {
    match name {
        "UnknownKey" => ConfigErrorKind::UnknownKey,
        "UnknownSet" => ConfigErrorKind::UnknownSet,
        "BadNumber" => ConfigErrorKind::BadNumber,
        "OutOfRange" => ConfigErrorKind::OutOfRange,
        "NegativeStdDev" => ConfigErrorKind::NegativeStdDev,
        "BadSyntax" => ConfigErrorKind::BadSyntax,
        "TooDeep" => ConfigErrorKind::TooDeep,
        "DuplicateKey" => ConfigErrorKind::DuplicateKey,
        "DuplicateSection" => ConfigErrorKind::DuplicateSection,
        "NotSupported" => ConfigErrorKind::NotSupported,
        other => panic!("unknown kind {other}"),
    }
}

#[test]
fn config_cases_give_their_results() {
    let cases = rows("spec/config_cases.tsv");
    assert!(cases.len() >= 41);
    for c in &cases {
        let (id, form, text, expect) = (&c[0], &c[1], unescape(&c[2]), &c[3]);
        let mut s = Settings::DEFAULT;
        let got = if form == "yaml" {
            s.apply_yaml(&text)
        } else {
            s.apply_env_text(&text)
        };
        let words: Vec<&str> = expect.split(' ').collect();
        match (words[0], got) {
            ("ok", Ok(n)) => assert_eq!(n, words[1].parse::<usize>().unwrap(), "{id}"),
            ("error", Err(e)) => {
                assert_eq!(e.kind, kind(words[1]), "{id}");
                assert_eq!(e.line, words[2].parse::<u32>().unwrap(), "{id}");
                assert!(
                    e.start <= e.end && (e.end as usize) <= text.len(),
                    "{id} span"
                );
            }
            (_, other) => panic!("{id}: expected {expect}, got {other:?}"),
        }
        for check in c
            .get(4)
            .map_or("", String::as_str)
            .split(';')
            .filter(|x| !x.is_empty())
        {
            let (key, vs) = check.split_once('=').unwrap();
            let (v, sd) = vs.split_once(' ').unwrap();
            let m = s.get(key).unwrap();
            assert_eq!(m.value(), v.parse::<f64>().unwrap(), "{id} {key}");
            assert_eq!(m.std_dev(), sd.parse::<f64>().unwrap(), "{id} {key} sd");
        }
    }
}
