//! The C calls of the modules settlement, slope, pile and liquefaction: the reference files
//! (tests/data/*.tsv) through the exports give the bits of the Rust calls; each call has an invalid input;
//! a changed setting changes a `_with` result as in Rust.
use core::ffi::c_void;
use ricemath_geotech::settings::Settings;
use ricemath_geotech::slope::{self, Slice};
use ricemath_geotech::{liquefaction, pile, settlement};
use ricemath_geotech_capi::*;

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

fn same(c: f64, r: f64, what: &str) {
    assert!(
        c.to_bits() == r.to_bits() || (c.is_nan() && r.is_nan()),
        "{what}: {c} vs {r}"
    );
}

/// The C export and the Rust function on the same inputs: equal bits and an equal status.
macro_rules! both {
    ($c:path, $r:path, $x:expr, [$($i:literal),+]) => {{
        let mut out = f64::NAN;
        let mut d = blank();
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        let st = unsafe { $c($(*$x.get($i).ok_or("missing argument")?,)+ &raw mut out, &raw mut d) };
        let want = $r($(*$x.get($i).ok_or("missing argument")?),+).unwrap();
        assert_eq!(st, RM_GEOTECH_OK, "{} {:?}", stringify!($c), $x);
        same(out, want, stringify!($c));
        want
    }};
}

/// One invalid input (NaN in each argument): a status, and the output is unchanged.
macro_rules! invalid {
    ($c:path, $n:tt) => {{
        let mut out = 12345.0_f64;
        let mut d = blank();
        let args = [f64::NAN; $n];
        let st = invalid!(@call $c, args, out, d, $n);
        invalid_status(st, out, d.kind, stringify!($c));
    }};
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    (@call $c:path, $a:ident, $o:ident, $d:ident, 1) => {
 // SAFETY: arguments are values and the output pointers refer to live locals.
 unsafe { $c($a[0], &raw mut $o, &raw mut $d) } };
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    (@call $c:path, $a:ident, $o:ident, $d:ident, 2) => {
 // SAFETY: arguments are values and the output pointers refer to live locals.
 unsafe { $c($a[0], $a[1], &raw mut $o, &raw mut $d) } };
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    (@call $c:path, $a:ident, $o:ident, $d:ident, 3) => {
 // SAFETY: arguments are values and the output pointers refer to live locals.
 unsafe { $c($a[0], $a[1], $a[2], &raw mut $o, &raw mut $d) } };
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    (@call $c:path, $a:ident, $o:ident, $d:ident, 4) => {
 // SAFETY: arguments are values and the output pointers refer to live locals.
 unsafe { $c($a[0], $a[1], $a[2], $a[3], &raw mut $o, &raw mut $d) } };
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    (@call $c:path, $a:ident, $o:ident, $d:ident, 5) => {
 // SAFETY: arguments are values and the output pointers refer to live locals.
 unsafe { $c($a[0], $a[1], $a[2], $a[3], $a[4], &raw mut $o, &raw mut $d) } };
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    (@call $c:path, $a:ident, $o:ident, $d:ident, 6) => {
 // SAFETY: arguments are values and the output pointers refer to live locals.
 unsafe { $c($a[0], $a[1], $a[2], $a[3], $a[4], $a[5], &raw mut $o, &raw mut $d) } };
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    (@call $c:path, $a:ident, $o:ident, $d:ident, 7) => {
 // SAFETY: arguments are values and the output pointers refer to live locals.
 unsafe { $c($a[0], $a[1], $a[2], $a[3], $a[4], $a[5], $a[6], &raw mut $o, &raw mut $d) } };
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    (@call $c:path, $a:ident, $o:ident, $d:ident, 8) => {
 // SAFETY: arguments are values and the output pointers refer to live locals.
 unsafe { $c($a[0], $a[1], $a[2], $a[3], $a[4], $a[5], $a[6], $a[7], &raw mut $o, &raw mut $d) } };
}

fn to_c(s: &[Slice]) -> Vec<rm_geotech_slice> {
    s.iter()
        .map(|s| rm_geotech_slice {
            weight: s.weight,
            width: s.width,
            alpha: s.alpha,
            u: s.u,
            c: s.c,
            phi: s.phi,
        })
        .collect()
}

fn slices_of(x: &[f64]) -> Result<Vec<Slice>, &'static str> {
    x.chunks(6)
        .map(|c| {
            let [weight, width, alpha, u, c, phi] = c else {
                return Err("incomplete slice fixture");
            };
            Ok(Slice {
                weight: *weight,
                width: *width,
                alpha: *alpha,
                u: *u,
                c: *c,
                phi: *phi,
            })
        })
        .collect()
}

