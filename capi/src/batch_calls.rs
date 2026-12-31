//! The batch calls: one pointer for each input, one length, the results in a buffer of the caller.
//!
//! The Rust functions of `ricemath_geotech::batch` do the work, so each result has the bits of the plain
//! call. `bad_index` (null allowed) gets the index of the first element with an invalid input; that
//! element has NaN in the result buffer and the status is the error of the plain call. After a length
//! or pointer error the result buffer is unchanged.

use super::{
    RM_GEOTECH_ERR_LENGTH, RM_GEOTECH_ERR_MISALIGNED, RM_GEOTECH_ERR_NULL_POINTER, RM_GEOTECH_OK,
    align_of, c_void, error_status, fail, finish, guard, rm_geotech_detail, settings_ref, size_of,
    slice,
};
use ricemath_geotech::batch::{self, BatchResult};

unsafe fn in_slice<'a>(p: *const f64, len: usize) -> Result<&'a [f64], i32> {
    if len > isize::MAX as usize / size_of::<f64>() {
        return Err(RM_GEOTECH_ERR_LENGTH);
    }
    if len == 0 {
        return Ok(&[]);
    }
    if p.is_null() {
        return Err(RM_GEOTECH_ERR_NULL_POINTER);
    }
    if (p as usize) % align_of::<f64>() != 0 {
        return Err(RM_GEOTECH_ERR_MISALIGNED);
    }
    // SAFETY: the caller gives `len` readable `f64` at `p` (aligned, checked) for the call.
    Ok(unsafe { slice::from_raw_parts(p, len) })
}

unsafe fn out_slice<'a>(p: *mut f64, len: usize) -> Result<&'a mut [f64], i32> {
    if len > isize::MAX as usize / size_of::<f64>() {
        return Err(RM_GEOTECH_ERR_LENGTH);
    }
    if len == 0 {
        return Ok(&mut []);
    }
    if p.is_null() {
        return Err(RM_GEOTECH_ERR_NULL_POINTER);
    }
    if (p as usize) % align_of::<f64>() != 0 {
        return Err(RM_GEOTECH_ERR_MISALIGNED);
    }
    // SAFETY: the caller gives `len` writable `f64` at `p` (aligned, checked), with no other access.
    Ok(unsafe { slice::from_raw_parts_mut(p, len) })
}

/// The status of a batch result; writes `bad_index` and the detail.
unsafe fn batch_status(
    r: BatchResult,
    bad_index: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    match r {
        Ok(None) => RM_GEOTECH_OK,
        Ok(Some(e)) => {
            if !bad_index.is_null() {
                // SAFETY: the caller gives null or a writable `size_t`.
                unsafe { bad_index.write(e.index) };
            }
            let (s, d) = error_status(&e.error);
            // SAFETY: same contract as `finish`.
            unsafe { finish(s, d, detail) }
        }
        // SAFETY: same contract as `finish`.
        Err(_) => unsafe { fail(RM_GEOTECH_ERR_LENGTH, detail) },
    }
}

/// Void ratio from the porosity for `len` elements.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_void_ratio_from_porosity_batch(
    porosity: *const f64,
    len: usize,
    out: *mut f64,
    bad_index: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let a = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(porosity, len) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_slice(out, len) }
                        },
                        detail
                    );
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe {
                            batch_status(
                                batch::void_ratio_from_porosity_batch(a, o),
                                bad_index,
                                detail,
                            )
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Effective vertical stress for `len` elements.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_effective_vertical_stress_batch(
    total_stress: *const f64,
    pore_pressure: *const f64,
    len: usize,
    out: *mut f64,
    bad_index: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let a = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(total_stress, len) }
                        },
                        detail
                    );
                    let b = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(pore_pressure, len) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_slice(out, len) }
                        },
                        detail
                    );
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe {
                            batch_status(
                                batch::effective_vertical_stress_batch(a, b, o),
                                bad_index,
                                detail,
                            )
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Darcy velocity for `len` elements.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_darcy_velocity_batch(
    permeability: *const f64,
    gradient: *const f64,
    len: usize,
    out: *mut f64,
    bad_index: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let a = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(permeability, len) }
                        },
                        detail
                    );
                    let b = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(gradient, len) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_slice(out, len) }
                        },
                        detail
                    );
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe {
                            batch_status(batch::darcy_velocity_batch(a, b, o), bad_index, detail)
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Critical hydraulic gradient for `len` elements.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_critical_hydraulic_gradient_batch(
    specific_gravity: *const f64,
    void_ratio: *const f64,
    len: usize,
    out: *mut f64,
    bad_index: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let a = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(specific_gravity, len) }
                        },
                        detail
                    );
                    let b = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(void_ratio, len) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_slice(out, len) }
                        },
                        detail
                    );
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe {
                            batch_status(
                                batch::critical_hydraulic_gradient_batch(a, b, o),
                                bad_index,
                                detail,
                            )
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Dry unit weight for `len` elements, with settings.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_unit_weight_dry_batch(
    settings: *const c_void,
    specific_gravity: *const f64,
    void_ratio: *const f64,
    len: usize,
    out: *mut f64,
    bad_index: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_ref(settings) }
                        },
                        detail
                    );
                    let a = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(specific_gravity, len) }
                        },
                        detail
                    );
                    let b = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(void_ratio, len) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_slice(out, len) }
                        },
                        detail
                    );
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe {
                            batch_status(
                                batch::unit_weight_dry_batch(s, a, b, o),
                                bad_index,
                                detail,
                            )
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Saturated unit weight for `len` elements, with settings.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_unit_weight_saturated_batch(
    settings: *const c_void,
    specific_gravity: *const f64,
    void_ratio: *const f64,
    len: usize,
    out: *mut f64,
    bad_index: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_ref(settings) }
                        },
                        detail
                    );
                    let a = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(specific_gravity, len) }
                        },
                        detail
                    );
                    let b = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(void_ratio, len) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_slice(out, len) }
                        },
                        detail
                    );
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe {
                            batch_status(
                                batch::unit_weight_saturated_batch(s, a, b, o),
                                bad_index,
                                detail,
                            )
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Mohr-Coulomb shear strength for `len` elements.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_mohr_coulomb_shear_strength_batch(
    cohesion: *const f64,
    effective_stress: *const f64,
    friction_angle: *const f64,
    len: usize,
    out: *mut f64,
    bad_index: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let a = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(cohesion, len) }
                        },
                        detail
                    );
                    let b = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(effective_stress, len) }
                        },
                        detail
                    );
                    let c = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { in_slice(friction_angle, len) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_slice(out, len) }
                        },
                        detail
                    );
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe {
                            batch_status(
                                batch::mohr_coulomb_shear_strength_batch(a, b, c, o),
                                bad_index,
                                detail,
                            )
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}
