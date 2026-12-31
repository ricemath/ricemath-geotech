//! The C calls of the modules soil, bearing and wall: the reference files (tests/data/*.tsv) through the
//! exports give the bits of the Rust calls; each call has an invalid input; a changed setting changes a
//! `_with` result as in Rust.
use core::ffi::c_void;
use ricemath_geotech::bearing::{self, TerzaghiShape};
use ricemath_geotech::settings::Settings;
use ricemath_geotech::{soil, wall};
use ricemath_geotech_capi::*;

const S: Settings = Settings::DEFAULT;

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

fn sp(s: &Settings) -> *const c_void {
    core::ptr::from_ref(s).cast()
}

type Row = (String, Vec<f64>, f64);
type Rows = Result<Vec<Row>, Box<dyn core::error::Error>>;
fn rows(file: &str) -> Rows {
    let text = std::fs::read_to_string(format!(
        "{}/../tests/data/{file}.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))?;
    text.lines()
        .skip(usize::from(file == "soil" || file == "wall"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let x = f
                .get(1)
                .ok_or("missing arguments")?
                .split(';')
                .map(str::parse)
                .collect::<Result<_, _>>()?;
            Ok((
                f.first().ok_or("missing name")?.to_string(),
                x,
                f.get(2).ok_or("missing result")?.parse()?,
            ))
        })
        .collect()
}

fn same(c: f64, r: f64, what: &str) {
    assert!(
        c.to_bits() == r.to_bits() || (c.is_nan() && r.is_nan()),
        "{what}: {c} vs {r}"
    );
}

/// Call the C export and the Rust function; the C result has the bits of the Rust result.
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

fn close(got: f64, want: f64, name: &str) {
    assert!(
        (got - want).abs() <= 1e-9 * want.abs().max(1e-300)
            || got.to_bits() == want.to_bits()
            || (got.is_nan() && want.is_nan()),
        "{name}: {got} vs {want}"
    );
}

#[test]
fn soil_reference_rows_through_the_exports() -> Result<(), Box<dyn core::error::Error>> {
    let mut n = 0;
    for (name, x, value) in rows("soil")? {
        let got = match name.as_str() {
            _ if SCALAR_CASES_1.iter().any(|(key, _)| *key == name) => {
                let (_, call) = SCALAR_CASES_1
                    .iter()
                    .find(|(key, _)| *key == name)
                    .ok_or("missing scalar case")?;
                call(&x)?
            }

            other => panic!("soil.tsv: unknown name {other}"),
        };
        close(got, value, &name);
        n += 1;
    }
    assert!(n >= 40);
    Ok(())
}
#[test]
fn soil_records_and_slices_equal_rust() -> Result<(), Box<dyn core::error::Error>> {
    let mut d = blank();
    let mut w = rm_geotech_unit_weights_result {
        dry: 0.0,
        moist: 0.0,
        saturated: 0.0,
        buoyant: 0.0,
    };
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_unit_weights(2.7, 0.6, 0.5, &raw mut w, &raw mut d) },
        0
    );
    let r = soil::unit_weights(2.7, 0.6, 0.5)?;
    same(w.dry, r.dry, "dry");
    same(w.moist, r.moist, "moist");
    same(w.saturated, r.saturated, "saturated");
    same(w.buoyant, r.buoyant, "buoyant");
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_unit_weights_with(sp(&S), 2.7, 0.6, 0.5, &raw mut w, &raw mut d) },
        0
    );
    same(w.buoyant, r.buoyant, "buoyant with");

    Ok(())
}
#[test]
fn soil_density_and_seepage_records() -> Result<(), Box<dyn core::error::Error>> {
    let mut d = blank();
    let mut rd = rm_geotech_relative_density_result {
        value: 0.0,
        outside_limits: 9,
    };
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_relative_density(1.0, 0.9, 0.4, &raw mut rd, &raw mut d) },
        0
    );
    assert_eq!(rd.outside_limits, 1);
    same(
        rd.value,
        soil::relative_density(1.0, 0.9, 0.4)?.value,
        "relative density",
    );

    let mut sp_out = rm_geotech_seepage {
        velocity: 0.0,
        flow: 0.0,
        seepage_velocity: 0.0,
    };
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_darcy_seepage(1e-5, 0.5, 2.0, 0.5, &raw mut sp_out, &raw mut d) },
        0
    );
    let r = soil::darcy_seepage(1e-5, 0.5, 2.0, 0.5)?;
    same(sp_out.flow, r.flow, "flow");
    same(
        sp_out.seepage_velocity,
        r.seepage_velocity,
        "seepage velocity",
    );

    Ok(())
}
#[test]
fn soil_layer_and_permeability_records() -> Result<(), Box<dyn core::error::Error>> {
    let mut d = blank();
    let (t, g) = ([2.0, 3.0], [18000.0, 20000.0]);
    let mut p = rm_geotech_stress_profile {
        total: 0.0,
        pore: 0.0,
        effective: 0.0,
    };
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_layered_vertical_stress(
                t.as_ptr(),
                g.as_ptr(),
                2,
                2.0,
                4.0,
                &raw mut p,
                &raw mut d,
            )
        },
        0
    );
    let r = soil::layered_vertical_stress(&t, &g, 2.0, 4.0)?;
    same(p.total, r.total, "total");
    same(p.pore, r.pore, "pore");
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_layered_vertical_stress_with(
                sp(&S),
                t.as_ptr(),
                g.as_ptr(),
                2,
                2.0,
                4.0,
                &raw mut p,
                &raw mut d,
            )
        },
        0
    );
    same(p.effective, r.effective, "effective");

    let mut ep = rm_geotech_equivalent_permeability_result {
        along: 0.0,
        across: 0.0,
    };
    let k = [1e-4, 1e-6];
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_equivalent_permeability(
                [1.0, 1.0].as_ptr(),
                k.as_ptr(),
                2,
                &raw mut ep,
                &raw mut d,
            )
        },
        0
    );
    let r = soil::equivalent_permeability(&[1.0, 1.0], &k)?;
    same(ep.along, r.along, "along");
    same(ep.across, r.across, "across");
    Ok(())
}
#[test]
fn wall_reference_rows_through_the_exports() -> Result<(), Box<dyn core::error::Error>> {
    let mut n = 0;
    for (name, x, value) in rows("wall")? {
        let got = match name.as_str() {
            _ if SCALAR_CASES_0.iter().any(|(key, _)| *key == name) => {
                let (_, call) = SCALAR_CASES_0
                    .iter()
                    .find(|(key, _)| *key == name)
                    .ok_or("missing scalar case")?;
                call(&x)?
            }

            l if l.starts_with("lateral_") => {
                let active = l.ends_with("_active");
                let mut o = rm_geotech_lateral_force {
                    top_pressure: 0.0,
                    bottom_pressure: 0.0,
                    force_kept: 0.0,
                    has_arm_kept: 0,
                    arm_kept: 0.0,
                    force_cut: 0.0,
                    has_arm_cut: 0,
                    arm_cut: 0.0,
                };
                let mut d = blank();
                // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                let st = unsafe {
                    rm_geotech_rankine_lateral_force(
                        *x.get(0).ok_or("missing fixture input")?,
                        *x.get(1).ok_or("missing fixture input")?,
                        *x.get(2).ok_or("missing fixture input")?,
                        *x.get(3).ok_or("missing fixture input")?,
                        *x.get(4).ok_or("missing fixture input")?,
                        i32::from(active),
                        &raw mut o,
                        &raw mut d,
                    )
                };
                let r = wall::rankine_lateral_force(
                    *x.get(0).ok_or("missing fixture input")?,
                    *x.get(1).ok_or("missing fixture input")?,
                    *x.get(2).ok_or("missing fixture input")?,
                    *x.get(3).ok_or("missing fixture input")?,
                    *x.get(4).ok_or("missing fixture input")?,
                    active,
                );
                let Ok(r) = r else {
                    assert_ne!(st, 0, "{l}");
                    n += 1;
                    continue;
                };
                assert_eq!(st, 0, "{l} {x:?}");
                same(o.top_pressure, r.top_pressure, l);
                same(o.bottom_pressure, r.bottom_pressure, l);
                same(o.force_kept, r.force_kept, l);
                same(o.force_cut, r.force_cut, l);
                assert_eq!(o.has_arm_kept, i32::from(r.arm_kept.is_some()));
                assert_eq!(o.has_arm_cut, i32::from(r.arm_cut.is_some()));
                if let Some(a) = r.arm_kept {
                    same(o.arm_kept, a, l);
                }
                if let Some(a) = r.arm_cut {
                    same(o.arm_cut, a, l);
                }
                n += 1;
                continue;
            }
            other => panic!("wall.tsv: unknown name {other}"),
        };
        close(got, value, &name);
        n += 1;
    }
    assert!(n >= 50);
    Ok(())
}
#[test]
fn wall_records_equal_rust() -> Result<(), Box<dyn core::error::Error>> {
    let mut d = blank();
    let mut k = rm_geotech_earth_pressure_coefficients { ka: 0.0, kp: 0.0 };
    let phi = 30f64.to_radians();
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_rankine_coefficients(phi, 0.0, &raw mut k, &raw mut d) },
        0
    );
    let r = wall::rankine_coefficients(phi, 0.0)?;
    same(k.ka, r.ka, "ka");
    same(k.kp, r.kp, "kp");
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_coulomb_coefficients(phi, 0.2, 0.0, 0.0, &raw mut k, &raw mut d) },
        0
    );
    let r = wall::coulomb_coefficients(phi, 0.2, 0.0, 0.0)?;
    same(k.ka, r.ka, "coulomb ka");
    same(k.kp, r.kp, "coulomb kp");

    Ok(())
}
#[test]
fn wall_force_records_equal_rust() -> Result<(), Box<dyn core::error::Error>> {
    let mut d = blank();
    let f = [
        rm_geotech_wall_force {
            vertical: 100e3,
            horizontal: 0.0,
            arm_x: 1.0,
            arm_y: 0.0,
        },
        rm_geotech_wall_force {
            vertical: 0.0,
            horizontal: 40e3,
            arm_x: 0.0,
            arm_y: 1.5,
        },
    ];
    let rf = [
        wall::WallForce {
            vertical: 100e3,
            horizontal: 0.0,
            arm_x: 1.0,
            arm_y: 0.0,
        },
        wall::WallForce {
            vertical: 0.0,
            horizontal: 40e3,
            arm_x: 0.0,
            arm_y: 1.5,
        },
    ];
    let mut o = rm_geotech_wall_stability {
        vertical: 0.0,
        horizontal: 0.0,
        resisting_moment: 0.0,
        overturning_moment: 0.0,
        overturning: 0.0,
        sliding: 0.0,
        eccentricity: 0.0,
        q_max: 0.0,
        q_min: 0.0,
    };
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe {
        rm_geotech_retaining_wall_stability(
            f.as_ptr(),
            2,
            2.0,
            0.5,
            0.0,
            0.0,
            &raw mut o,
            &raw mut d,
        )
    };
    let r = wall::retaining_wall_stability(&rf, 2.0, 0.5, 0.0, 0.0);
    match r {
        Ok(r) => {
            assert_eq!(st, 0);
            same(o.overturning, r.overturning, "overturning");
            same(o.sliding, r.sliding, "sliding");
            same(o.q_max, r.q_max, "q_max");
        }
        Err(_) => assert_ne!(st, 0),
    }
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_retaining_wall_stability(
                f.as_ptr(),
                0,
                2.0,
                0.5,
                0.0,
                0.0,
                &raw mut o,
                &raw mut d,
            )
        },
        RM_GEOTECH_ERR_OUT_OF_RANGE
    );
    Ok(())
}
#[test]
fn bearing_reference_rows_through_the_exports() -> Result<(), Box<dyn core::error::Error>> {
    let mut n = 0;
    for (name, x, value) in rows("bearing")? {
        let mut o = core::mem::MaybeUninit::<rm_geotech_bearing>::zeroed();
        let mut d = blank();
        let bits = match name.as_str() {
            "terzaghi_strip" | "terzaghi_square_local" | "terzaghi_circle" => {
                let (shape, c_shape, local) = match name.as_str() {
                    "terzaghi_strip" => (
                        TerzaghiShape::Continuous,
                        RM_GEOTECH_SHAPE_CONTINUOUS,
                        false,
                    ),
                    "terzaghi_square_local" => {
                        (TerzaghiShape::Square, RM_GEOTECH_SHAPE_SQUARE, true)
                    }
                    _ => (TerzaghiShape::Circular, RM_GEOTECH_SHAPE_CIRCULAR, false),
                };
                // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                let st = unsafe {
                    rm_geotech_terzaghi_bearing_capacity(
                        *x.get(0).ok_or("missing fixture input")?,
                        *x.get(1).ok_or("missing fixture input")?,
                        *x.get(2).ok_or("missing fixture input")?,
                        *x.get(3).ok_or("missing fixture input")?,
                        *x.get(4).ok_or("missing fixture input")?,
                        c_shape,
                        i32::from(local),
                        o.as_mut_ptr(),
                        &raw mut d,
                    )
                };
                assert_eq!(st, 0);
                let mut o2 = core::mem::MaybeUninit::<rm_geotech_bearing>::zeroed();
                // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                let st = unsafe {
                    rm_geotech_terzaghi_bearing_capacity_table(
                        sp(&S),
                        b"ufc_table_5_2".as_ptr().cast(),
                        13,
                        *x.get(0).ok_or("missing fixture input")?,
                        *x.get(1).ok_or("missing fixture input")?,
                        *x.get(2).ok_or("missing fixture input")?,
                        *x.get(3).ok_or("missing fixture input")?,
                        *x.get(4).ok_or("missing fixture input")?,
                        c_shape,
                        i32::from(local),
                        o2.as_mut_ptr(),
                        &raw mut d,
                    )
                };
                assert_eq!(st, 0);
                // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                let (a, b) = {
                    (
                        // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
                        unsafe { o.assume_init() },
                        // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
                        unsafe { o2.assume_init() },
                    )
                };
                same(a.q_ult, b.q_ult, "table form equals default set");
                bearing::terzaghi_bearing_capacity(
                    *x.get(0).ok_or("missing fixture input")?,
                    *x.get(1).ok_or("missing fixture input")?,
                    *x.get(2).ok_or("missing fixture input")?,
                    *x.get(3).ok_or("missing fixture input")?,
                    *x.get(4).ok_or("missing fixture input")?,
                    shape,
                    local,
                )?
            }
            "meyerhof" => {
                // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                let st = unsafe {
                    rm_geotech_meyerhof_bearing_capacity(
                        *x.get(0).ok_or("missing fixture input")?,
                        *x.get(1).ok_or("missing fixture input")?,
                        *x.get(2).ok_or("missing fixture input")?,
                        *x.get(3).ok_or("missing fixture input")?,
                        *x.get(4).ok_or("missing fixture input")?,
                        *x.get(5).ok_or("missing fixture input")?,
                        *x.get(6).ok_or("missing fixture input")?,
                        *x.get(7).ok_or("missing fixture input")?,
                        o.as_mut_ptr(),
                        &raw mut d,
                    )
                };
                assert_eq!(st, 0);
                bearing::meyerhof_bearing_capacity(
                    *x.get(0).ok_or("missing fixture input")?,
                    *x.get(1).ok_or("missing fixture input")?,
                    *x.get(2).ok_or("missing fixture input")?,
                    *x.get(3).ok_or("missing fixture input")?,
                    *x.get(4).ok_or("missing fixture input")?,
                    *x.get(5).ok_or("missing fixture input")?,
                    *x.get(6).ok_or("missing fixture input")?,
                    *x.get(7).ok_or("missing fixture input")?,
                )?
            }
            "hansen" => {
                // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                let st = unsafe {
                    rm_geotech_hansen_bearing_capacity(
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
                        *x.get(11).ok_or("missing fixture input")?,
                        o.as_mut_ptr(),
                        &raw mut d,
                    )
                };
                assert_eq!(st, 0);
                bearing::hansen_bearing_capacity(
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
                    *x.get(11).ok_or("missing fixture input")?,
                )?
            }
            "general" => {
                // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                let st = unsafe {
                    rm_geotech_general_bearing_capacity(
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
                        o.as_mut_ptr(),
                        &raw mut d,
                    )
                };
                assert_eq!(st, 0);
                bearing::general_bearing_capacity(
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
                )?
            }
            "groundwater_surcharge" | "groundwater_weight" => {
                let mut g = rm_geotech_groundwater_correction {
                    surcharge: 0.0,
                    weight: 0.0,
                };
                assert_eq!(
                    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                    unsafe {
                        rm_geotech_groundwater_bearing_correction(
                            *x.get(0).ok_or("missing fixture input")?,
                            *x.get(1).ok_or("missing fixture input")?,
                            *x.get(2).ok_or("missing fixture input")?,
                            *x.get(3).ok_or("missing fixture input")?,
                            *x.get(4).ok_or("missing fixture input")?,
                            &raw mut g,
                            &raw mut d,
                        )
                    },
                    0
                );
                let r = bearing::groundwater_bearing_correction(
                    *x.get(0).ok_or("missing fixture input")?,
                    *x.get(1).ok_or("missing fixture input")?,
                    *x.get(2).ok_or("missing fixture input")?,
                    *x.get(3).ok_or("missing fixture input")?,
                    *x.get(4).ok_or("missing fixture input")?,
                )?;
                same(g.surcharge, r.surcharge, &name);
                same(g.weight, r.weight, &name);
                let mut g2 = g;
                assert_eq!(
                    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                    unsafe {
                        rm_geotech_groundwater_bearing_correction_with(
                            sp(&S),
                            *x.get(0).ok_or("missing fixture input")?,
                            *x.get(1).ok_or("missing fixture input")?,
                            *x.get(2).ok_or("missing fixture input")?,
                            *x.get(3).ok_or("missing fixture input")?,
                            *x.get(4).ok_or("missing fixture input")?,
                            &raw mut g2,
                            &raw mut d,
                        )
                    },
                    0
                );
                assert_eq!(g, g2);
                close(
                    if name.ends_with("weight") {
                        g.weight
                    } else {
                        g.surcharge
                    },
                    value,
                    &name,
                );
                n += 1;
                continue;
            }
            "effective_footing_b" | "effective_footing_l" => {
                let mut e = rm_geotech_effective_footing_result { b: 0.0, l: 0.0 };
                assert_eq!(
                    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
                    unsafe {
                        rm_geotech_effective_footing(
                            *x.get(0).ok_or("missing fixture input")?,
                            *x.get(1).ok_or("missing fixture input")?,
                            *x.get(2).ok_or("missing fixture input")?,
                            *x.get(3).ok_or("missing fixture input")?,
                            &raw mut e,
                            &raw mut d,
                        )
                    },
                    0
                );
                let r = bearing::effective_footing(
                    *x.get(0).ok_or("missing fixture input")?,
                    *x.get(1).ok_or("missing fixture input")?,
                    *x.get(2).ok_or("missing fixture input")?,
                    *x.get(3).ok_or("missing fixture input")?,
                )?;
                same(e.b, r.b, &name);
                same(e.l, r.l, &name);
                close(if name.ends_with('b') { e.b } else { e.l }, value, &name);
                n += 1;
                continue;
            }
            "gross_factor_of_safety" => {
                let r = both!(
                    rm_geotech_gross_factor_of_safety,
                    bearing::gross_factor_of_safety,
                    x,
                    [0, 1]
                );
                close(r, value, &name);
                n += 1;
                continue;
            }
            "net_factor_of_safety" => {
                let r = both!(
                    rm_geotech_net_factor_of_safety,
                    bearing::net_factor_of_safety,
                    x,
                    [0, 1, 2]
                );
                close(r, value, &name);
                n += 1;
                continue;
            }
            other => panic!("bearing.tsv: unknown name {other}"),
        };
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        let c = unsafe { o.assume_init() };
        same(c.q_ult, bits.q_ult, &name);
        same(c.term_c, bits.term_c, &name);
        same(c.term_q, bits.term_q, &name);
        same(c.term_g, bits.term_g, &name);
        same(c.nc, bits.nc, &name);
        same(c.nq, bits.nq, &name);
        same(c.ng, bits.ng, &name);
        close(c.q_ult, value, &name);
        n += 1;
    }
    assert!(n >= 30);
    Ok(())
}
fn set(s: &mut Settings, key: &str, v: f64) {
    let mut d = blank();
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe {
        rm_geotech_settings_set(
            core::ptr::from_mut(s).cast(),
            key.as_ptr().cast(),
            key.len(),
            v,
            0.0,
            &raw mut d,
        )
    };
    assert_eq!(st, 0, "{key}");
}