#[test]
fn settlement_reference_rows_through_the_exports() -> Result<(), Box<dyn core::error::Error>> {
    let mut n = 0;
    for (name, x) in rows("settlement")? {
        match name.as_str() {
            _ if SCALAR_CASES_3.iter().any(|(key, _)| *key == name) => {
                let (_, call) = SCALAR_CASES_3
                    .iter()
                    .find(|(key, _)| *key == name)
                    .ok_or("missing scalar case")?;
                call(&x)?;
            }

            _ => continue,
        }
        n += 1;
    }
    assert!(n >= 40, "rows replayed: {n}");
    Ok(())
}
#[test]
fn slope_pile_liquefaction_reference_rows_through_the_exports()
-> Result<(), Box<dyn core::error::Error>> {
    let mut n = 0;
    for (name, x) in rows("slope")? {
        match name.as_str() {
            _ if SCALAR_CASES_2.iter().any(|(key, _)| *key == name) => {
                let (_, call) = SCALAR_CASES_2
                    .iter()
                    .find(|(key, _)| *key == name)
                    .ok_or("missing scalar case")?;
                call(&x)?;
            }

            _ => continue,
        }
        n += 1;
    }
    for (name, x) in rows("pile")? {
        match name.as_str() {
            _ if SCALAR_CASES_1.iter().any(|(key, _)| *key == name) => {
                let (_, call) = SCALAR_CASES_1
                    .iter()
                    .find(|(key, _)| *key == name)
                    .ok_or("missing scalar case")?;
                call(&x)?;
            }

            _ => continue,
        }
        n += 1;
    }
    let s = Settings::DEFAULT;
    for (name, x) in rows("liquefaction")? {
        match name.as_str() {
            _ if SCALAR_CASES_0.iter().any(|(key, _)| *key == name) => {
                let (_, call) = SCALAR_CASES_0
                    .iter()
                    .find(|(key, _)| *key == name)
                    .ok_or("missing scalar case")?;
                call(&x)?;
            }

            // the first input is the equivalent stress fraction (the default 0.65)
            "cyclic_stress_ratio" => {
                assert_eq!(*x.get(0).ok_or("missing fixture input")?, 0.65);
                both!(
                    rm_geotech_cyclic_stress_ratio,
                    liquefaction::cyclic_stress_ratio,
                    x,
                    [1, 2, 3, 4]
                );
                let mut out = f64::NAN;
                let mut d = blank();
                // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                let st = unsafe {
                    rm_geotech_cyclic_stress_ratio_with(
                        core::ptr::from_ref(&s).cast::<c_void>(),
                        *x.get(1).ok_or("missing fixture input")?,
                        *x.get(2).ok_or("missing fixture input")?,
                        *x.get(3).ok_or("missing fixture input")?,
                        *x.get(4).ok_or("missing fixture input")?,
                        &raw mut out,
                        &raw mut d,
                    )
                };
                assert_eq!(st, RM_GEOTECH_OK);
                same(
                    out,
                    liquefaction::cyclic_stress_ratio_with(
                        &s,
                        *x.get(1).ok_or("missing fixture input")?,
                        *x.get(2).ok_or("missing fixture input")?,
                        *x.get(3).ok_or("missing fixture input")?,
                        *x.get(4).ok_or("missing fixture input")?,
                    )?,
                    "csr_with",
                );
            }
            _ => continue,
        }
        n += 1;
    }
    assert!(n >= 25, "rows replayed: {n}");
    Ok(())
}
#[test]
fn slice_rows_through_the_exports() -> Result<(), Box<dyn core::error::Error>> {
    let mut n = 0;
    for (name, x) in rows("slices")? {
        match name.as_str() {
            "fellenius_slices" | "bishop_simplified_slices" => {
                let rs = slices_of(&x)?;
                let cs = to_c(&rs);
                let mut d = blank();
                if name == "fellenius_slices" {
                    let mut out = f64::NAN;
                    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                    let st = unsafe {
                        rm_geotech_fellenius_slices(cs.as_ptr(), cs.len(), &raw mut out, &raw mut d)
                    };
                    assert_eq!(st, RM_GEOTECH_OK);
                    same(out, slope::fellenius_slices(&rs)?, "fellenius");
                } else {
                    let mut o = rm_geotech_bishop_outcome {
                        factor: f64::NAN,
                        iterations: 0,
                        converged: 9,
                        low_m_a: 9,
                    };
                    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                    let st = unsafe {
                        rm_geotech_bishop_simplified_slices(
                            cs.as_ptr(),
                            cs.len(),
                            100,
                            1e-13,
                            &raw mut o,
                            &raw mut d,
                        )
                    };
                    assert_eq!(st, RM_GEOTECH_OK);
                    let want = slope::bishop_simplified_slices(&rs, 100, 1e-13)?;
                    same(o.factor, want.factor, "bishop");
                    assert_eq!(o.iterations, want.iterations);
                    assert_eq!(o.converged, i32::from(want.converged));
                    assert_eq!(o.low_m_a, i32::from(want.low_m_a));
                }
            }
            "circle_fellenius" | "circle_bishop" => {
                let k = x
                    .get(11)
                    .ok_or("missing fixture input")?
                    .to_string()
                    .parse::<usize>()?;
                let mut rs = vec![Slice::default(); k];
                slope::circle_slices(
                    *x.get(0).ok_or("missing fixture input")?,
                    *x.get(1).ok_or("missing fixture input")?,
                    *x.get(2).ok_or("missing fixture input")?,
                    *x.get(3).ok_or("missing fixture input")?,
                    *x.get(4).ok_or("missing fixture input")?,
                    *x.get(5).ok_or("missing fixture input")?,
                    *x.get(6).ok_or("missing fixture input")?,
                    *x.get(7).ok_or("missing fixture input")?,
                    *x.get(8).ok_or("missing fixture input")?,
                    *x.get(9).ok_or("missing fixture input")?,
                    *x.get(10).ok_or("missing fixture input")?,
                    &mut rs,
                )?;
                let mut cs = vec![rm_geotech_slice::default(); k];
                let mut d = blank();
                // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                let st = unsafe {
                    rm_geotech_circle_slices(
                        *x.get(0).ok_or("missing fixture input")?,
                        *x.get(1).ok_or("missing fixture input")?,
                        *x.get(2).ok_or("missing fixture input")?,
                        *x.get(3).ok_or("missing fixture input")?,
                        *x.get(4).ok_or("missing fixture input")?,
                        *x.get(5).ok_or("missing fixture input")?,
                        *x.get(6).ok_or("missing fixture input")?,
                        *x.get(7).ok_or("missing fixture input")?,
                        *x.get(8).ok_or("missing fixture input")?,
                        *x.get(9).ok_or("missing fixture input")?,
                        *x.get(10).ok_or("missing fixture input")?,
                        cs.as_mut_ptr(),
                        k,
                        &raw mut d,
                    )
                };
                assert_eq!(st, RM_GEOTECH_OK);
                assert_eq!(cs, to_c(&rs));
            }
            _ => continue,
        }
        n += 1;
    }
    assert!(n >= 8, "rows replayed: {n}");
    Ok(())
}
#[test]
fn invalid_inputs_give_a_status_and_leave_the_output() -> Result<(), Box<dyn core::error::Error>> {
    invalid!(rm_geotech_point_load_stress, 3);
    invalid!(rm_geotech_line_load_stress, 3);
    invalid!(rm_geotech_strip_load_stress, 4);
    invalid!(rm_geotech_circular_load_stress, 3);
    invalid!(rm_geotech_circular_load_stress_at, 4);
    invalid!(rm_geotech_rectangular_corner_stress, 4);
    invalid!(rm_geotech_rectangular_load_stress, 6);
    invalid!(rm_geotech_primary_consolidation_settlement, 7);
    invalid!(rm_geotech_consolidation_time_factor, 3);
    invalid!(rm_geotech_degree_of_consolidation, 1);
    invalid!(rm_geotech_time_factor_from_degree, 1);
    invalid!(rm_geotech_degree_of_consolidation_at_depth, 2);
    invalid!(rm_geotech_degree_of_consolidation_hand, 1);
    invalid!(rm_geotech_immediate_elastic_settlement, 5);
    invalid!(rm_geotech_corner_influence_factor, 1);
    invalid!(rm_geotech_centre_influence_factor, 1);
    invalid!(rm_geotech_secondary_compression_settlement, 5);
    invalid!(rm_geotech_infinite_slope_safety, 5);
    invalid!(rm_geotech_infinite_slope_safety_water, 8);
    invalid!(rm_geotech_pile_alpha_side, 4);
    invalid!(rm_geotech_pile_beta, 2);
    invalid!(rm_geotech_pile_beta_side, 4);
    invalid!(rm_geotech_pile_tip, 5);
    invalid!(rm_geotech_pile_allowable_load, 2);
    invalid!(rm_geotech_pile_alpha_transition, 4);
    invalid!(rm_geotech_pile_block_capacity, 5);
    invalid!(rm_geotech_pile_group_capacity, 4);
    invalid!(rm_geotech_cyclic_stress_ratio, 4);
    invalid!(rm_geotech_magnitude_scaling_factor, 2);
    invalid!(rm_geotech_liquefaction_safety, 3);

    Ok(())
}
#[test]
fn invalid_with_and_set_inputs() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = 12345.0_f64;
    let mut d = blank();
    let s = Settings::DEFAULT;
    let sp = core::ptr::from_ref(&s).cast::<c_void>();
    // _with call: a null settings pointer, an invalid value
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_cyclic_stress_ratio_with(
                core::ptr::null(),
                0.2,
                1e5,
                6e4,
                0.9,
                &raw mut out,
                &raw mut d,
            )
        },
        RM_GEOTECH_ERR_NULL_POINTER
    );
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_cyclic_stress_ratio_with(
                sp,
                f64::NAN,
                1e5,
                6e4,
                0.9,
                &raw mut out,
                &raw mut d,
            )
        },
        RM_GEOTECH_OK
    );
    // a key of a set: an unknown key, a value outside the set, a null key
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = |m: f64, k: &str, o: &mut f64, d: &mut rm_geotech_detail| unsafe {
        rm_geotech_magnitude_scaling_factor_set(m, k.as_ptr().cast(), k.len(), o, d)
    };
    assert_eq!(
        st(6.0, "nope", &mut out, &mut d),
        RM_GEOTECH_ERR_CFG_UNKNOWN_SET
    );
    assert_ne!(st(8.0, "nceer_msf_upper", &mut out, &mut d), RM_GEOTECH_OK);
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_magnitude_scaling_factor_set(
                6.0,
                core::ptr::null(),
                3,
                &raw mut out,
                &raw mut d,
            )
        },
        RM_GEOTECH_ERR_NULL_POINTER
    );
    assert_eq!(st(6.0, "nceer_msf_lower", &mut out, &mut d), RM_GEOTECH_OK);
    same(
        out,
        liquefaction::magnitude_scaling_factor(6.0, -2.56)?,
        "msf set",
    );

    Ok(())
}
#[test]
fn invalid_slice_inputs() -> Result<(), Box<dyn core::error::Error>> {
    let mut d = blank();
    // slices: no slice, a null pointer, a bad Bishop limit, a bad circle
    let one = [rm_geotech_slice {
        weight: 100.0,
        width: 1.0,
        alpha: 0.4,
        u: 0.0,
        c: 0.0,
        phi: 0.5,
    }];
    let mut o = 12345.0_f64;
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_fellenius_slices(one.as_ptr(), 0, &raw mut o, &raw mut d) },
        RM_GEOTECH_OK
    );
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_fellenius_slices(core::ptr::null(), 1, &raw mut o, &raw mut d) },
        RM_GEOTECH_ERR_NULL_POINTER
    );
    let mut bo = rm_geotech_bishop_outcome {
        factor: 1.0,
        iterations: 7,
        converged: 7,
        low_m_a: 7,
    };
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_bishop_simplified_slices(one.as_ptr(), 1, 0, 1e-9, &raw mut bo, &raw mut d)
        },
        RM_GEOTECH_OK
    );
    assert_eq!((bo.iterations, bo.converged), (7, 7));
    assert_eq!(o, 12345.0);
    let mut buf = [rm_geotech_slice::default(); 4];
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_circle_slices(
                -5.0,
                0.6,
                3.0,
                9.0,
                9.5,
                -1.0,
                7.0,
                1.8e4,
                5e3,
                0.5,
                0.0,
                buf.as_mut_ptr(),
                4,
                &raw mut d,
            )
        },
        RM_GEOTECH_OK
    );
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_circle_slices(
                5.0,
                0.6,
                3.0,
                9.0,
                9.5,
                -1.0,
                7.0,
                1.8e4,
                5e3,
                0.5,
                0.0,
                core::ptr::null_mut(),
                4,
                &raw mut d,
            )
        },
        RM_GEOTECH_ERR_NULL_POINTER
    );
    // pile total: no pointer, a NaN side
    let nan = [f64::NAN];
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_pile_total_capacity(core::ptr::null(), 1, 1.0, &raw mut o, &raw mut d)
        },
        RM_GEOTECH_ERR_NULL_POINTER
    );
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_pile_total_capacity(nan.as_ptr(), 1, 1.0, &raw mut o, &raw mut d) }
            == RM_GEOTECH_OK,
        pile::pile_total_capacity(&nan, 1.0).is_ok()
    );
    let two = [1.0e5, 2.0e5];
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_pile_total_capacity(two.as_ptr(), 2, 5e4, &raw mut o, &raw mut d) },
        RM_GEOTECH_OK
    );
    same(o, pile::pile_total_capacity(&two, 5e4)?, "pile total");
    Ok(())
}
#[test]
fn a_changed_setting_changes_a_with_call_as_in_rust() -> Result<(), Box<dyn core::error::Error>> {
    let mut s = Settings::DEFAULT;
    let call = |s: &Settings| {
        let mut out = f64::NAN;
        let mut d = blank();
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        let st = unsafe {
            rm_geotech_cyclic_stress_ratio_with(
                core::ptr::from_ref(s).cast(),
                0.2,
                1e5,
                6e4,
                0.95,
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!(st, RM_GEOTECH_OK);
        out
    };
    let plain = call(&s);
    let mut plain_c = f64::NAN;
    let mut d = blank();
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_cyclic_stress_ratio(0.2, 1e5, 6e4, 0.95, &raw mut plain_c, &raw mut d)
        },
        RM_GEOTECH_OK
    );
    same(plain, plain_c, "default settings equal the plain call");
    let key = "equivalent_stress_fraction";
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe {
        rm_geotech_settings_set(
            core::ptr::from_mut(&mut s).cast(),
            key.as_ptr().cast(),
            key.len(),
            0.5,
            0.0,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_GEOTECH_OK);
    let changed = call(&s);
    assert_ne!(changed.to_bits(), plain.to_bits());
    same(
        changed,
        liquefaction::cyclic_stress_ratio_with(&s, 0.2, 1e5, 6e4, 0.95)?,
        "changed setting",
    );
    assert!((changed / plain - 0.5 / 0.65).abs() < 1e-12);
    Ok(())
}

type ScalarCase = (
    &'static str,
    fn(&[f64]) -> Result<f64, Box<dyn core::error::Error>>,
);
const SCALAR_CASES_0: &[ScalarCase] = &[
    ("magnitude_scaling_factor", |x| {
        Ok(both!(
            rm_geotech_magnitude_scaling_factor,
            liquefaction::magnitude_scaling_factor,
            x,
            [0, 1]
        ))
    }),
    ("liquefaction_safety", |x| {
        Ok(both!(
            rm_geotech_liquefaction_safety,
            liquefaction::liquefaction_safety,
            x,
            [0, 1, 2]
        ))
    }),
];

const SCALAR_CASES_1: &[ScalarCase] = &[
    ("pile_alpha_side", |x| {
        Ok(both!(
            rm_geotech_pile_alpha_side,
            pile::pile_alpha_side,
            x,
            [0, 1, 2, 3]
        ))
    }),
    ("pile_beta", |x| {
        Ok(both!(rm_geotech_pile_beta, pile::pile_beta, x, [0, 1]))
    }),
    ("pile_beta_side", |x| {
        Ok(both!(
            rm_geotech_pile_beta_side,
            pile::pile_beta_side,
            x,
            [0, 1, 2, 3]
        ))
    }),
    ("pile_tip", |x| {
        Ok(both!(
            rm_geotech_pile_tip,
            pile::pile_tip,
            x,
            [0, 1, 2, 3, 4]
        ))
    }),
    ("pile_allowable_load", |x| {
        Ok(both!(
            rm_geotech_pile_allowable_load,
            pile::pile_allowable_load,
            x,
            [0, 1]
        ))
    }),
    ("pile_alpha_transition", |x| {
        Ok(both!(
            rm_geotech_pile_alpha_transition,
            pile::pile_alpha_transition,
            x,
            [0, 1, 2, 3]
        ))
    }),
    ("pile_block_capacity", |x| {
        Ok(both!(
            rm_geotech_pile_block_capacity,
            pile::pile_block_capacity,
            x,
            [0, 1, 2, 3, 4]
        ))
    }),
    ("pile_group_capacity", |x| {
        Ok(both!(
            rm_geotech_pile_group_capacity,
            pile::pile_group_capacity,
            x,
            [0, 1, 2, 3]
        ))
    }),
];

const SCALAR_CASES_2: &[ScalarCase] = &[
    ("infinite_slope_safety", |x| {
        Ok(both!(
            rm_geotech_infinite_slope_safety,
            slope::infinite_slope_safety,
            x,
            [0, 1, 2, 3, 4]
        ))
    }),
    ("infinite_slope_safety_water", |x| {
        Ok(both!(
            rm_geotech_infinite_slope_safety_water,
            slope::infinite_slope_safety_water,
            x,
            [0, 1, 2, 3, 4, 5, 6, 7]
        ))
    }),
];

const SCALAR_CASES_3: &[ScalarCase] = &[
    ("point_load_stress", |x| {
        Ok(both!(
            rm_geotech_point_load_stress,
            settlement::point_load_stress,
            x,
            [0, 1, 2]
        ))
    }),
    ("line_load_stress", |x| {
        Ok(both!(
            rm_geotech_line_load_stress,
            settlement::line_load_stress,
            x,
            [0, 1, 2]
        ))
    }),
    ("strip_load_stress", |x| {
        Ok(both!(
            rm_geotech_strip_load_stress,
            settlement::strip_load_stress,
            x,
            [0, 1, 2, 3]
        ))
    }),
    ("circular_load_stress", |x| {
        Ok(both!(
            rm_geotech_circular_load_stress,
            settlement::circular_load_stress,
            x,
            [0, 1, 2]
        ))
    }),
    ("circular_load_stress_at", |x| {
        Ok(both!(
            rm_geotech_circular_load_stress_at,
            settlement::circular_load_stress_at,
            x,
            [0, 1, 2, 3]
        ))
    }),
    ("rectangular_corner_stress", |x| {
        Ok(both!(
            rm_geotech_rectangular_corner_stress,
            settlement::rectangular_corner_stress,
            x,
            [0, 1, 2, 3]
        ))
    }),
    ("rectangular_load_stress", |x| {
        Ok(both!(
            rm_geotech_rectangular_load_stress,
            settlement::rectangular_load_stress,
            x,
            [0, 1, 2, 3, 4, 5]
        ))
    }),
    ("primary_consolidation_settlement", |x| {
        Ok(both!(
            rm_geotech_primary_consolidation_settlement,
            settlement::primary_consolidation_settlement,
            x,
            [0, 1, 2, 3, 4, 5, 6]
        ))
    }),
    ("consolidation_time_factor", |x| {
        Ok(both!(
            rm_geotech_consolidation_time_factor,
            settlement::consolidation_time_factor,
            x,
            [0, 1, 2]
        ))
    }),
    ("degree_of_consolidation", |x| {
        Ok(both!(
            rm_geotech_degree_of_consolidation,
            settlement::degree_of_consolidation,
            x,
            [0]
        ))
    }),
    ("time_factor_from_degree", |x| {
        Ok(both!(
            rm_geotech_time_factor_from_degree,
            settlement::time_factor_from_degree,
            x,
            [0]
        ))
    }),
    ("degree_of_consolidation_at_depth", |x| {
        Ok(both!(
            rm_geotech_degree_of_consolidation_at_depth,
            settlement::degree_of_consolidation_at_depth,
            x,
            [0, 1]
        ))
    }),
    ("degree_of_consolidation_hand", |x| {
        Ok(both!(
            rm_geotech_degree_of_consolidation_hand,
            settlement::degree_of_consolidation_hand,
            x,
            [0]
        ))
    }),
    ("immediate_elastic_settlement", |x| {
        Ok(both!(
            rm_geotech_immediate_elastic_settlement,
            settlement::immediate_elastic_settlement,
            x,
            [0, 1, 2, 3, 4]
        ))
    }),
    ("corner_influence_factor", |x| {
        Ok(both!(
            rm_geotech_corner_influence_factor,
            settlement::corner_influence_factor,
            x,
            [0]
        ))
    }),
    ("centre_influence_factor", |x| {
        Ok(both!(
            rm_geotech_centre_influence_factor,
            settlement::centre_influence_factor,
            x,
            [0]
        ))
    }),
    ("secondary_compression_settlement", |x| {
        Ok(both!(
            rm_geotech_secondary_compression_settlement,
            settlement::secondary_compression_settlement,
            x,
            [0, 1, 2, 3, 4]
        ))
    }),
];

fn invalid_status(status: i32, output: f64, kind: i32, name: &str) {
    assert_ne!(status, RM_GEOTECH_OK, "{name}");
    assert_eq!(output.to_bits(), 12345.0_f64.to_bits(), "{name}");
    assert_ne!(kind, 0, "{name}");
}
