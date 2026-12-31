//! The calls with uncertainty of the modules: the `_u` form (a `rm_geotech_measured` for each input) and the
//! `_propagate` form (values, standard deviations, an optional correlation matrix row by row, and the gradient
//! in a caller buffer). A warning is a field of the result and never an error. A result that is not available
//! has the status `RM_GEOTECH_ERR_UNAVAILABLE` and the reason in the detail struct. After an error the outputs
//! are unchanged. `tools/gen_capi.py` reads the table `forms_table!` of this file for the header.

use super::{
    Measured, N, RM_GEOTECH_ERR_NULL_POINTER, RM_GEOTECH_ERR_OUT_OF_RANGE,
    RM_GEOTECH_ERR_UNAVAILABLE, RM_GEOTECH_OK, Settings, Uncertain, UncertainError, c_void, fail,
    finish, guard, out_ptr, rm_geotech_detail, rm_geotech_measured, rm_geotech_uncertain,
    settings_ref, slice, uncertain_error_status, uncertain_to_c,
};
use ricemath_geotech::uncertain::Propagated;
use ricemath_geotech::{bearing, liquefaction, pile, settlement, slope, soil, wall};

fn to_measured(
    m: rm_geotech_measured,
    name: &'static str,
) -> Result<Measured<f64>, UncertainError> {
    Measured::new(m.value, m.std_dev).map_err(|_| UncertainError::BadStdDev { input: name })
}

/// Write an uncertain result or give the status of its error.
unsafe fn report_u(
    r: Result<Uncertain<f64>, UncertainError>,
    out: *mut rm_geotech_uncertain,
    detail: *mut rm_geotech_detail,
) -> i32 {
    match r {
        Ok(u) => {
            // SAFETY: `out` is not null (checked by the caller) and writable by the contract of the export.
            unsafe { out.write(uncertain_to_c(&u)) };
            RM_GEOTECH_OK
        }
        Err(e) => {
            let (s, d) = uncertain_error_status(&e);
            // SAFETY: `detail` is null or writable by the contract of every export.
            unsafe { finish(s, d, detail) }
        }
    }
}

/// The shared body of each `_propagate` export: read the arrays, call, write the result and the gradient.
unsafe fn propagate_call<const N: usize>(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut rm_geotech_uncertain,
    gradient: *mut f64,
    detail: *mut rm_geotech_detail,
    f: impl FnOnce(
        &[f64; N],
        &[f64; N],
        Option<&[[f64; N]; N]>,
    ) -> Result<Propagated<f64, N>, UncertainError>,
) -> i32 {
    if values.is_null() || std_devs.is_null() || out.is_null() {
        // SAFETY: same contract as `finish`.
        return unsafe { fail(RM_GEOTECH_ERR_NULL_POINTER, detail) };
    }
    let mut v = [0.0; N];
    let mut s = [0.0; N];
    // SAFETY: the caller gives N readable doubles at `values` and at `std_devs`.
    {
        v.copy_from_slice({
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            unsafe { slice::from_raw_parts(values, N) }
        });
        s.copy_from_slice({
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            unsafe { slice::from_raw_parts(std_devs, N) }
        });
    }
    let mut c = [[0.0; N]; N];
    if !correlation.is_null() {
        // SAFETY: the caller gives N*N readable doubles (row by row) at `correlation`, or null.
        let flat = unsafe { slice::from_raw_parts(correlation, N * N) };
        for (row, chunk) in c.iter_mut().zip(flat.chunks(N)) {
            row.copy_from_slice(chunk);
        }
    }
    match f(
        &v,
        &s,
        if correlation.is_null() {
            None
        } else {
            Some(&c)
        },
    ) {
        Ok(p) => {
            // SAFETY: `out` is not null (checked); `gradient` is null or has N writable doubles.
            {
                {
                    // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                    unsafe { out.write(uncertain_to_c(&p.output)) }
                };
                if !gradient.is_null() {
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe { slice::from_raw_parts_mut(gradient, N) }
                    }
                    .copy_from_slice(&p.gradient);
                }
            }
            RM_GEOTECH_OK
        }
        Err(e) => {
            let (st, d) = uncertain_error_status(&e);
            // SAFETY: `detail` is null or writable by the contract of every export.
            unsafe { finish(st, d, detail) }
        }
    }
}

