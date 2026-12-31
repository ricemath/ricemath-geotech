//! The plain calls and the calls with settings of the modules `settlement`, `slope`, `pile` and
//! `liquefaction`. The rules of `calls.rs` hold here too. `tools/gen_capi.py` reads the macro lines.

use super::{
    N, RM_GEOTECH_ERR_CFG_UNKNOWN_SET, RM_GEOTECH_ERR_MISALIGNED, RM_GEOTECH_ERR_NULL_POINTER,
    RM_GEOTECH_OK, abi_span, align_of, c_char, cfg_status, error_status, fail, finish, guard,
    out_ptr, rm_geotech_detail, size_of, slice, text,
};
use ricemath_geotech::settings::MsfSet;
use ricemath_geotech::{liquefaction, pile, settlement, slope};

// ---------------------------------------------------------------------------------------------------------
// settlement (no function uses a setting, so there is no `_with` call)
export_scalar!(
    rm_geotech_point_load_stress,
    "Stress under a point load, Pa (load in N; r and z in m).",
    settlement::point_load_stress,
    [load, r, z]
);
export_scalar!(
    rm_geotech_line_load_stress,
    "Stress under a line load, Pa (load in N/m; x and z in m).",
    settlement::line_load_stress,
    [load, x, z]
);
export_scalar!(
    rm_geotech_strip_load_stress,
    "Stress at the distance x from the centre line of a strip of width b, Pa.",
    settlement::strip_load_stress,
    [q, x, z, b]
);
export_scalar!(
    rm_geotech_circular_load_stress,
    "Stress under the centre of a circular load of radius a, Pa.",
    settlement::circular_load_stress,
    [q, z, a]
);
export_scalar!(
    rm_geotech_circular_load_stress_at,
    "Stress at the distance r from the centre of a circular load of radius a, Pa.",
    settlement::circular_load_stress_at,
    [q, z, r, a]
);
export_scalar!(
    rm_geotech_rectangular_corner_stress,
    "Stress under the corner of a rectangular load b by l, Pa.",
    settlement::rectangular_corner_stress,
    [q, b, l, z]
);
export_scalar!(
    rm_geotech_rectangular_load_stress,
    "Stress under the point (x, y) of a rectangular load b by l, Pa.",
    settlement::rectangular_load_stress,
    [q, b, l, x, y, z]
);
export_scalar!(
    rm_geotech_primary_consolidation_settlement,
    "Primary consolidation settlement, m (h in m; sigma0, `d_sigma` and pc in Pa).",
    settlement::primary_consolidation_settlement,
    [h, e0, cc, cr, sigma0, d_sigma, pc]
);
export_scalar!(
    rm_geotech_consolidation_time_factor,
    "Time factor cv t / `h_dr^2` (cv in m2/s, t in s, `h_dr` in m).",
    settlement::consolidation_time_factor,
    [cv, t, h_dr]
);
export_scalar!(
    rm_geotech_degree_of_consolidation,
    "Average degree of consolidation from the time factor (Terzaghi series).",
    settlement::degree_of_consolidation,
    [tv]
);
export_scalar!(
    rm_geotech_time_factor_from_degree,
    "Time factor from the average degree of consolidation.",
    settlement::time_factor_from_degree,
    [u]
);
export_scalar!(
    rm_geotech_degree_of_consolidation_at_depth,
    "Degree of consolidation at the depth ratio `z_over_h` (0 to 2) and the time factor.",
    settlement::degree_of_consolidation_at_depth,
    [z_over_h, tv]
);
export_scalar!(
    rm_geotech_degree_of_consolidation_hand,
    "Degree of consolidation by the two short hand forms.",
    settlement::degree_of_consolidation_hand,
    [tv]
);
export_scalar!(
    rm_geotech_immediate_elastic_settlement,
    "Immediate elastic settlement, m (q and es in Pa; b in m).",
    settlement::immediate_elastic_settlement,
    [q, b, es, nu, influence]
);
export_scalar!(
    rm_geotech_corner_influence_factor,
    "Influence factor at the corner of a flexible rectangle on a deep layer.",
    settlement::corner_influence_factor,
    [l_over_b]
);
export_scalar!(
    rm_geotech_centre_influence_factor,
    "Influence factor at the centre of a flexible rectangle on a deep layer.",
    settlement::centre_influence_factor,
    [l_over_b]
);
export_scalar!(
    rm_geotech_secondary_compression_settlement,
    "Secondary compression settlement, m (h in m; t1 and t2 in the same time unit).",
    settlement::secondary_compression_settlement,
    [c_alpha, e_p, h, t1, t2]
);

