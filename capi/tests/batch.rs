//! The batch exports: bits of the plain functions, errors, 4 threads with their own settings.
use core::ffi::c_void;
use ricemath_geotech::settings::Settings;
use ricemath_geotech::soil;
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

fn data(n: u32) -> (Vec<f64>, Vec<f64>) {
    let gs = (0..n).map(|i| 2.5 + f64::from(i % 7) * 0.05).collect();
    let e = (0..n).map(|i| 0.3 + f64::from(i % 11) * 0.07).collect();
    (gs, e)
}

#[test]
fn matches_plain_function_bits() {
    let s = Settings::DEFAULT;
    let (gs, e) = data(200);
    let mut out = vec![0.0; 200];
    let mut d = blank();
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe {
        rm_geotech_unit_weight_dry_batch(
            core::ptr::from_ref(&s).cast::<c_void>(),
            gs.as_ptr(),
            e.as_ptr(),
            200,
            out.as_mut_ptr(),
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_GEOTECH_OK);
    for i in 0..200 {
        let want = soil::unit_weight_dry_with(&s, gs[i], e[i]).unwrap();
        assert_eq!(out[i].to_bits(), want.to_bits());
    }
}

#[test]
fn invalid_element_gives_status_and_index() {
    let gs = [2.65, 2.65, 2.65];
    let e = [0.5, -1.0, 0.6];
    let mut out = [0.0; 3];
    let mut bad = 99usize;
    let mut d = blank();
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe {
        rm_geotech_critical_hydraulic_gradient_batch(
            gs.as_ptr(),
            e.as_ptr(),
            3,
            out.as_mut_ptr(),
            &raw mut bad,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_GEOTECH_ERR_OUT_OF_RANGE);
    assert_eq!(bad, 1);
    assert!(out[1].is_nan() && !out[0].is_nan() && !out[2].is_nan());
}

#[test]
fn pointer_and_length_errors_leave_output_unchanged() {
    let a = [1.0, 2.0];
    let mut out = [7.0, 7.0];
    let mut d = blank();
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe {
        rm_geotech_darcy_velocity_batch(
            core::ptr::null(),
            a.as_ptr(),
            2,
            out.as_mut_ptr(),
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_GEOTECH_ERR_NULL_POINTER);
    assert_eq!(out, [7.0, 7.0]);
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe {
        rm_geotech_darcy_velocity_batch(
            a.as_ptr(),
            a.as_ptr(),
            usize::MAX,
            out.as_mut_ptr(),
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_GEOTECH_ERR_LENGTH);
    assert_eq!(out, [7.0, 7.0]);
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let st = unsafe {
        rm_geotech_void_ratio_from_porosity_batch(
            a.as_ptr(),
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_GEOTECH_OK);
}

#[test]
fn four_threads_own_settings_same_result() {
    let (gs, e) = data(1000);
    let s0 = Settings::DEFAULT;
    let mut want = vec![0.0; 1000];
    let mut d = blank();
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    let run = |s: &Settings, out: &mut [f64], d: &mut rm_geotech_detail| unsafe {
        rm_geotech_unit_weight_saturated_batch(
            core::ptr::from_ref(s).cast::<c_void>(),
            gs.as_ptr(),
            e.as_ptr(),
            1000,
            out.as_mut_ptr(),
            core::ptr::null_mut(),
            core::ptr::from_mut(d),
        )
    };
    assert_eq!(run(&s0, &mut want, &mut d), RM_GEOTECH_OK);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| {
                let s = Settings::DEFAULT;
                let mut out = vec![0.0; 1000];
                let mut d = blank();
                for _ in 0..20 {
                    assert_eq!(run(&s, &mut out, &mut d), RM_GEOTECH_OK);
                    assert!(
                        out.iter()
                            .zip(&want)
                            .all(|(a, b)| a.to_bits() == b.to_bits())
                    );
                }
            });
        }
    });
}