/// A `_u` export: one `rm_geotech_measured` for each input.
macro_rules! export_u {
    ($name:ident, $doc:expr, $f:path, [$($a:ident),+]) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        /// # Safety
        /// Non-null input pointers must be aligned and readable for their stated lengths; settings
        /// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
        pub unsafe extern "C" fn $name(
            $($a: rm_geotech_measured,)+
            out: *mut rm_geotech_uncertain,
            detail: *mut rm_geotech_detail,
        ) -> i32 {
            // SAFETY: the contract of this export is in the header.
            {
                {
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
{ let call = || {
                    let o = tri!({
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { out_ptr(out) }
}, detail);
                    let r = (|| $f($(to_measured($a, stringify!($a))?),+))();
                    {
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { report_u(r, o, detail) }
}
                };
// SAFETY: detail is null or a live writable detail record under the export contract.
unsafe { guard(detail, call) }
}
}
            }
        }
    };
}

/// A `_u` export with the settings block first.
macro_rules! export_u_with {
    ($name:ident, $doc:expr, $f:path, [$($a:ident),+]) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        /// # Safety
        /// Non-null input pointers must be aligned and readable for their stated lengths; settings
        /// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
        pub unsafe extern "C" fn $name(
            settings: *const c_void,
            $($a: rm_geotech_measured,)+
            out: *mut rm_geotech_uncertain,
            detail: *mut rm_geotech_detail,
        ) -> i32 {
            // SAFETY: the contract of this export is in the header.
            {
                {
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
{ let call = || {
                    let st = tri!({
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { settings_ref(settings) }
}, detail);
                    let o = tri!({
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { out_ptr(out) }
}, detail);
                    let r = (|| $f(st, $(to_measured($a, stringify!($a))?),+))();
                    {
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { report_u(r, o, detail) }
}
                };
// SAFETY: detail is null or a live writable detail record under the export contract.
unsafe { guard(detail, call) }
}
}
            }
        }
    };
}