// ---------------------------------------------------------------------------------------------------------
// slope
export_scalar!(
    rm_geotech_infinite_slope_safety,
    "Safety factor of an infinite slope (beta and phi in rad; h in m; gamma in N/m3; c in Pa).",
    slope::infinite_slope_safety,
    [beta, h, gamma, c, phi]
);
export_scalar!(
    rm_geotech_infinite_slope_safety_water,
    "Safety factor of an infinite slope with a water table at the part m of the depth.",
    slope::infinite_slope_safety_water,
    [beta, h, gamma, gamma_sat, gamma_w, c, phi, m]
);

/// One slice of a slip mass: weight in N per m, width in m, alpha and phi in rad, u and c in Pa.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct rm_geotech_slice {
    /// Weight.
    pub weight: f64,
    /// Width.
    pub width: f64,
    /// Alpha.
    pub alpha: f64,
    /// U.
    pub u: f64,
    /// C.
    pub c: f64,
    /// Phi.
    pub phi: f64,
}

// The Rust `Slice` is read through the pointer of the caller: its layout must be that of the C record.
const _: () = {
    use core::mem::{offset_of, size_of};
    assert!(size_of::<slope::Slice>() == size_of::<rm_geotech_slice>());
    assert!(align_of::<slope::Slice>() == align_of::<rm_geotech_slice>());
    assert!(offset_of!(slope::Slice, weight) == offset_of!(rm_geotech_slice, weight));
    assert!(offset_of!(slope::Slice, width) == offset_of!(rm_geotech_slice, width));
    assert!(offset_of!(slope::Slice, alpha) == offset_of!(rm_geotech_slice, alpha));
    assert!(offset_of!(slope::Slice, u) == offset_of!(rm_geotech_slice, u));
    assert!(offset_of!(slope::Slice, c) == offset_of!(rm_geotech_slice, c));
    assert!(offset_of!(slope::Slice, phi) == offset_of!(rm_geotech_slice, phi));
};

/// The result of the Bishop iteration; `converged` and `low_m_a` are 0 or 1.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_bishop_outcome {
    /// Factor.
    pub factor: f64,
    /// Iterations.
    pub iterations: u32,
    /// Converged.
    pub converged: i32,
    /// Low m a.
    pub low_m_a: i32,
}

unsafe fn slices_ref<'a>(p: *const rm_geotech_slice, n: usize) -> Result<&'a [slope::Slice], i32> {
    if p.is_null() {
        return Err(RM_GEOTECH_ERR_NULL_POINTER);
    }
    if (p as usize) % align_of::<rm_geotech_slice>() != 0 {
        return Err(RM_GEOTECH_ERR_MISALIGNED);
    }
    // SAFETY: the caller gives `n` readable slices; the layout equals that of `Slice` (checked above).
    unsafe { Ok(slice::from_raw_parts(p.cast::<slope::Slice>(), n)) }
}

