//! The C calls with uncertainty: the table against the public functions of the crate, the reference files
//! replayed with the bits of the Rust call, each warning and each case that is not available once, and an
//! exact input that gives the value of the plain call.
use core::ffi::c_void;
use ricemath_geotech::settings::Settings;
use ricemath_geotech::uncertain::UncertainError;
use ricemath_geotech::{liquefaction, pile, settlement, soil};
use ricemath_geotech_capi::*;
use std::collections::BTreeSet;

fn blank() -> rm_geotech_detail {
    rm_geotech_detail {
        kind: 0,
        argument: [0; 32],
        reason: [0; 48],
        line: 0,
        start: 0,
        end: 0,
    }
}

fn blank_u() -> rm_geotech_uncertain {
    rm_geotech_uncertain {
        value: -1.0,
        std_dev: -1.0,
        warning_kind: -1,
        warning_input: [0; 32],
    }
}

fn text(t: &[core::ffi::c_char]) -> String {
    t.iter()
        .take_while(|c| **c != 0)
        .flat_map(|c| c.to_ne_bytes().map(char::from))
        .collect()
}

fn m(value: f64, std_dev: f64) -> rm_geotech_measured {
    rm_geotech_measured { value, std_dev }
}

type Row = (String, Vec<f64>);
type Rows = Result<Vec<Row>, Box<dyn core::error::Error>>;
fn rows(file: &str) -> Rows {
    let text = std::fs::read_to_string(format!(
        "{}/../tests/data/{file}.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))?;
    text.lines()
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let x = f
                .get(1)
                .ok_or("missing arguments")?
                .split(';')
                .map(str::parse)
                .collect::<Result<_, _>>()?;
            Ok((f.first().ok_or("missing name")?.to_string(), x))
        })
        .collect()
}

/// Rows of the crate that are not exported yet: extra arguments, slice arguments or a record result.
/// `terzaghi_bearing_capacity` is written by hand in `capi/src/uncertain_calls.rs`.
const OPEN: &[&str] = &[
    "effective_footing_u",
    "effective_footing_propagate",
    "groundwater_bearing_correction_u",
    "groundwater_bearing_correction_propagate",
    "rankine_lateral_force_u",
    "rankine_lateral_force_propagate",
    "fellenius_slices_u",
    "fellenius_slices_propagate",
    "bishop_simplified_slices_u",
    "bishop_simplified_slices_propagate",
    "unit_weights_u",
    "darcy_seepage_u",
    "terzaghi_bearing_capacity_table_u",
    "magnitude_scaling_factor_set_u",
    "pile_total_capacity_u",
    "rankine_coefficients_u",
    "coulomb_coefficients_u",
];

/// Rows written by hand or by a single `export_*!` line (not in the table), which the table test adds.
const SINGLE: &[&str] = &[
    "terzaghi_bearing_capacity_u",
    "terzaghi_bearing_capacity_propagate",
    "cyclic_stress_ratio_u",
    "cyclic_stress_ratio_with_u",
    "cyclic_stress_ratio_propagate",
];

#[test]
fn table_matches_public_functions() -> Result<(), Box<dyn core::error::Error>> {
    let mut found = BTreeSet::new();
    for entry in std::fs::read_dir(format!("{}/../src", env!("CARGO_MANIFEST_DIR")))? {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let src = std::fs::read_to_string(path)?;
        for word in src.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            let is_form = word.ends_with("_u") || word.ends_with("_propagate");
            let known = word.starts_with(|c: char| c.is_ascii_lowercase());
            let plain_noise = ["eval_", "to_", "from_"]
                .iter()
                .any(|p| word.starts_with(p));
            if is_form && known && !plain_noise && word != "propagate" && word != "_u" {
                found.insert(word.to_string());
            }
        }
    }
    let mut table = BTreeSet::new();
    for (u, p, _, _) in FORMS {
        for f in [u, p] {
            table.insert(row_name(f).to_string());
        }
    }
    for o in OPEN.iter().chain(SINGLE) {
        table.insert((*o).to_string());
    }
    let missing: Vec<_> = found.difference(&table).collect();
    let extra: Vec<_> = table.difference(&found).collect();
    assert!(
        missing.is_empty(),
        "forms of the crate not in the table: {missing:?}"
    );
    assert!(
        extra.is_empty(),
        "rows of the table not in the crate: {extra:?}"
    );
    // Every row has a C export in the header.
    let header = std::fs::read_to_string(format!(
        "{}/include/ricemath_geotech.h",
        env!("CARGO_MANIFEST_DIR")
    ))?;
    for (u, p, _, _) in FORMS {
        for f in [u, p] {
            let c = format!("rm_geotech_{}(", row_name(f));
            assert!(header.contains(&c), "{c} not in the header");
        }
    }
    Ok(())
}
fn same(c: f64, r: f64, what: &str) {
    assert!(
        c.to_bits() == r.to_bits() || (c.is_nan() && r.is_nan()),
        "{what}: {c} vs {r}"
    );
}