/// A `_propagate` export.
macro_rules! export_propagate {
    ($name:ident, $doc:expr, $f:path, $n:expr) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        /// # Safety
        /// Non-null input pointers must be aligned and readable for their stated lengths; settings
        /// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
        pub unsafe extern "C" fn $name(
            values: *const f64,
            std_devs: *const f64,
            correlation: *const f64,
            out: *mut rm_geotech_uncertain,
            gradient: *mut f64,
            detail: *mut rm_geotech_detail,
        ) -> i32 {
            // SAFETY: the contract of this export is in the header.
            {
                {
                    // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                    {
                        let call = || {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe {
                                    propagate_call::<{ $n }>(
                                        values,
                                        std_devs,
                                        correlation,
                                        out,
                                        gradient,
                                        detail,
                                        |v, s, c| $f(v, s, c),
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
    };
}

/// A `_propagate` export with the settings block first.
macro_rules! export_propagate_with {
    ($name:ident, $doc:expr, $f:path, $n:expr) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        /// # Safety
        /// Non-null input pointers must be aligned and readable for their stated lengths; settings
        /// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
        pub unsafe extern "C" fn $name(
            settings: *const c_void,
            values: *const f64,
            std_devs: *const f64,
            correlation: *const f64,
            out: *mut rm_geotech_uncertain,
            gradient: *mut f64,
            detail: *mut rm_geotech_detail,
        ) -> i32 {
            // SAFETY: the contract of this export is in the header.
            {
                {
                    // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                    {
                        let call = || {
                            let st = tri!(
                                {
                                    // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                    unsafe { settings_ref(settings) }
                                },
                                detail
                            );
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe {
                                    propagate_call::<{ $n }>(
                                        values,
                                        std_devs,
                                        correlation,
                                        out,
                                        gradient,
                                        detail,
                                        |v, s, c| $f(st, v, s, c),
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
    };
}

/// The one table of the forms that are equal: C name of `_u`, C name of `_propagate`, the two Rust functions
/// and the inputs. It writes both exports of each row and the list `FORMS` that the tests compare with the
/// public functions of the crate.
/// The function name of a row: the last segment of its path.
#[doc(hidden)]
#[must_use]
pub fn row_name(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path).trim()
}

/// The most inputs of one row.
pub const MAX_INPUTS: usize = 12;

macro_rules! forms_table {
    (
        plain { $(($cu:ident, $cp:ident, $fu:path, $fp:path, [$($a:ident),+]),)+ }
        with_settings { $(($wcu:ident, $wcp:ident, $wfu:path, $wfp:path, [$($wa:ident),+]),)+ }
    ) => {
        $(
            export_u!($cu, concat!("`_u` form: a value and a standard deviation for each input of `", stringify!($fu), "`."), $fu, [$($a),+]);
            export_propagate!($cp, concat!("`_propagate` form of `", stringify!($fp), "`: the gradient has one entry for each input."), $fp, [$(stringify!($a)),+].len());
        )+
        $(
            export_u_with!($wcu, concat!("`_u` form with settings: `", stringify!($wfu), "`."), $wfu, [$($wa),+]);
            export_propagate_with!($wcp, concat!("`_propagate` form with settings of `", stringify!($wfp), "`: the gradient has one entry for each input."), $wfp, [$(stringify!($wa)),+].len());
        )+

        /// Each row of the table: the name of the `_u` function, the name of the `_propagate` function, the
        /// number of inputs and whether the call takes the settings block.
        pub const FORMS: &[(&str, &str, usize, bool)] = &[
            $((stringify!($fu), stringify!($fp), [$(stringify!($a)),+].len(), false),)+
            $((stringify!($wfu), stringify!($wfp), [$(stringify!($wa)),+].len(), true),)+
        ];

        /// The Rust `_propagate` call of the row `name` (default settings): the output and the gradient in the
        /// first entries of the array. For the tests; `None` when the name or the length is not known.
        #[doc(hidden)]
        #[must_use]
        pub fn rust_reference(
            name: &str,
            values: &[f64],
            std_devs: &[f64],
        ) -> Option<Result<(Uncertain<f64>, [f64; MAX_INPUTS]), UncertainError>> {
            $(
                if name == row_name(stringify!($fp)) {
                    let v: [f64; { [$(stringify!($a)),+].len() }] = values.try_into().ok()?;
                    let s: [f64; { [$(stringify!($a)),+].len() }] = std_devs.try_into().ok()?;
                    return Some($fp(&v, &s, None).map(|p| {
                        let mut g = [0.0; MAX_INPUTS];
                        g[..p.gradient.len()].copy_from_slice(&p.gradient);
                        (p.output, g)
                    }));
                }
            )+
            $(
                if name == row_name(stringify!($wfp)) {
                    let v: [f64; { [$(stringify!($wa)),+].len() }] = values.try_into().ok()?;
                    let s: [f64; { [$(stringify!($wa)),+].len() }] = std_devs.try_into().ok()?;
                    return Some($wfp(&Settings::DEFAULT, &v, &s, None).map(|p| {
                        let mut g = [0.0; MAX_INPUTS];
                        g[..p.gradient.len()].copy_from_slice(&p.gradient);
                        (p.output, g)
                    }));
                }
            )+
            None
        }

        /// The C `_propagate` export of the row `name`, called with the default settings block when the row
        /// takes one. For the tests; `None` when the name is not known.
        #[doc(hidden)]
        #[must_use]
                pub unsafe fn c_propagate(
            name: &str,
            values: *const f64,
            std_devs: *const f64,
            correlation: *const f64,
            out: *mut rm_geotech_uncertain,
            gradient: *mut f64,
            detail: *mut rm_geotech_detail,
        ) -> Option<i32> {
            $(
                if name == row_name(stringify!($fp)) {
                    // SAFETY: the caller keeps the contract of the export.
                    return Some(unsafe { $cp(values, std_devs, correlation, out, gradient, detail) });
                }
            )+
            $(
                if name == row_name(stringify!($wfp)) {
                    let dflt = Settings::DEFAULT;
                    let d: *const c_void = (&raw const dflt).cast();
                    // SAFETY: the caller keeps the contract of the export; `d` points to valid settings.
                    return Some(unsafe { $wcp(d, values, std_devs, correlation, out, gradient, detail) });
                }
            )+
            None
        }

        /// The C `_u` export of the row whose `_propagate` function is `name`, with the default settings
        /// block when the row takes one. `measured` has one entry for each input. For the tests.
        #[doc(hidden)]
        #[must_use]
        pub unsafe fn c_u(
            name: &str,
            measured: &[rm_geotech_measured],
            out: *mut rm_geotech_uncertain,
            detail: *mut rm_geotech_detail,
        ) -> Option<i32> {
            $(
                if name == row_name(stringify!($fp)) {
                    let [$($a),+]: [rm_geotech_measured; { [$(stringify!($a)),+].len() }] = measured.try_into().ok()?;
                    // SAFETY: the caller keeps the contract of the export.
                    return Some(unsafe { $cu($($a,)+ out, detail) });
                }
            )+
            $(
                if name == row_name(stringify!($wfp)) {
                    let [$($wa),+]: [rm_geotech_measured; { [$(stringify!($wa)),+].len() }] = measured.try_into().ok()?;
                    let dflt = Settings::DEFAULT;
                    let d: *const c_void = (&raw const dflt).cast();
                    // SAFETY: the caller keeps the contract of the export; `d` points to valid settings.
                    return Some(unsafe { $wcu(d, $($wa,)+ out, detail) });
                }
            )+
            None
        }
    };
}

forms_table! {
    plain {
    (rm_geotech_void_ratio_from_porosity_u, rm_geotech_void_ratio_from_porosity_propagate, soil::void_ratio_from_porosity_u, soil::void_ratio_from_porosity_propagate, [porosity]),
    (rm_geotech_porosity_from_void_ratio_u, rm_geotech_porosity_from_void_ratio_propagate, soil::porosity_from_void_ratio_u, soil::porosity_from_void_ratio_propagate, [void_ratio]),
    (rm_geotech_void_ratio_from_volumes_u, rm_geotech_void_ratio_from_volumes_propagate, soil::void_ratio_from_volumes_u, soil::void_ratio_from_volumes_propagate, [void_volume, solid_volume]),
    (rm_geotech_porosity_from_volumes_u, rm_geotech_porosity_from_volumes_propagate, soil::porosity_from_volumes_u, soil::porosity_from_volumes_propagate, [void_volume, total_volume]),
    (rm_geotech_degree_of_saturation_u, rm_geotech_degree_of_saturation_propagate, soil::degree_of_saturation_u, soil::degree_of_saturation_propagate, [water_volume, void_volume]),
    (rm_geotech_water_content_u, rm_geotech_water_content_propagate, soil::water_content_u, soil::water_content_propagate, [water_mass, solid_mass]),
    (rm_geotech_saturation_from_water_content_u, rm_geotech_saturation_from_water_content_propagate, soil::saturation_from_water_content_u, soil::saturation_from_water_content_propagate, [water_content, specific_gravity, void_ratio]),
    (rm_geotech_relative_density_u, rm_geotech_relative_density_propagate, soil::relative_density_u, soil::relative_density_propagate, [void_ratio, e_max, e_min]),
    (rm_geotech_effective_vertical_stress_u, rm_geotech_effective_vertical_stress_propagate, soil::effective_vertical_stress_u, soil::effective_vertical_stress_propagate, [total_stress, pore_pressure]),
    (rm_geotech_darcy_velocity_u, rm_geotech_darcy_velocity_propagate, soil::darcy_velocity_u, soil::darcy_velocity_propagate, [permeability, gradient]),
    (rm_geotech_darcy_flow_u, rm_geotech_darcy_flow_propagate, soil::darcy_flow_u, soil::darcy_flow_propagate, [permeability, gradient, area]),
    (rm_geotech_seepage_velocity_u, rm_geotech_seepage_velocity_propagate, soil::seepage_velocity_u, soil::seepage_velocity_propagate, [permeability, gradient, porosity]),
    (rm_geotech_critical_hydraulic_gradient_u, rm_geotech_critical_hydraulic_gradient_propagate, soil::critical_hydraulic_gradient_u, soil::critical_hydraulic_gradient_propagate, [specific_gravity, void_ratio]),
    (rm_geotech_exit_gradient_safety_u, rm_geotech_exit_gradient_safety_propagate, soil::exit_gradient_safety_u, soil::exit_gradient_safety_propagate, [critical_gradient, exit_gradient]),
    (rm_geotech_mohr_coulomb_shear_strength_u, rm_geotech_mohr_coulomb_shear_strength_propagate, soil::mohr_coulomb_shear_strength_u, soil::mohr_coulomb_shear_strength_propagate, [cohesion, effective_stress, friction_angle]),
    (rm_geotech_mohr_coulomb_safety_u, rm_geotech_mohr_coulomb_safety_propagate, soil::mohr_coulomb_safety_u, soil::mohr_coulomb_safety_propagate, [major_stress, minor_stress, cohesion, friction_angle]),
    (rm_geotech_rankine_ka_u, rm_geotech_rankine_ka_propagate, wall::rankine_ka_u, wall::rankine_ka_propagate, [phi, beta]),
    (rm_geotech_rankine_kp_u, rm_geotech_rankine_kp_propagate, wall::rankine_kp_u, wall::rankine_kp_propagate, [phi, beta]),
    (rm_geotech_rankine_tension_crack_depth_u, rm_geotech_rankine_tension_crack_depth_propagate, wall::rankine_tension_crack_depth_u, wall::rankine_tension_crack_depth_propagate, [c, gamma, ka]),
    (rm_geotech_coulomb_ka_u, rm_geotech_coulomb_ka_propagate, wall::coulomb_ka_u, wall::coulomb_ka_propagate, [phi, delta, beta, theta]),
    (rm_geotech_coulomb_kp_u, rm_geotech_coulomb_kp_propagate, wall::coulomb_kp_u, wall::coulomb_kp_propagate, [phi, delta, beta, theta]),
    (rm_geotech_at_rest_coefficient_u, rm_geotech_at_rest_coefficient_propagate, wall::at_rest_coefficient_u, wall::at_rest_coefficient_propagate, [phi, ocr]),
    (rm_geotech_mononobe_okabe_ka_u, rm_geotech_mononobe_okabe_ka_propagate, wall::mononobe_okabe_ka_u, wall::mononobe_okabe_ka_propagate, [phi, delta, beta, theta, kh, kv]),
    (rm_geotech_mononobe_okabe_kp_u, rm_geotech_mononobe_okabe_kp_propagate, wall::mononobe_okabe_kp_u, wall::mononobe_okabe_kp_propagate, [phi, delta, beta, theta, kh, kv]),
    (rm_geotech_mononobe_okabe_force_u, rm_geotech_mononobe_okabe_force_propagate, wall::mononobe_okabe_force_u, wall::mononobe_okabe_force_propagate, [phi, delta, beta, theta, kh, kv, gamma, h]),
    (rm_geotech_overturning_safety_factor_u, rm_geotech_overturning_safety_factor_propagate, wall::overturning_safety_factor_u, wall::overturning_safety_factor_propagate, [resisting_moment, overturning_moment]),
    (rm_geotech_sliding_safety_factor_u, rm_geotech_sliding_safety_factor_propagate, wall::sliding_safety_factor_u, wall::sliding_safety_factor_propagate, [vertical, base_friction, adhesion, b, passive, horizontal]),
    (rm_geotech_eccentricity_u, rm_geotech_eccentricity_propagate, wall::eccentricity_u, wall::eccentricity_propagate, [b, resisting_moment, overturning_moment, vertical]),
    (rm_geotech_base_pressure_max_u, rm_geotech_base_pressure_max_propagate, wall::base_pressure_max_u, wall::base_pressure_max_propagate, [vertical, b, e]),
    (rm_geotech_base_pressure_min_u, rm_geotech_base_pressure_min_propagate, wall::base_pressure_min_u, wall::base_pressure_min_propagate, [vertical, b, e]),
    (rm_geotech_point_load_stress_u, rm_geotech_point_load_stress_propagate, settlement::point_load_stress_u, settlement::point_load_stress_propagate, [load, r, z]),
    (rm_geotech_line_load_stress_u, rm_geotech_line_load_stress_propagate, settlement::line_load_stress_u, settlement::line_load_stress_propagate, [load, x, z]),
    (rm_geotech_strip_load_stress_u, rm_geotech_strip_load_stress_propagate, settlement::strip_load_stress_u, settlement::strip_load_stress_propagate, [q, x, z, b]),
    (rm_geotech_circular_load_stress_u, rm_geotech_circular_load_stress_propagate, settlement::circular_load_stress_u, settlement::circular_load_stress_propagate, [q, z, a]),
    (rm_geotech_circular_load_stress_at_u, rm_geotech_circular_load_stress_at_propagate, settlement::circular_load_stress_at_u, settlement::circular_load_stress_at_propagate, [q, z, r, a]),
    (rm_geotech_rectangular_corner_stress_u, rm_geotech_rectangular_corner_stress_propagate, settlement::rectangular_corner_stress_u, settlement::rectangular_corner_stress_propagate, [q, b, l, z]),
    (rm_geotech_rectangular_load_stress_u, rm_geotech_rectangular_load_stress_propagate, settlement::rectangular_load_stress_u, settlement::rectangular_load_stress_propagate, [q, b, l, x, y, z]),
    (rm_geotech_primary_consolidation_settlement_u, rm_geotech_primary_consolidation_settlement_propagate, settlement::primary_consolidation_settlement_u, settlement::primary_consolidation_settlement_propagate, [h, e0, cc, cr, sigma0, d_sigma, pc]),
    (rm_geotech_consolidation_time_factor_u, rm_geotech_consolidation_time_factor_propagate, settlement::consolidation_time_factor_u, settlement::consolidation_time_factor_propagate, [cv, t, h_dr]),
    (rm_geotech_degree_of_consolidation_u, rm_geotech_degree_of_consolidation_propagate, settlement::degree_of_consolidation_u, settlement::degree_of_consolidation_propagate, [tv]),
    (rm_geotech_time_factor_from_degree_u, rm_geotech_time_factor_from_degree_propagate, settlement::time_factor_from_degree_u, settlement::time_factor_from_degree_propagate, [u]),
    (rm_geotech_degree_of_consolidation_at_depth_u, rm_geotech_degree_of_consolidation_at_depth_propagate, settlement::degree_of_consolidation_at_depth_u, settlement::degree_of_consolidation_at_depth_propagate, [z_over_h, tv]),
    (rm_geotech_degree_of_consolidation_hand_u, rm_geotech_degree_of_consolidation_hand_propagate, settlement::degree_of_consolidation_hand_u, settlement::degree_of_consolidation_hand_propagate, [tv]),
    (rm_geotech_immediate_elastic_settlement_u, rm_geotech_immediate_elastic_settlement_propagate, settlement::immediate_elastic_settlement_u, settlement::immediate_elastic_settlement_propagate, [q, b, es, nu, influence]),
    (rm_geotech_corner_influence_factor_u, rm_geotech_corner_influence_factor_propagate, settlement::corner_influence_factor_u, settlement::corner_influence_factor_propagate, [l_over_b]),
    (rm_geotech_centre_influence_factor_u, rm_geotech_centre_influence_factor_propagate, settlement::centre_influence_factor_u, settlement::centre_influence_factor_propagate, [l_over_b]),
    (rm_geotech_secondary_compression_settlement_u, rm_geotech_secondary_compression_settlement_propagate, settlement::secondary_compression_settlement_u, settlement::secondary_compression_settlement_propagate, [c_alpha, e_p, h, t1, t2]),
    (rm_geotech_infinite_slope_safety_u, rm_geotech_infinite_slope_safety_propagate, slope::infinite_slope_safety_u, slope::infinite_slope_safety_propagate, [beta, h, gamma, c, phi]),
    (rm_geotech_infinite_slope_safety_water_u, rm_geotech_infinite_slope_safety_water_propagate, slope::infinite_slope_safety_water_u, slope::infinite_slope_safety_water_propagate, [beta, h, gamma, gamma_sat, gamma_w, c, phi, m]),
    (rm_geotech_pile_alpha_side_u, rm_geotech_pile_alpha_side_propagate, pile::pile_alpha_side_u, pile::pile_alpha_side_propagate, [alpha, cu, p, l]),
    (rm_geotech_pile_beta_u, rm_geotech_pile_beta_propagate, pile::pile_beta_u, pile::pile_beta_propagate, [k, delta]),
    (rm_geotech_pile_beta_side_u, rm_geotech_pile_beta_side_propagate, pile::pile_beta_side_u, pile::pile_beta_side_propagate, [beta, sigma_v_eff, p, l]),
    (rm_geotech_pile_tip_u, rm_geotech_pile_tip_propagate, pile::pile_tip_u, pile::pile_tip_propagate, [area, c, nc, sigma_v_eff, nq]),
    (rm_geotech_pile_allowable_load_u, rm_geotech_pile_allowable_load_propagate, pile::pile_allowable_load_u, pile::pile_allowable_load_propagate, [q_ult, fs]),
    (rm_geotech_pile_alpha_transition_u, rm_geotech_pile_alpha_transition_propagate, pile::pile_alpha_transition_u, pile::pile_alpha_transition_propagate, [su, pa, coefficient, exponent]),
    (rm_geotech_pile_block_capacity_u, rm_geotech_pile_block_capacity_propagate, pile::pile_block_capacity_u, pile::pile_block_capacity_propagate, [b, l, z, side_shear, base_resistance]),
    (rm_geotech_pile_group_capacity_u, rm_geotech_pile_group_capacity_propagate, pile::pile_group_capacity_u, pile::pile_group_capacity_propagate, [n, single, efficiency, block]),
    (rm_geotech_magnitude_scaling_factor_u, rm_geotech_magnitude_scaling_factor_propagate, liquefaction::magnitude_scaling_factor_u, liquefaction::magnitude_scaling_factor_propagate, [m, n]),
    (rm_geotech_liquefaction_safety_u, rm_geotech_liquefaction_safety_propagate, liquefaction::liquefaction_safety_u, liquefaction::liquefaction_safety_propagate, [crr75, msf, csr]),
    (rm_geotech_meyerhof_bearing_capacity_u, rm_geotech_meyerhof_bearing_capacity_propagate, bearing::meyerhof_bearing_capacity_u, bearing::meyerhof_bearing_capacity_propagate, [c, q, gamma, b, l, df, phi, theta]),
    (rm_geotech_hansen_bearing_capacity_u, rm_geotech_hansen_bearing_capacity_propagate, bearing::hansen_bearing_capacity_u, bearing::hansen_bearing_capacity_propagate, [c, q, gamma, b, l, df, phi, v, h, ca, eta, beta]),
    (rm_geotech_general_bearing_capacity_u, rm_geotech_general_bearing_capacity_propagate, bearing::general_bearing_capacity_u, bearing::general_bearing_capacity_propagate, [c, q, gamma, b, nc, nq, ng, pc, pq, pg]),
    (rm_geotech_gross_factor_of_safety_u, rm_geotech_gross_factor_of_safety_propagate, bearing::gross_factor_of_safety_u, bearing::gross_factor_of_safety_propagate, [q_ult, q_applied]),
    (rm_geotech_net_factor_of_safety_u, rm_geotech_net_factor_of_safety_propagate, bearing::net_factor_of_safety_u, bearing::net_factor_of_safety_propagate, [q_ult, q_applied, q0]),
    }
    with_settings {
    (rm_geotech_unit_weight_dry_u, rm_geotech_unit_weight_dry_propagate, soil::unit_weight_dry_u, soil::unit_weight_dry_propagate, [specific_gravity, void_ratio]),
    (rm_geotech_unit_weight_moist_u, rm_geotech_unit_weight_moist_propagate, soil::unit_weight_moist_u, soil::unit_weight_moist_propagate, [specific_gravity, void_ratio, saturation]),
    (rm_geotech_unit_weight_saturated_u, rm_geotech_unit_weight_saturated_propagate, soil::unit_weight_saturated_u, soil::unit_weight_saturated_propagate, [specific_gravity, void_ratio]),
    (rm_geotech_unit_weight_buoyant_u, rm_geotech_unit_weight_buoyant_propagate, soil::unit_weight_buoyant_u, soil::unit_weight_buoyant_propagate, [specific_gravity, void_ratio]),
    }
}

// ---------------------------------------------------------------------------------------------------------
// Terzaghi: the shape and the local-shear flag are extra arguments, so the rows are written by hand.

fn terzaghi_shape(shape: i32) -> Result<bearing::TerzaghiShape, i32> {
    match shape {
        0 => Ok(bearing::TerzaghiShape::Continuous),
        1 => Ok(bearing::TerzaghiShape::Square),
        2 => Ok(bearing::TerzaghiShape::Circular),
        _ => Err(RM_GEOTECH_ERR_OUT_OF_RANGE),
    }
}

/// `_u` form of `terzaghi_bearing_capacity`: `shape` is 0 (continuous), 1 (square) or 2 (circular);
/// `local_shear` is 0 or not 0. A friction angle above the table gives the warning `outside_calibration`.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_terzaghi_bearing_capacity_u(
    settings: *const c_void,
    c: rm_geotech_measured,
    q: rm_geotech_measured,
    gamma: rm_geotech_measured,
    b: rm_geotech_measured,
    phi: rm_geotech_measured,
    shape: i32,
    local_shear: i32,
    out: *mut rm_geotech_uncertain,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let st = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_ref(settings) }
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
                    let sh = tri!(terzaghi_shape(shape), detail);
                    let r = (|| {
                        bearing::terzaghi_bearing_capacity_u(
                            st,
                            to_measured(c, "c")?,
                            to_measured(q, "q")?,
                            to_measured(gamma, "gamma")?,
                            to_measured(b, "b")?,
                            to_measured(phi, "phi")?,
                            sh,
                            local_shear != 0,
                        )
                    })();
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe { report_u(r, o, detail) }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// `_propagate` form of `terzaghi_bearing_capacity`: 5 inputs (c, q, gamma, b, phi); `correlation` has 5x5
/// numbers row by row or is null; `gradient` has 5 numbers or is null.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_terzaghi_bearing_capacity_propagate(
    settings: *const c_void,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    shape: i32,
    local_shear: i32,
    out: *mut rm_geotech_uncertain,
    gradient: *mut f64,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let st = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_ref(settings) }
                        },
                        detail
                    );
                    let sh = tri!(terzaghi_shape(shape), detail);
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe {
                            propagate_call::<5>(
                                values,
                                std_devs,
                                correlation,
                                out,
                                gradient,
                                detail,
                                |v, s, c| {
                                    bearing::terzaghi_bearing_capacity_propagate(
                                        st,
                                        v,
                                        s,
                                        c,
                                        sh,
                                        local_shear != 0,
                                    )
                                },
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

// ---------------------------------------------------------------------------------------------------------
// Cyclic stress ratio: the `_u` form has 4 inputs and the `_propagate` form has 5 (the first is the setting
// `equivalent_stress_fraction`), so these rows are not in the table.

export_u!(
    rm_geotech_cyclic_stress_ratio_u,
    "`_u` form of `cyclic_stress_ratio` with the default setting.",
    liquefaction::cyclic_stress_ratio_u,
    [a_max_over_g, sigma_v, sigma_v_eff, r_d]
);
export_u_with!(
    rm_geotech_cyclic_stress_ratio_with_u,
    "`_u` form of `cyclic_stress_ratio_with`; the standard deviation of the setting counts.",
    liquefaction::cyclic_stress_ratio_with_u,
    [a_max_over_g, sigma_v, sigma_v_eff, r_d]
);
export_propagate!(
    rm_geotech_cyclic_stress_ratio_propagate,
    "`_propagate` form of `cyclic_stress_ratio`: 5 inputs, the first is `equivalent_stress_fraction`; `correlation` has 5x5 numbers or is null; `gradient` has 5 numbers or is null.",
    liquefaction::cyclic_stress_ratio_propagate,
    5
);