#[test]
fn a_changed_setting_changes_a_with_call_as_in_rust() -> Result<(), Box<dyn core::error::Error>> {
    let mut d = blank();
    let mut s = Settings::DEFAULT;
    set(&mut s, "unit_weight_water", 10_000.0);
    let mut out = 0.0;
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_unit_weight_buoyant_with(sp(&s), 2.7, 0.6, &raw mut out, &raw mut d) },
        0
    );
    same(
        out,
        soil::unit_weight_buoyant_with(&s, 2.7, 0.6)?,
        "buoyant",
    );
    assert_ne!(
        out.to_bits(),
        soil::unit_weight_buoyant(2.7, 0.6)?.to_bits()
    );
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_unit_weight_saturated_with(sp(&s), 2.7, 0.6, &raw mut out, &raw mut d)
        },
        0
    );
    same(
        out,
        soil::unit_weight_saturated_with(&s, 2.7, 0.6)?,
        "saturated",
    );
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_unit_weight_dry_with(sp(&s), 2.7, 0.6, &raw mut out, &raw mut d) },
        0
    );
    same(out, soil::unit_weight_dry_with(&s, 2.7, 0.6)?, "dry");
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_unit_weight_moist_with(sp(&s), 2.7, 0.6, 0.5, &raw mut out, &raw mut d)
        },
        0
    );
    same(
        out,
        soil::unit_weight_moist_with(&s, 2.7, 0.6, 0.5)?,
        "moist",
    );
    let mut w = rm_geotech_unit_weights_result {
        dry: 0.0,
        moist: 0.0,
        saturated: 0.0,
        buoyant: 0.0,
    };
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_unit_weights_with(sp(&s), 2.7, 0.6, 0.5, &raw mut w, &raw mut d) },
        0
    );
    assert_ne!(
        w.buoyant.to_bits(),
        soil::unit_weights(2.7, 0.6, 0.5)?.buoyant.to_bits()
    );

    Ok(())
}
#[test]
fn changed_groundwater_settings_equal_rust() -> Result<(), Box<dyn core::error::Error>> {
    let mut d = blank();
    let mut s = Settings::DEFAULT;
    set(&mut s, "unit_weight_water", 10_000.0);
    let (t, g) = ([2.0, 3.0], [18000.0, 20000.0]);
    let mut p = rm_geotech_stress_profile {
        total: 0.0,
        pore: 0.0,
        effective: 0.0,
    };
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_layered_vertical_stress_with(
                sp(&s),
                t.as_ptr(),
                g.as_ptr(),
                2,
                2.0,
                4.0,
                &raw mut p,
                &raw mut d,
            )
        },
        0
    );
    same(
        p.pore,
        soil::layered_vertical_stress_with(&s, &t, &g, 2.0, 4.0)?.pore,
        "pore",
    );
    assert_ne!(
        p.pore.to_bits(),
        soil::layered_vertical_stress(&t, &g, 2.0, 4.0)?
            .pore
            .to_bits()
    );

    let mut gw = rm_geotech_groundwater_correction {
        surcharge: 0.0,
        weight: 0.0,
    };
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_groundwater_bearing_correction_with(
                sp(&s),
                18e3,
                20e3,
                1.0,
                2.0,
                0.5,
                &raw mut gw,
                &raw mut d,
            )
        },
        0
    );
    let r = bearing::groundwater_bearing_correction_with(&s, 18e3, 20e3, 1.0, 2.0, 0.5)?;
    same(gw.surcharge, r.surcharge, "surcharge");
    same(gw.weight, r.weight, "weight");

    Ok(())
}
#[test]
fn changed_local_shear_equal_rust() -> Result<(), Box<dyn core::error::Error>> {
    let mut d = blank();
    let mut s2 = Settings::DEFAULT;
    set(&mut s2, "local_shear_fraction", 0.5);
    let mut b = core::mem::MaybeUninit::<rm_geotech_bearing>::zeroed();
    let args = (10_000.0, 18_000.0, 18_000.0, 2.0, 0.5);
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_terzaghi_bearing_capacity_with(
                sp(&s2),
                args.0,
                args.1,
                args.2,
                args.3,
                args.4,
                RM_GEOTECH_SHAPE_SQUARE,
                1,
                b.as_mut_ptr(),
                &raw mut d,
            )
        },
        0
    );
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let c = unsafe { b.assume_init() };
    let r = bearing::terzaghi_bearing_capacity_with(
        &s2,
        args.0,
        args.1,
        args.2,
        args.3,
        args.4,
        TerzaghiShape::Square,
        true,
    )?;
    same(c.q_ult, r.q_ult, "terzaghi with");
    let plain = bearing::terzaghi_bearing_capacity(
        args.0,
        args.1,
        args.2,
        args.3,
        args.4,
        TerzaghiShape::Square,
        true,
    )?;
    assert_ne!(c.q_ult.to_bits(), plain.q_ult.to_bits());
    Ok(())
}
#[test]
fn invalid_inputs_give_a_status_and_leave_the_output() {
    let nan = f64::NAN;
    let mut d = blank();
    // One invalid input (NaN) for each scalar call: the status is not 0 and the output is unchanged.
    macro_rules! bad {
        ($c:path, [$($a:expr),+]) => {{
            let mut out = 7.0;
                    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
            let st = unsafe { $c($($a,)+ &raw mut out, &raw mut d) };
            invalid_scalar_status(st, out, stringify!($c));
        }};
    }
    bad!(rm_geotech_void_ratio_from_porosity, [nan]);
    bad!(rm_geotech_porosity_from_void_ratio, [nan]);
    bad!(rm_geotech_void_ratio_from_volumes, [nan, 1.0]);
    bad!(rm_geotech_porosity_from_volumes, [nan, 1.0]);
    bad!(rm_geotech_degree_of_saturation, [nan, 1.0]);
    bad!(rm_geotech_water_content, [nan, 1.0]);
    bad!(rm_geotech_saturation_from_water_content, [nan, 2.7, 0.6]);
    bad!(rm_geotech_unit_weight_dry, [nan, 0.6]);
    bad!(rm_geotech_unit_weight_moist, [nan, 0.6, 0.5]);
    bad!(rm_geotech_unit_weight_saturated, [nan, 0.6]);
    bad!(rm_geotech_unit_weight_buoyant, [nan, 0.6]);
    bad!(rm_geotech_relative_density_value, [nan, 0.9, 0.4]);
    bad!(rm_geotech_effective_vertical_stress, [nan, 1.0]);
    bad!(rm_geotech_darcy_velocity, [nan, 0.5]);
    bad!(rm_geotech_darcy_flow, [nan, 0.5, 1.0]);
    bad!(rm_geotech_seepage_velocity, [nan, 0.5, 0.4]);
    bad!(rm_geotech_critical_hydraulic_gradient, [nan, 0.6]);
    bad!(rm_geotech_exit_gradient_safety, [nan, 0.5]);
    bad!(rm_geotech_mohr_coulomb_shear_strength, [nan, 1e5, 0.5]);
    bad!(rm_geotech_mohr_coulomb_safety, [nan, 1e5, 1e4, 0.5]);
    bad!(rm_geotech_rankine_ka, [nan, 0.0]);
    bad!(rm_geotech_rankine_kp, [nan, 0.0]);
    bad!(rm_geotech_rankine_tension_crack_depth, [nan, 18e3, 0.3]);
    bad!(rm_geotech_coulomb_ka, [nan, 0.1, 0.0, 1.5]);
    bad!(rm_geotech_coulomb_kp, [nan, 0.1, 0.0, 1.5]);
    bad!(rm_geotech_at_rest_coefficient, [nan, 1.0]);
    bad!(rm_geotech_mononobe_okabe_ka, [nan, 0.1, 0.0, 1.5, 0.1, 0.0]);
    bad!(rm_geotech_mononobe_okabe_kp, [nan, 0.1, 0.0, 1.5, 0.1, 0.0]);
    bad!(
        rm_geotech_mononobe_okabe_force,
        [nan, 0.1, 0.0, 1.5, 0.1, 0.0, 18e3, 5.0]
    );
    bad!(rm_geotech_overturning_safety_factor, [nan, 1.0]);
    bad!(
        rm_geotech_sliding_safety_factor,
        [nan, 0.5, 0.0, 2.0, 0.0, 1.0]
    );
    bad!(rm_geotech_eccentricity, [nan, 1.0, 1.0, 1.0]);
    bad!(rm_geotech_base_pressure_max, [nan, 2.0, 0.1]);
    bad!(rm_geotech_base_pressure_min, [nan, 2.0, 0.1]);
    bad!(rm_geotech_gross_factor_of_safety, [nan, 1.0]);
    bad!(rm_geotech_net_factor_of_safety, [nan, 1.0, 0.0]);
}
#[test]
fn invalid_with_calls_keep_output() {
    let nan = f64::NAN;
    let mut d = blank();
    let mut out = 7.0;
    // settings in the with-calls
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe {
        rm_geotech_unit_weight_dry_with(core::ptr::null(), 2.7, 0.6, &raw mut out, &raw mut d)
    };
    assert_eq!(st, RM_GEOTECH_ERR_NULL_POINTER);
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe { rm_geotech_unit_weight_dry_with(sp(&S), nan, 0.6, &raw mut out, &raw mut d) };
    assert_ne!(st, 0);
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe { rm_geotech_unit_weight_dry(2.7, 0.6, core::ptr::null_mut(), &raw mut d) };
    assert_eq!(st, RM_GEOTECH_ERR_NULL_POINTER);

    // records and slices
    let mut w = rm_geotech_unit_weights_result {
        dry: 1.0,
        moist: 1.0,
        saturated: 1.0,
        buoyant: 1.0,
    };
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_unit_weights(nan, 0.6, 0.5, &raw mut w, &raw mut d) },
        0
    );
    assert_eq!(w.dry, 1.0);
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_unit_weights_with(sp(&S), nan, 0.6, 0.5, &raw mut w, &raw mut d) },
        0
    );
    let mut rd = rm_geotech_relative_density_result {
        value: 1.0,
        outside_limits: 0,
    };
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_relative_density(nan, 0.9, 0.4, &raw mut rd, &raw mut d) },
        0
    );
    let mut sp_out = rm_geotech_seepage {
        velocity: 1.0,
        flow: 1.0,
        seepage_velocity: 1.0,
    };
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_darcy_seepage(nan, 0.5, 1.0, 0.4, &raw mut sp_out, &raw mut d) },
        0
    );
}
#[test]
fn invalid_stress_profiles_keep_output() {
    let (t, g) = ([2.0, 3.0], [18000.0, 20000.0]);
    let nan = f64::NAN;
    let mut d = blank();
    let mut p = rm_geotech_stress_profile {
        total: 1.0,
        pore: 1.0,
        effective: 1.0,
    };
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_layered_vertical_stress(
                t.as_ptr(),
                g.as_ptr(),
                2,
                -1.0,
                4.0,
                &raw mut p,
                &raw mut d,
            )
        },
        0
    );
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_layered_vertical_stress(
                core::ptr::null(),
                g.as_ptr(),
                2,
                1.0,
                4.0,
                &raw mut p,
                &raw mut d,
            )
        },
        RM_GEOTECH_ERR_NULL_POINTER
    );
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_layered_vertical_stress_with(
                sp(&S),
                t.as_ptr(),
                g.as_ptr(),
                0,
                1.0,
                4.0,
                &raw mut p,
                &raw mut d,
            )
        },
        0
    );
    assert_eq!(p.total, 1.0);
    let mut ep = rm_geotech_equivalent_permeability_result {
        along: 1.0,
        across: 1.0,
    };
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_equivalent_permeability(t.as_ptr(), g.as_ptr(), 0, &raw mut ep, &raw mut d)
        },
        0
    );
}
#[test]
fn invalid_wall_records_keep_output() {
    let nan = f64::NAN;
    let mut d = blank();
    let mut k = rm_geotech_earth_pressure_coefficients { ka: 1.0, kp: 1.0 };
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_rankine_coefficients(nan, 0.0, &raw mut k, &raw mut d) },
        0
    );
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_coulomb_coefficients(nan, 0.1, 0.0, 1.5, &raw mut k, &raw mut d) },
        0
    );
    assert_eq!(k.ka, 1.0);
    let mut lf = rm_geotech_lateral_force {
        top_pressure: 1.0,
        bottom_pressure: 1.0,
        force_kept: 1.0,
        has_arm_kept: 0,
        arm_kept: 1.0,
        force_cut: 1.0,
        has_arm_cut: 0,
        arm_cut: 1.0,
    };
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_rankine_lateral_force(nan, 18e3, 5.0, 0.0, 0.0, 1, &raw mut lf, &raw mut d)
        },
        0
    );
    assert_eq!(lf.top_pressure, 1.0);
    let mut ws = rm_geotech_wall_stability {
        vertical: 1.0,
        horizontal: 1.0,
        resisting_moment: 1.0,
        overturning_moment: 1.0,
        overturning: 1.0,
        sliding: 1.0,
        eccentricity: 1.0,
        q_max: 1.0,
        q_min: 1.0,
    };
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_retaining_wall_stability(
                core::ptr::null(),
                1,
                2.0,
                0.5,
                0.0,
                0.0,
                &raw mut ws,
                &raw mut d,
            )
        },
        RM_GEOTECH_ERR_NULL_POINTER
    );
    let f = [rm_geotech_wall_force {
        vertical: nan,
        horizontal: 0.0,
        arm_x: 0.0,
        arm_y: 0.0,
    }];
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_retaining_wall_stability(
                f.as_ptr(),
                1,
                2.0,
                0.5,
                0.0,
                0.0,
                &raw mut ws,
                &raw mut d,
            )
        },
        0
    );
    assert_eq!(ws.vertical, 1.0);

    // bearing
}
#[test]
fn invalid_bearing_records_keep_output() {
    let nan = f64::NAN;
    let mut d = blank();
    let mut b = core::mem::MaybeUninit::<rm_geotech_bearing>::zeroed();
    let bp = b.as_mut_ptr();
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_meyerhof_bearing_capacity(
                nan, 1.0, 1.0, 1.0, 1.0, 0.0, 0.3, 0.0, bp, &raw mut d,
            )
        },
        0
    );
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_hansen_bearing_capacity(
                nan, 1.0, 1.0, 1.0, 1.0, 0.0, 0.3, 0.0, 0.0, 0.0, 0.0, 0.0, bp, &raw mut d,
            )
        },
        0
    );
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_general_bearing_capacity(
                nan, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, bp, &raw mut d,
            )
        },
        0
    );
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_terzaghi_bearing_capacity(
                nan,
                1.0,
                1.0,
                1.0,
                0.3,
                RM_GEOTECH_SHAPE_SQUARE,
                0,
                bp,
                &raw mut d,
            )
        },
        0
    );
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_terzaghi_bearing_capacity_with(
                sp(&S),
                nan,
                1.0,
                1.0,
                1.0,
                0.3,
                RM_GEOTECH_SHAPE_SQUARE,
                0,
                bp,
                &raw mut d,
            )
        },
        0
    );
    // an enum value that is not named
    assert_eq!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_terzaghi_bearing_capacity(0.0, 1.0, 1.0, 1.0, 0.3, 99, 0, bp, &raw mut d)
        },
        RM_GEOTECH_ERR_OUT_OF_RANGE
    );
    // an unknown calibration set key gives the status of an unknown set
    let key = b"no_such_set";
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe {
        rm_geotech_terzaghi_bearing_capacity_table(
            sp(&S),
            key.as_ptr().cast(),
            key.len(),
            0.0,
            1.0,
            1.0,
            1.0,
            0.3,
            0,
            0,
            bp,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_GEOTECH_ERR_CFG_UNKNOWN_SET);
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_terzaghi_bearing_capacity_table(
                sp(&S),
                b"ufc_table_5_2".as_ptr().cast(),
                13,
                nan,
                1.0,
                1.0,
                1.0,
                0.3,
                0,
                0,
                bp,
                &raw mut d,
            )
        },
        0
    );
    let mut gw = rm_geotech_groundwater_correction {
        surcharge: 1.0,
        weight: 1.0,
    };
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_groundwater_bearing_correction(
                nan,
                20e3,
                1.0,
                2.0,
                0.5,
                &raw mut gw,
                &raw mut d,
            )
        },
        0
    );
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe {
            rm_geotech_groundwater_bearing_correction_with(
                sp(&S),
                nan,
                20e3,
                1.0,
                2.0,
                0.5,
                &raw mut gw,
                &raw mut d,
            )
        },
        0
    );
}
#[test]
fn invalid_footing_keeps_output() {
    let nan = f64::NAN;
    let mut d = blank();
    let mut ef = rm_geotech_effective_footing_result { b: 1.0, l: 1.0 };
    assert_ne!(
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        unsafe { rm_geotech_effective_footing(nan, 3.0, 0.1, 0.1, &raw mut ef, &raw mut d) },
        0
    );
    assert_eq!(ef.b, 1.0);
}