/// Safety factor of the ordinary method of slices (Fellenius) for `n` slices.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_fellenius_slices(
    slices: *const rm_geotech_slice,
    n: usize,
    out: *mut f64,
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
                            unsafe { slices_ref(slices, n) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_ptr(out) }
                        },
                        detail
                    );
                    match slope::fellenius_slices(s) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { o.write(v) }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (st, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(st, d, detail) }
                            }
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Safety factor of the simplified Bishop method for `n` slices (iteration limit and tolerance).
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_bishop_simplified_slices(
    slices: *const rm_geotech_slice,
    n: usize,
    max_iterations: u32,
    tolerance: f64,
    out: *mut rm_geotech_bishop_outcome,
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
                            unsafe { slices_ref(slices, n) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_ptr(out) }
                        },
                        detail
                    );
                    match slope::bishop_simplified_slices(s, max_iterations, tolerance) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe {
                                    o.write(rm_geotech_bishop_outcome {
                                        factor: v.factor,
                                        iterations: v.iterations,
                                        converged: i32::from(v.converged),
                                        low_m_a: i32::from(v.low_m_a),
                                    })
                                }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (st, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(st, d, detail) }
                            }
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Cut a circle under a straight slope into `n` slices in the buffer of the caller (angles in rad).
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_circle_slices(
    height: f64,
    beta: f64,
    xc: f64,
    yc: f64,
    radius: f64,
    x_left: f64,
    x_right: f64,
    gamma: f64,
    c: f64,
    phi: f64,
    ru: f64,
    out: *mut rm_geotech_slice,
    n: usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    if out.is_null() {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { fail(RM_GEOTECH_ERR_NULL_POINTER, detail) }
                        };
                    }
                    if (out as usize) % align_of::<rm_geotech_slice>() != 0 {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { fail(RM_GEOTECH_ERR_MISALIGNED, detail) }
                        };
                    }
                    // SAFETY: the caller gives `n` writable slices at `out`; the layout is that of `Slice`.
                    let buf = {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe { slice::from_raw_parts_mut(out.cast::<slope::Slice>(), n) }
                    };
                    match slope::circle_slices(
                        height, beta, xc, yc, radius, x_left, x_right, gamma, c, phi, ru, buf,
                    ) {
                        Ok(()) => RM_GEOTECH_OK,
                        Err(e) => {
                            let (st, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(st, d, detail) }
                            }
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------
// pile
export_scalar!(
    rm_geotech_pile_alpha_side,
    "Side resistance by the alpha method, N (cu in Pa; p and l in m).",
    pile::pile_alpha_side,
    [alpha, cu, p, l]
);
export_scalar!(
    rm_geotech_pile_beta,
    "The beta factor from the earth pressure coefficient k and the friction angle delta (rad).",
    pile::pile_beta,
    [k, delta]
);
export_scalar!(
    rm_geotech_pile_beta_side,
    "Side resistance by the beta method, N (`sigma_v_eff` in Pa; p and l in m).",
    pile::pile_beta_side,
    [beta, sigma_v_eff, p, l]
);
export_scalar!(
    rm_geotech_pile_tip,
    "Tip resistance, N (area in m2; c and `sigma_v_eff` in Pa).",
    pile::pile_tip,
    [area, c, nc, sigma_v_eff, nq]
);
export_scalar!(
    rm_geotech_pile_allowable_load,
    "Allowable load from the ultimate load and the factor of safety.",
    pile::pile_allowable_load,
    [q_ult, fs]
);
export_scalar!(
    rm_geotech_pile_alpha_transition,
    "The alpha factor from su and the atmospheric pressure pa (both in Pa), Eq. 6-9.",
    pile::pile_alpha_transition,
    [su, pa, coefficient, exponent]
);
export_scalar!(
    rm_geotech_pile_block_capacity,
    "Capacity of the block of a pile group, N (b, l and z in m).",
    pile::pile_block_capacity,
    [b, l, z, side_shear, base_resistance]
);
export_scalar!(
    rm_geotech_pile_group_capacity,
    "Capacity of a pile group of n piles, N (the smaller of the single piles and the block).",
    pile::pile_group_capacity,
    [n, single, efficiency, block]
);

/// Total capacity: the sum of `n` side resistances (N) and the tip resistance (N).
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_pile_total_capacity(
    side: *const f64,
    n: usize,
    tip: f64,
    out: *mut f64,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    if side.is_null() {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { fail(RM_GEOTECH_ERR_NULL_POINTER, detail) }
                        };
                    }
                    if (side as usize) % align_of::<f64>() != 0 {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { fail(RM_GEOTECH_ERR_MISALIGNED, detail) }
                        };
                    }
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_ptr(out) }
                        },
                        detail
                    );
                    // SAFETY: the caller gives `n` readable doubles at `side`; aligned (checked).
                    let s = {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe { slice::from_raw_parts(side, n) }
                    };
                    match pile::pile_total_capacity(s, tip) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { o.write(v) }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (st, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(st, d, detail) }
                            }
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------
// liquefaction
export_scalar!(
    rm_geotech_cyclic_stress_ratio,
    "Cyclic stress ratio (`sigma_v` and `sigma_v_eff` in Pa), the default `equivalent_stress_fraction`.",
    liquefaction::cyclic_stress_ratio,
    [a_max_over_g, sigma_v, sigma_v_eff, r_d]
);
export_scalar_with!(
    rm_geotech_cyclic_stress_ratio_with,
    "Cyclic stress ratio with the settings (`equivalent_stress_fraction`).",
    liquefaction::cyclic_stress_ratio_with,
    [a_max_over_g, sigma_v, sigma_v_eff, r_d]
);
export_scalar!(
    rm_geotech_magnitude_scaling_factor,
    "Magnitude scaling factor (M/7.5)^n.",
    liquefaction::magnitude_scaling_factor,
    [m, n]
);
export_scalar!(
    rm_geotech_liquefaction_safety,
    "Factor of safety against liquefaction crr75 msf / csr.",
    liquefaction::liquefaction_safety,
    [crr75, msf, csr]
);

/// Magnitude scaling factor with a named exponent set given by its key (a text). An unknown key gives
/// `RM_GEOTECH_ERR_CFG_UNKNOWN_SET`.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_magnitude_scaling_factor_set(
    m: f64,
    set_key: *const c_char,
    set_key_len: usize,
    out: *mut f64,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let key = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { text(set_key, set_key_len) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_ptr(out) }
                        },
                        detail
                    );
                    let Some(set) = MsfSet::by_key(key) else {
                        return cfg_status(
                            &ConfigError {
                                kind: ConfigErrorKind::UnknownSet,
                                line: 0,
                                start: 0,
                                end: abi_span(set_key_len),
                            },
                            detail,
                        );
                    };
                    match liquefaction::magnitude_scaling_factor_set(m, &set) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { o.write(v) }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (st, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(st, d, detail) }
                            }
                        }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}