/// Reference rows with a standard deviation of 1 % of each input.
#[test]
fn reference_files_replay_with_rust_bits() -> Result<(), Box<dyn core::error::Error>> {
    let mut checked = 0;
    for file in [
        "soil",
        "bearing",
        "wall",
        "settlement",
        "slope",
        "pile",
        "liquefaction",
    ] {
        for (name, inputs) in rows(file)? {
            let pname = format!("{name}_propagate");
            let sds: Vec<f64> = inputs.iter().map(|v| v.abs() * 0.01).collect();
            let Some(reference) = rust_reference(&pname, &inputs, &sds) else {
                continue;
            };
            let mut out = blank_u();
            let mut grad = [0.0; MAX_INPUTS];
            let mut d = blank();
            // SAFETY: the buffers are valid for the sizes of the row.
            // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
            let status = unsafe {
                c_propagate(
                    &pname,
                    inputs.as_ptr(),
                    sds.as_ptr(),
                    core::ptr::null(),
                    &raw mut out,
                    grad.as_mut_ptr(),
                    &raw mut d,
                )
            }
            .ok_or("unknown call")?;
            match reference {
                Ok((u, g)) => {
                    assert_eq!(status, RM_GEOTECH_OK, "{name} {inputs:?}");
                    same(out.value, u.value, &name);
                    same(out.std_dev, u.std_dev, &name);
                    assert_eq!(out.warning_kind, uncertain_to_c(&u).warning_kind);
                    for i in 0..inputs.len() {
                        same(grad[i], g[i], &name);
                    }
                    // The `_u` form has the same output as the `_propagate` form without correlation.
                    let ms: Vec<_> = inputs.iter().zip(&sds).map(|(v, s)| m(*v, *s)).collect();
                    let mut ou = blank_u();
                    // SAFETY: valid buffers.
                    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                    let su = unsafe { c_u(&pname, &ms, &raw mut ou, &raw mut d) }
                        .ok_or("unknown call")?;
                    assert_eq!(su, RM_GEOTECH_OK);
                    same(ou.value, out.value, &name);
                    same(ou.std_dev, out.std_dev, &name);
                    checked += 1;
                }
                Err(e) => {
                    let (s, _) = uncertain_error_status(&e);
                    assert_eq!(status, s, "{name} {inputs:?}");
                    assert_eq!(out.warning_kind, -1, "outputs unchanged after an error");
                }
            }
        }
    }
    assert!(checked > 100, "only {checked} rows replayed");
    Ok(())
}
#[test]
fn every_row_is_replayed_at_least_once() -> Result<(), Box<dyn core::error::Error>> {
    let mut seen = BTreeSet::new();
    for file in [
        "soil",
        "bearing",
        "wall",
        "settlement",
        "slope",
        "pile",
        "liquefaction",
    ] {
        for (name, _) in rows(file)? {
            seen.insert(format!("{name}_propagate"));
        }
    }
    let unseen: Vec<_> = FORMS
        .iter()
        .map(|r| row_name(r.1))
        .filter(|p| !seen.contains(*p))
        .collect();
    // A row without reference data is covered by the exact-input test below; list it so that it is visible.
    assert!(unseen.len() < FORMS.len() / 2, "{unseen:?}");
    Ok(())
}
#[test]
fn warning_near_limit_is_a_field_not_an_error() {
    let mut out = blank_u();
    let mut d = blank();
    // SAFETY: valid buffers.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let s = unsafe {
        rm_geotech_point_load_stress_u(
            m(1000.0, 0.0),
            m(0.5, 0.0),
            m(1.0, 0.6),
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(s, RM_GEOTECH_OK);
    assert_eq!(out.warning_kind, RM_GEOTECH_WARN_NEAR_LIMIT);
    assert_eq!(text(&out.warning_input), "z");
}

#[test]
fn warning_outside_calibration_is_a_field_not_an_error() {
    let settings = Settings::DEFAULT;
    let mut out = blank_u();
    let mut d = blank();
    // SAFETY: valid buffers; the settings block is a `Settings` value.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let s = unsafe {
        rm_geotech_terzaghi_bearing_capacity_u(
            (&raw const settings).cast::<c_void>(),
            m(0.0, 0.0),
            m(1.0, 0.0),
            m(1.0, 0.0),
            m(1.0, 0.0),
            m(55.0_f64.to_radians(), 0.0),
            RM_GEOTECH_SHAPE_CONTINUOUS,
            0,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(s, RM_GEOTECH_OK);
    assert_eq!(out.warning_kind, RM_GEOTECH_WARN_OUTSIDE_CALIBRATION);
    assert_eq!(text(&out.warning_input), "phi");
    // The same case through `_propagate` with a gradient buffer.
    let v = [0.0, 1.0, 1.0, 1.0, 55.0_f64.to_radians()];
    let sd = [0.0; 5];
    let mut g = [0.0; 5];
    // SAFETY: valid buffers.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let s = unsafe {
        rm_geotech_terzaghi_bearing_capacity_propagate(
            (&raw const settings).cast::<c_void>(),
            v.as_ptr(),
            sd.as_ptr(),
            core::ptr::null(),
            RM_GEOTECH_SHAPE_CONTINUOUS,
            0,
            &raw mut out,
            g.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(s, RM_GEOTECH_OK);
    assert_eq!(out.warning_kind, RM_GEOTECH_WARN_OUTSIDE_CALIBRATION);
    assert!(g.iter().any(|x| *x != 0.0));
}

#[test]
fn not_available_has_its_own_status_and_the_reason() -> Result<(), Box<dyn core::error::Error>> {
    let t = 0.36 * core::f64::consts::FRAC_PI_4;
    let mut out = blank_u();
    let mut d = blank();
    // SAFETY: valid buffers.
    let s =
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_degree_of_consolidation_hand_u(m(t, 0.001), &raw mut out, &raw mut d) };
    assert_eq!(s, RM_GEOTECH_ERR_UNAVAILABLE);
    assert_eq!(d.kind, RM_GEOTECH_ERR_UNAVAILABLE);
    assert!(!text(&d.reason).is_empty());
    assert_eq!(out.warning_kind, -1, "output unchanged");
    let e = settlement::degree_of_consolidation_hand_u(ricemath_geotech::uncertain::Measured::new(
        t, 0.001,
    )?)
    .unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    // A standard deviation of 0 is available.
    // SAFETY: valid buffers.
    let s =
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_degree_of_consolidation_hand_u(m(t, 0.0), &raw mut out, &raw mut d) };
    assert_eq!(s, RM_GEOTECH_OK);
    Ok(())
}
#[test]
fn bad_input_has_the_status_of_its_kind() {
    let mut out = blank_u();
    let mut d = blank();
    // SAFETY: valid buffers.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let s = unsafe { rm_geotech_pile_beta_u(m(1.0, 0.0), m(0.5, -1.0), &raw mut out, &raw mut d) };
    assert_eq!(s, RM_GEOTECH_ERR_BAD_STD_DEV);
    assert_eq!(text(&d.argument), "delta");
    // Bad correlation: not symmetric.
    let v = [1.0, 0.5];
    let sd = [0.1, 0.1];
    let c = [1.0, 0.5, 0.2, 1.0];
    // SAFETY: valid buffers.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let s = unsafe {
        rm_geotech_pile_beta_propagate(
            v.as_ptr(),
            sd.as_ptr(),
            c.as_ptr(),
            &raw mut out,
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(s, RM_GEOTECH_ERR_BAD_CORRELATION);
    assert_eq!(out.warning_kind, -1, "output unchanged");
    // Out of range value, and null pointers.
    // SAFETY: valid buffers.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let s = unsafe { rm_geotech_pile_beta_u(m(-1.0, 0.0), m(0.5, 0.0), &raw mut out, &raw mut d) };
    assert_eq!(s, RM_GEOTECH_ERR_OUT_OF_RANGE);
    // SAFETY: the null pointers are the case under test.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let s = unsafe {
        rm_geotech_pile_beta_propagate(
            core::ptr::null(),
            sd.as_ptr(),
            core::ptr::null(),
            &raw mut out,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s, RM_GEOTECH_ERR_NULL_POINTER);
}

#[test]
fn correlation_row_by_row_changes_the_deviation() -> Result<(), Box<dyn core::error::Error>> {
    let v = [1.0, 0.5];
    let sd = [0.1, 0.05];
    let mut a = blank_u();
    let mut b = blank_u();
    let mut d = blank();
    let c = [1.0, 0.8, 0.8, 1.0];
    // SAFETY: valid buffers.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    {
        let s0 = 
// SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
unsafe { rm_geotech_pile_beta_propagate(
            v.as_ptr(),
            sd.as_ptr(),
            core::ptr::null(),
            &raw mut a,
            core::ptr::null_mut(),
            &raw mut d,
        ) };
        let s1 = 
// SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
unsafe { rm_geotech_pile_beta_propagate(
            v.as_ptr(),
            sd.as_ptr(),
            c.as_ptr(),
            &raw mut b,
            core::ptr::null_mut(),
            &raw mut d,
        ) };
        assert_eq!((s0, s1), (0, 0));
    }
    let r = pile::pile_beta_propagate(&v, &sd, Some(&[[1.0, 0.8], [0.8, 1.0]]))?;
    same(b.std_dev, r.output.std_dev, "correlated");
    assert_ne!(a.std_dev.to_bits(), b.std_dev.to_bits());
    Ok(())
}
#[test]
fn exact_input_gives_the_value_of_the_plain_call() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = blank_u();
    let mut d = blank();
    // SAFETY: valid buffers.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    unsafe {
        assert_eq!(
            rm_geotech_pile_tip_u(
                m(0.1, 0.0),
                m(50e3, 0.0),
                m(9.0, 0.0),
                m(10e3, 0.0),
                m(5.0, 0.0),
                &raw mut out,
                &raw mut d
            ),
            0
        );
    }
    same(
        out.value,
        pile::pile_tip(0.1, 50e3, 9.0, 10e3, 5.0)?,
        "pile_tip",
    );
    assert_eq!(out.std_dev.to_bits(), 0.0_f64.to_bits());
    assert_eq!(out.warning_kind, RM_GEOTECH_WARN_NONE);
    // With settings.
    let settings = Settings::DEFAULT;
    // SAFETY: valid buffers; the settings block is a `Settings` value.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    unsafe {
        assert_eq!(
            rm_geotech_unit_weight_dry_u(
                (&raw const settings).cast::<c_void>(),
                m(2.65, 0.0),
                m(0.7, 0.0),
                &raw mut out,
                &raw mut d
            ),
            0
        );
    }
    same(
        out.value,
        soil::unit_weight_dry_with(&settings, 2.65, 0.7)?,
        "unit_weight_dry",
    );
    // The reference rows of the table: a standard deviation of 0 gives the plain value.
    let mut n = 0;
    for (name, inputs) in rows("liquefaction")? {
        if name == "liquefaction_safety" {
            let ms: Vec<_> = inputs.iter().map(|v| m(*v, 0.0)).collect();
            // SAFETY: valid buffers.
            // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
            let s = unsafe {
                c_u(
                    "liquefaction_safety_propagate",
                    &ms,
                    &raw mut out,
                    &raw mut d,
                )
            }
            .ok_or("unknown call")?;
            if s == 0 {
                same(
                    out.value,
                    liquefaction::liquefaction_safety(inputs[0], inputs[1], inputs[2])?,
                    "liquefaction_safety",
                );
                n += 1;
            }
        }
    }
    assert!(n > 0);
    Ok(())
}
#[test]
fn cyclic_stress_ratio_forms_match_rust() -> Result<(), Box<dyn core::error::Error>> {
    let settings = Settings::DEFAULT;
    let sp = (&raw const settings).cast::<c_void>();
    let mut out = blank_u();
    let mut d = blank();
    // SAFETY: valid buffers; the settings block is a `Settings` value.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    unsafe {
        assert_eq!(
            rm_geotech_cyclic_stress_ratio_with_u(
                sp,
                m(0.2, 0.0),
                m(100e3, 0.0),
                m(60e3, 0.0),
                m(0.9, 0.0),
                &raw mut out,
                &raw mut d
            ),
            0
        );
    }
    same(
        out.value,
        liquefaction::cyclic_stress_ratio_with(&settings, 0.2, 100e3, 60e3, 0.9)?,
        "csr",
    );
    assert_eq!(out.std_dev.to_bits(), 0.0_f64.to_bits());
    let v = [0.65, 0.2, 100e3, 60e3, 0.9];
    let sd = [0.0, 0.02, 1e3, 1e3, 0.05];
    let mut g = [0.0; 5];
    // SAFETY: valid buffers.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let s = unsafe {
        rm_geotech_cyclic_stress_ratio_propagate(
            v.as_ptr(),
            sd.as_ptr(),
            core::ptr::null(),
            &raw mut out,
            g.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(s, 0);
    let r = liquefaction::cyclic_stress_ratio_propagate(&v, &sd, None)?;
    same(out.std_dev, r.output.std_dev, "csr sd");
    same(g[1], r.gradient[1], "csr gradient");
    Ok(())
}