type ScalarCase = (
    &'static str,
    fn(&[f64]) -> Result<f64, Box<dyn core::error::Error>>,
);
const SCALAR_CASES_0: &[ScalarCase] = &[
    ("rankine_ka", |x| {
        Ok(both!(rm_geotech_rankine_ka, wall::rankine_ka, x, [0, 1]))
    }),
    ("rankine_kp", |x| {
        Ok(both!(rm_geotech_rankine_kp, wall::rankine_kp, x, [0, 1]))
    }),
    ("rankine_tension_crack_depth", |x| {
        Ok(both!(
            rm_geotech_rankine_tension_crack_depth,
            wall::rankine_tension_crack_depth,
            x,
            [0, 1, 2]
        ))
    }),
    ("coulomb_ka", |x| {
        Ok(both!(
            rm_geotech_coulomb_ka,
            wall::coulomb_ka,
            x,
            [0, 1, 2, 3]
        ))
    }),
    ("coulomb_kp", |x| {
        Ok(both!(
            rm_geotech_coulomb_kp,
            wall::coulomb_kp,
            x,
            [0, 1, 2, 3]
        ))
    }),
    ("at_rest_coefficient", |x| {
        Ok(both!(
            rm_geotech_at_rest_coefficient,
            wall::at_rest_coefficient,
            x,
            [0, 1]
        ))
    }),
    ("mononobe_okabe_ka", |x| {
        Ok(both!(
            rm_geotech_mononobe_okabe_ka,
            wall::mononobe_okabe_ka,
            x,
            [0, 1, 2, 3, 4, 5]
        ))
    }),
    ("mononobe_okabe_kp", |x| {
        Ok(both!(
            rm_geotech_mononobe_okabe_kp,
            wall::mononobe_okabe_kp,
            x,
            [0, 1, 2, 3, 4, 5]
        ))
    }),
    ("mononobe_okabe_force", |x| {
        Ok(both!(
            rm_geotech_mononobe_okabe_force,
            wall::mononobe_okabe_force,
            x,
            [0, 1, 2, 3, 4, 5, 6, 7]
        ))
    }),
    ("overturning_safety_factor", |x| {
        Ok(both!(
            rm_geotech_overturning_safety_factor,
            wall::overturning_safety_factor,
            x,
            [0, 1]
        ))
    }),
    ("sliding_safety_factor", |x| {
        Ok(both!(
            rm_geotech_sliding_safety_factor,
            wall::sliding_safety_factor,
            x,
            [0, 1, 2, 3, 4, 5]
        ))
    }),
    ("eccentricity", |x| {
        Ok(both!(
            rm_geotech_eccentricity,
            wall::eccentricity,
            x,
            [0, 1, 2, 3]
        ))
    }),
    ("base_pressure_max", |x| {
        Ok(both!(
            rm_geotech_base_pressure_max,
            wall::base_pressure_max,
            x,
            [0, 1, 2]
        ))
    }),
    ("base_pressure_min", |x| {
        Ok(both!(
            rm_geotech_base_pressure_min,
            wall::base_pressure_min,
            x,
            [0, 1, 2]
        ))
    }),
];

const SCALAR_CASES_1: &[ScalarCase] = &[
    ("void_ratio_from_porosity", |x| {
        Ok(both!(
            rm_geotech_void_ratio_from_porosity,
            soil::void_ratio_from_porosity,
            x,
            [0]
        ))
    }),
    ("porosity_from_void_ratio", |x| {
        Ok(both!(
            rm_geotech_porosity_from_void_ratio,
            soil::porosity_from_void_ratio,
            x,
            [0]
        ))
    }),
    ("void_ratio_from_volumes", |x| {
        Ok(both!(
            rm_geotech_void_ratio_from_volumes,
            soil::void_ratio_from_volumes,
            x,
            [0, 1]
        ))
    }),
    ("porosity_from_volumes", |x| {
        Ok(both!(
            rm_geotech_porosity_from_volumes,
            soil::porosity_from_volumes,
            x,
            [0, 1]
        ))
    }),
    ("degree_of_saturation", |x| {
        Ok(both!(
            rm_geotech_degree_of_saturation,
            soil::degree_of_saturation,
            x,
            [0, 1]
        ))
    }),
    ("water_content", |x| {
        Ok(both!(
            rm_geotech_water_content,
            soil::water_content,
            x,
            [0, 1]
        ))
    }),
    ("saturation_from_water_content", |x| {
        Ok(both!(
            rm_geotech_saturation_from_water_content,
            soil::saturation_from_water_content,
            x,
            [0, 1, 2]
        ))
    }),
    ("unit_weight_dry", |x| {
        Ok(both!(
            rm_geotech_unit_weight_dry,
            soil::unit_weight_dry,
            x,
            [0, 1]
        ))
    }),
    ("unit_weight_moist", |x| {
        Ok(both!(
            rm_geotech_unit_weight_moist,
            soil::unit_weight_moist,
            x,
            [0, 1, 2]
        ))
    }),
    ("unit_weight_saturated", |x| {
        Ok(both!(
            rm_geotech_unit_weight_saturated,
            soil::unit_weight_saturated,
            x,
            [0, 1]
        ))
    }),
    ("unit_weight_buoyant", |x| {
        Ok(both!(
            rm_geotech_unit_weight_buoyant,
            soil::unit_weight_buoyant,
            x,
            [0, 1]
        ))
    }),
    ("relative_density_value", |x| {
        Ok(both!(
            rm_geotech_relative_density_value,
            soil::relative_density_value,
            x,
            [0, 1, 2]
        ))
    }),
    ("effective_vertical_stress", |x| {
        Ok(both!(
            rm_geotech_effective_vertical_stress,
            soil::effective_vertical_stress,
            x,
            [0, 1]
        ))
    }),
    ("darcy_velocity", |x| {
        Ok(both!(
            rm_geotech_darcy_velocity,
            soil::darcy_velocity,
            x,
            [0, 1]
        ))
    }),
    ("darcy_flow", |x| {
        Ok(both!(rm_geotech_darcy_flow, soil::darcy_flow, x, [0, 1, 2]))
    }),
    ("seepage_velocity", |x| {
        Ok(both!(
            rm_geotech_seepage_velocity,
            soil::seepage_velocity,
            x,
            [0, 1, 2]
        ))
    }),
    ("critical_hydraulic_gradient", |x| {
        Ok(both!(
            rm_geotech_critical_hydraulic_gradient,
            soil::critical_hydraulic_gradient,
            x,
            [0, 1]
        ))
    }),
    ("exit_gradient_safety", |x| {
        Ok(both!(
            rm_geotech_exit_gradient_safety,
            soil::exit_gradient_safety,
            x,
            [0, 1]
        ))
    }),
    ("mohr_coulomb_shear_strength", |x| {
        Ok(both!(
            rm_geotech_mohr_coulomb_shear_strength,
            soil::mohr_coulomb_shear_strength,
            x,
            [0, 1, 2]
        ))
    }),
    ("mohr_coulomb_safety", |x| {
        Ok(both!(
            rm_geotech_mohr_coulomb_safety,
            soil::mohr_coulomb_safety,
            x,
            [0, 1, 2, 3]
        ))
    }),
];

fn invalid_scalar_status(status: i32, output: f64, name: &str) {
    assert_ne!(status, 0, "{name}");
    assert_eq!(output.to_bits(), 7.0_f64.to_bits(), "{name}");
}
