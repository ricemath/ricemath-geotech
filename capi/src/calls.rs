//! The plain calls and the calls with settings of the modules `soil`, `bearing` and `wall`.
//!
//! Each call writes its result through an out pointer and gives the status. A call with the suffix `_with`
//! takes the settings block as its first argument. A slice is a pointer and a length. After an error the
//! outputs are unchanged. `tools/gen_capi.py` reads the macro lines of this file for the header.

use super::{
    N, RM_GEOTECH_ERR_CFG_UNKNOWN_SET, RM_GEOTECH_ERR_MISALIGNED, RM_GEOTECH_ERR_NULL_POINTER,
    RM_GEOTECH_OK, align_of, c_char, c_void, cfg_status, error_status, fail, finish, guard,
    out_ptr, rm_geotech_detail, settings_ref, slice, text,
};
use ricemath_geotech::soil;

/// A plain call: `f64` arguments, one `f64` result.
macro_rules! export_scalar {
    ($name:ident, $doc:literal, $f:path, [$($a:ident),+]) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        /// # Safety
        /// Non-null input pointers must be aligned and readable for their stated lengths; settings
        /// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
        pub unsafe extern "C" fn $name(
            $($a: f64,)+
            out: *mut f64,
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
                    match $f($($a),+) {
                        Ok(v) => {
                            {
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { o.write(v) }
};
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            {
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { finish(s, d, detail) }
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
    };
}

/// A call with settings: the settings block first, then `f64` arguments, one `f64` result.
macro_rules! export_scalar_with {
    ($name:ident, $doc:literal, $f:path, [$($a:ident),+]) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        /// # Safety
        /// Non-null input pointers must be aligned and readable for their stated lengths; settings
        /// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
        pub unsafe extern "C" fn $name(
            settings: *const c_void,
            $($a: f64,)+
            out: *mut f64,
            detail: *mut rm_geotech_detail,
        ) -> i32 {
            // SAFETY: the contract of this export is in the header.
            {
                {
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
{ let call = || {
                    let s = tri!({
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { settings_ref(settings) }
}, detail);
                    let o = tri!({
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { out_ptr(out) }
}, detail);
                    match $f(s, $($a),+) {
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
    };
}

/// A plain call with a record result (the record has a `From` impl).
macro_rules! export_record {
    ($name:ident, $doc:literal, $f:path, [$($a:ident),+], $rec:ident) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        /// # Safety
        /// Non-null input pointers must be aligned and readable for their stated lengths; settings
        /// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
        pub unsafe extern "C" fn $name(
            $($a: f64,)+
            out: *mut $rec,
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
                    match $f($($a),+) {
                        Ok(v) => {
                            {
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { o.write($rec::from(v)) }
};
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            {
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { finish(s, d, detail) }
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
    };
}

/// A call with settings and a record result.
macro_rules! export_record_with {
    ($name:ident, $doc:literal, $f:path, [$($a:ident),+], $rec:ident) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        /// # Safety
        /// Non-null input pointers must be aligned and readable for their stated lengths; settings
        /// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
        pub unsafe extern "C" fn $name(
            settings: *const c_void,
            $($a: f64,)+
            out: *mut $rec,
            detail: *mut rm_geotech_detail,
        ) -> i32 {
            // SAFETY: the contract of this export is in the header.
            {
                {
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
{ let call = || {
                    let s = tri!({
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { settings_ref(settings) }
}, detail);
                    let o = tri!({
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { out_ptr(out) }
}, detail);
                    match $f(s, $($a),+) {
                        Ok(v) => {
                            {
// SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
unsafe { o.write($rec::from(v)) }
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
    };
}

// ---------------------------------------------------------------------------------------------------------
// soil

/// The four unit weights, N/m3.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_unit_weights_result {
    /// Dry.
    pub dry: f64,
    /// Moist.
    pub moist: f64,
    /// Saturated.
    pub saturated: f64,
    /// Buoyant.
    pub buoyant: f64,
}

impl From<soil::UnitWeights> for rm_geotech_unit_weights_result {
    fn from(w: soil::UnitWeights) -> Self {
        Self {
            dry: w.dry,
            moist: w.moist,
            saturated: w.saturated,
            buoyant: w.buoyant,
        }
    }
}

/// The relative density; `outside_limits` is 1 when the value is outside 0 to 1.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_relative_density_result {
    /// Value.
    pub value: f64,
    /// Outside limits.
    pub outside_limits: i32,
}

impl From<soil::RelativeDensity> for rm_geotech_relative_density_result {
    fn from(r: soil::RelativeDensity) -> Self {
        Self {
            value: r.value,
            outside_limits: i32::from(r.outside_limits),
        }
    }
}

/// The vertical stresses at a depth, Pa.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_stress_profile {
    /// Total.
    pub total: f64,
    /// Pore.
    pub pore: f64,
    /// Effective.
    pub effective: f64,
}

impl From<soil::StressProfile> for rm_geotech_stress_profile {
    fn from(p: soil::StressProfile) -> Self {
        Self {
            total: p.total,
            pore: p.pore,
            effective: p.effective,
        }
    }
}

/// The Darcy velocity (m/s), flow (m3/s) and seepage velocity (m/s).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_seepage {
    /// Velocity.
    pub velocity: f64,
    /// Flow.
    pub flow: f64,
    /// Seepage velocity.
    pub seepage_velocity: f64,
}

impl From<soil::Seepage> for rm_geotech_seepage {
    fn from(p: soil::Seepage) -> Self {
        Self {
            velocity: p.velocity,
            flow: p.flow,
            seepage_velocity: p.seepage_velocity,
        }
    }
}

/// The permeability of layers along and across, m/s.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_equivalent_permeability_result {
    /// Along.
    pub along: f64,
    /// Across.
    pub across: f64,
}

export_scalar!(
    rm_geotech_void_ratio_from_porosity,
    "Void ratio from the porosity.",
    soil::void_ratio_from_porosity,
    [porosity]
);
export_scalar!(
    rm_geotech_porosity_from_void_ratio,
    "Porosity from the void ratio.",
    soil::porosity_from_void_ratio,
    [void_ratio]
);
export_scalar!(
    rm_geotech_void_ratio_from_volumes,
    "Void ratio from the void and solid volumes, m3.",
    soil::void_ratio_from_volumes,
    [void_volume, solid_volume]
);
export_scalar!(
    rm_geotech_porosity_from_volumes,
    "Porosity from the void and total volumes, m3.",
    soil::porosity_from_volumes,
    [void_volume, total_volume]
);
export_scalar!(
    rm_geotech_degree_of_saturation,
    "Degree of saturation from the water and void volumes, m3.",
    soil::degree_of_saturation,
    [water_volume, void_volume]
);
export_scalar!(
    rm_geotech_water_content,
    "Water content from the water and solid masses, kg.",
    soil::water_content,
    [water_mass, solid_mass]
);
export_scalar!(
    rm_geotech_saturation_from_water_content,
    "Degree of saturation from the water content, specific gravity and void ratio.",
    soil::saturation_from_water_content,
    [water_content, specific_gravity, void_ratio]
);
export_scalar!(
    rm_geotech_unit_weight_dry,
    "Dry unit weight, N/m3.",
    soil::unit_weight_dry,
    [specific_gravity, void_ratio]
);
export_scalar_with!(
    rm_geotech_unit_weight_dry_with,
    "Dry unit weight, N/m3, with the settings.",
    soil::unit_weight_dry_with,
    [specific_gravity, void_ratio]
);
export_scalar!(
    rm_geotech_unit_weight_moist,
    "Moist unit weight, N/m3.",
    soil::unit_weight_moist,
    [specific_gravity, void_ratio, saturation]
);
export_scalar_with!(
    rm_geotech_unit_weight_moist_with,
    "Moist unit weight, N/m3, with the settings.",
    soil::unit_weight_moist_with,
    [specific_gravity, void_ratio, saturation]
);
export_scalar!(
    rm_geotech_unit_weight_saturated,
    "Saturated unit weight, N/m3.",
    soil::unit_weight_saturated,
    [specific_gravity, void_ratio]
);
export_scalar_with!(
    rm_geotech_unit_weight_saturated_with,
    "Saturated unit weight, N/m3, with the settings.",
    soil::unit_weight_saturated_with,
    [specific_gravity, void_ratio]
);
export_scalar!(
    rm_geotech_unit_weight_buoyant,
    "Buoyant unit weight, N/m3.",
    soil::unit_weight_buoyant,
    [specific_gravity, void_ratio]
);
export_scalar_with!(
    rm_geotech_unit_weight_buoyant_with,
    "Buoyant unit weight, N/m3, with the settings.",
    soil::unit_weight_buoyant_with,
    [specific_gravity, void_ratio]
);
export_record!(
    rm_geotech_unit_weights,
    "The four unit weights from Gs, e and S.",
    soil::unit_weights,
    [gs, e, s],
    rm_geotech_unit_weights_result
);
export_record_with!(
    rm_geotech_unit_weights_with,
    "The four unit weights with the settings.",
    soil::unit_weights_with,
    [gs, e, s],
    rm_geotech_unit_weights_result
);
export_scalar!(
    rm_geotech_relative_density_value,
    "Relative density as a number.",
    soil::relative_density_value,
    [void_ratio, e_max, e_min]
);
export_record!(
    rm_geotech_relative_density,
    "Relative density with the flag for a value outside 0 to 1.",
    soil::relative_density,
    [e, e_max, e_min],
    rm_geotech_relative_density_result
);
export_scalar!(
    rm_geotech_effective_vertical_stress,
    "Effective vertical stress, Pa.",
    soil::effective_vertical_stress,
    [total_stress, pore_pressure]
);
export_scalar!(
    rm_geotech_darcy_velocity,
    "Darcy velocity, m/s.",
    soil::darcy_velocity,
    [permeability, gradient]
);
export_scalar!(
    rm_geotech_darcy_flow,
    "Darcy flow, m3/s.",
    soil::darcy_flow,
    [permeability, gradient, area]
);
export_scalar!(
    rm_geotech_seepage_velocity,
    "Seepage velocity, m/s.",
    soil::seepage_velocity,
    [permeability, gradient, porosity]
);
export_record!(
    rm_geotech_darcy_seepage,
    "Darcy velocity, flow and seepage velocity.",
    soil::darcy_seepage,
    [k, i, area, porosity],
    rm_geotech_seepage
);
export_scalar!(
    rm_geotech_critical_hydraulic_gradient,
    "Critical hydraulic gradient.",
    soil::critical_hydraulic_gradient,
    [specific_gravity, void_ratio]
);
export_scalar!(
    rm_geotech_exit_gradient_safety,
    "Safety factor against the exit gradient.",
    soil::exit_gradient_safety,
    [critical_gradient, exit_gradient]
);
export_scalar!(
    rm_geotech_mohr_coulomb_shear_strength,
    "Mohr-Coulomb shear strength, Pa.",
    soil::mohr_coulomb_shear_strength,
    [cohesion, effective_stress, friction_angle]
);
export_scalar!(
    rm_geotech_mohr_coulomb_safety,
    "Mohr-Coulomb safety factor.",
    soil::mohr_coulomb_safety,
    [major_stress, minor_stress, cohesion, friction_angle]
);

/// The slices of the caller as Rust slices, or a status.
unsafe fn slice_pair<'a>(
    a: *const f64,
    b: *const f64,
    n: usize,
) -> Result<(&'a [f64], &'a [f64]), i32> {
    if a.is_null() || b.is_null() {
        return Err(RM_GEOTECH_ERR_NULL_POINTER);
    }
    if (a as usize) % align_of::<f64>() != 0 || (b as usize) % align_of::<f64>() != 0 {
        return Err(RM_GEOTECH_ERR_MISALIGNED);
    }
    // SAFETY: the caller gives `n` readable doubles at each pointer; they are aligned (checked).
    {
        Ok((
            {
                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                unsafe { slice::from_raw_parts(a, n) }
            },
            {
                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                unsafe { slice::from_raw_parts(b, n) }
            },
        ))
    }
}

/// Stresses at depth `z` in `n` layers (`thickness` m, `unit_weight` N/m3), water table at `water_depth` m.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_layered_vertical_stress(
    thickness: *const f64,
    unit_weight: *const f64,
    n: usize,
    water_depth: f64,
    z: f64,
    out: *mut rm_geotech_stress_profile,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let (t, u) = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { slice_pair(thickness, unit_weight, n) }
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
                    match soil::layered_vertical_stress(t, u, water_depth, z) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { o.write(v.into()) }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(s, d, detail) }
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

/// The same with the settings of the caller.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_layered_vertical_stress_with(
    settings: *const c_void,
    thickness: *const f64,
    unit_weight: *const f64,
    n: usize,
    water_depth: f64,
    z: f64,
    out: *mut rm_geotech_stress_profile,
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
                    let (t, u) = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { slice_pair(thickness, unit_weight, n) }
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
                    match soil::layered_vertical_stress_with(st, t, u, water_depth, z) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { o.write(v.into()) }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(s, d, detail) }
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

/// Permeability along and across `n` layers (`thickness` m, `k` m/s).
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_equivalent_permeability(
    thickness: *const f64,
    k: *const f64,
    n: usize,
    out: *mut rm_geotech_equivalent_permeability_result,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let (t, kk) = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { slice_pair(thickness, k, n) }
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
                    match soil::equivalent_permeability(t, kk) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe {
                                    o.write(rm_geotech_equivalent_permeability_result {
                                        along: v.along,
                                        across: v.across,
                                    })
                                }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(s, d, detail) }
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
// wall (no function of this module takes settings, so there are no `_with` calls)

use ricemath_geotech::wall;

/// The active and passive coefficients.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_earth_pressure_coefficients {
    /// Ka.
    pub ka: f64,
    /// Kp.
    pub kp: f64,
}

/// The pressures (Pa) and forces (N/m) of a Rankine wall. `has_arm_kept` and `has_arm_cut` are 1 when the arm is defined.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_lateral_force {
    /// Top pressure.
    pub top_pressure: f64,
    /// Bottom pressure.
    pub bottom_pressure: f64,
    /// Force kept.
    pub force_kept: f64,
    /// Has arm kept.
    pub has_arm_kept: i32,
    /// Arm kept.
    pub arm_kept: f64,
    /// Force cut.
    pub force_cut: f64,
    /// Has arm cut.
    pub has_arm_cut: i32,
    /// Arm cut.
    pub arm_cut: f64,
}

/// A force on a wall (N/m) with its arms (m).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_wall_force {
    /// Vertical.
    pub vertical: f64,
    /// Horizontal.
    pub horizontal: f64,
    /// Arm x.
    pub arm_x: f64,
    /// Arm y.
    pub arm_y: f64,
}

/// The stability numbers of a retaining wall.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_wall_stability {
    /// Vertical.
    pub vertical: f64,
    /// Horizontal.
    pub horizontal: f64,
    /// Resisting moment.
    pub resisting_moment: f64,
    /// Overturning moment.
    pub overturning_moment: f64,
    /// Overturning.
    pub overturning: f64,
    /// Sliding.
    pub sliding: f64,
    /// Eccentricity.
    pub eccentricity: f64,
    /// Q max.
    pub q_max: f64,
    /// Q min.
    pub q_min: f64,
}

impl From<wall::RankineCoefficients> for rm_geotech_earth_pressure_coefficients {
    fn from(k: wall::RankineCoefficients) -> Self {
        Self { ka: k.ka, kp: k.kp }
    }
}

impl From<wall::CoulombCoefficients> for rm_geotech_earth_pressure_coefficients {
    fn from(k: wall::CoulombCoefficients) -> Self {
        Self { ka: k.ka, kp: k.kp }
    }
}

export_scalar!(
    rm_geotech_rankine_ka,
    "Rankine active coefficient (phi and beta in rad).",
    wall::rankine_ka,
    [phi, beta]
);
export_scalar!(
    rm_geotech_rankine_kp,
    "Rankine passive coefficient (phi and beta in rad).",
    wall::rankine_kp,
    [phi, beta]
);
export_record!(
    rm_geotech_rankine_coefficients,
    "Rankine active and passive coefficients (phi and beta in rad).",
    wall::rankine_coefficients,
    [phi, beta],
    rm_geotech_earth_pressure_coefficients
);
export_scalar!(
    rm_geotech_rankine_tension_crack_depth,
    "Depth of the tension crack, m.",
    wall::rankine_tension_crack_depth,
    [c, gamma, ka]
);
export_scalar!(
    rm_geotech_coulomb_ka,
    "Coulomb active coefficient (angles in rad).",
    wall::coulomb_ka,
    [phi, delta, beta, theta]
);
export_scalar!(
    rm_geotech_coulomb_kp,
    "Coulomb passive coefficient (angles in rad).",
    wall::coulomb_kp,
    [phi, delta, beta, theta]
);
export_record!(
    rm_geotech_coulomb_coefficients,
    "Coulomb active and passive coefficients (angles in rad).",
    wall::coulomb_coefficients,
    [phi, delta, beta, theta],
    rm_geotech_earth_pressure_coefficients
);
export_scalar!(
    rm_geotech_at_rest_coefficient,
    "At-rest coefficient from the friction angle (rad) and the OCR.",
    wall::at_rest_coefficient,
    [phi, ocr]
);
export_scalar!(
    rm_geotech_mononobe_okabe_ka,
    "Mononobe-Okabe active coefficient (angles in rad).",
    wall::mononobe_okabe_ka,
    [phi, delta, beta, theta, kh, kv]
);
export_scalar!(
    rm_geotech_mononobe_okabe_kp,
    "Mononobe-Okabe passive coefficient (angles in rad).",
    wall::mononobe_okabe_kp,
    [phi, delta, beta, theta, kh, kv]
);
export_scalar!(
    rm_geotech_mononobe_okabe_force,
    "Mononobe-Okabe active force, N/m.",
    wall::mononobe_okabe_force,
    [phi, delta, beta, theta, kh, kv, gamma, h]
);
export_scalar!(
    rm_geotech_overturning_safety_factor,
    "Safety factor against overturning.",
    wall::overturning_safety_factor,
    [resisting_moment, overturning_moment]
);
export_scalar!(
    rm_geotech_sliding_safety_factor,
    "Safety factor against sliding.",
    wall::sliding_safety_factor,
    [vertical, base_friction, adhesion, b, passive, horizontal]
);
export_scalar!(
    rm_geotech_eccentricity,
    "Eccentricity of the base resultant, m.",
    wall::eccentricity,
    [b, resisting_moment, overturning_moment, vertical]
);
export_scalar!(
    rm_geotech_base_pressure_max,
    "Largest base pressure, Pa.",
    wall::base_pressure_max,
    [vertical, b, e]
);
export_scalar!(
    rm_geotech_base_pressure_min,
    "Smallest base pressure, Pa.",
    wall::base_pressure_min,
    [vertical, b, e]
);

/// Rankine lateral pressures and forces. `active` is 1 for the active state and 0 for the passive state.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_rankine_lateral_force(
    k: f64,
    gamma: f64,
    h: f64,
    c: f64,
    surcharge: f64,
    active: i32,
    out: *mut rm_geotech_lateral_force,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_ptr(out) }
                        },
                        detail
                    );
                    match wall::rankine_lateral_force(k, gamma, h, c, surcharge, active != 0) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe {
                                    o.write(rm_geotech_lateral_force {
                                        top_pressure: v.top_pressure,
                                        bottom_pressure: v.bottom_pressure,
                                        force_kept: v.force_kept,
                                        has_arm_kept: i32::from(v.arm_kept.is_some()),
                                        arm_kept: v.arm_kept.unwrap_or(0.0),
                                        force_cut: v.force_cut,
                                        has_arm_cut: i32::from(v.arm_cut.is_some()),
                                        arm_cut: v.arm_cut.unwrap_or(0.0),
                                    })
                                }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(s, d, detail) }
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

/// Stability of a retaining wall from `n` forces, the base width `b` (m), the base friction, the adhesion and the passive force.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_retaining_wall_stability(
    forces: *const rm_geotech_wall_force,
    n: usize,
    b: f64,
    base_friction: f64,
    adhesion: f64,
    passive: f64,
    out: *mut rm_geotech_wall_stability,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    if forces.is_null() {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { fail(RM_GEOTECH_ERR_NULL_POINTER, detail) }
                        };
                    }
                    if (forces as usize) % align_of::<rm_geotech_wall_force>() != 0 {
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
                    // SAFETY: the caller gives `n` readable force records at `forces`; they are aligned (checked).
                    let raw = {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe { slice::from_raw_parts(forces, n) }
                    };
                    // The record has the field order of the Rust struct; build the Rust values one by one.
                    let fs: Vec<wall::WallForce> = raw
                        .iter()
                        .map(|f| wall::WallForce {
                            vertical: f.vertical,
                            horizontal: f.horizontal,
                            arm_x: f.arm_x,
                            arm_y: f.arm_y,
                        })
                        .collect();
                    match wall::retaining_wall_stability(&fs, b, base_friction, adhesion, passive) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe {
                                    o.write(rm_geotech_wall_stability {
                                        vertical: v.vertical,
                                        horizontal: v.horizontal,
                                        resisting_moment: v.resisting_moment,
                                        overturning_moment: v.overturning_moment,
                                        overturning: v.overturning,
                                        sliding: v.sliding,
                                        eccentricity: v.eccentricity,
                                        q_max: v.q_max,
                                        q_min: v.q_min,
                                    })
                                }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(s, d, detail) }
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
// bearing

use ricemath_geotech::bearing;
use ricemath_geotech::settings::UfcTable52;

/// Terzaghi footing shape: strip.
pub const RM_GEOTECH_SHAPE_CONTINUOUS: i32 = 0;
/// Terzaghi footing shape: square.
pub const RM_GEOTECH_SHAPE_SQUARE: i32 = 1;
/// Terzaghi footing shape: circle.
pub const RM_GEOTECH_SHAPE_CIRCULAR: i32 = 2;

/// The bearing capacity (Pa) with its three terms and the factors.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_bearing {
    /// Q ult.
    pub q_ult: f64,
    /// Term c.
    pub term_c: f64,
    /// Term q.
    pub term_q: f64,
    /// Term g.
    pub term_g: f64,
    /// Nc.
    pub nc: f64,
    /// Nq.
    pub nq: f64,
    /// Ng.
    pub ng: f64,
    /// Pc.
    pub pc: f64,
    /// Pq.
    pub pq: f64,
    /// Pg.
    pub pg: f64,
}

impl From<bearing::Bearing> for rm_geotech_bearing {
    fn from(b: bearing::Bearing) -> Self {
        Self {
            q_ult: b.q_ult,
            term_c: b.term_c,
            term_q: b.term_q,
            term_g: b.term_g,
            nc: b.nc,
            nq: b.nq,
            ng: b.ng,
            pc: b.pc,
            pq: b.pq,
            pg: b.pg,
        }
    }
}

/// The surcharge (Pa) and the unit weight (N/m3) after the correction for the groundwater.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_groundwater_correction {
    /// Surcharge.
    pub surcharge: f64,
    /// Weight.
    pub weight: f64,
}

impl From<bearing::GroundwaterCorrection> for rm_geotech_groundwater_correction {
    fn from(g: bearing::GroundwaterCorrection) -> Self {
        Self {
            surcharge: g.surcharge,
            weight: g.weight,
        }
    }
}

/// The effective width and length of a footing, m.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_effective_footing_result {
    /// B.
    pub b: f64,
    /// L.
    pub l: f64,
}

impl From<bearing::EffectiveFooting> for rm_geotech_effective_footing_result {
    fn from(g: bearing::EffectiveFooting) -> Self {
        Self { b: g.b, l: g.l }
    }
}

fn shape_of(v: i32) -> Option<bearing::TerzaghiShape> {
    match v {
        RM_GEOTECH_SHAPE_CONTINUOUS => Some(bearing::TerzaghiShape::Continuous),
        RM_GEOTECH_SHAPE_SQUARE => Some(bearing::TerzaghiShape::Square),
        RM_GEOTECH_SHAPE_CIRCULAR => Some(bearing::TerzaghiShape::Circular),
        _ => None,
    }
}

/// The status of a bad enum value: `OutOfRange` with the argument name.
unsafe fn bad_enum(argument: &'static str, detail: *mut rm_geotech_detail) -> i32 {
    let (s, d) = error_status(&Error::OutOfRange { argument });
    // SAFETY: same contract as `finish`.
    unsafe { finish(s, d, detail) }
}

export_record!(
    rm_geotech_meyerhof_bearing_capacity,
    "Meyerhof bearing capacity (theta in rad).",
    bearing::meyerhof_bearing_capacity,
    [c, q, gamma, b, l, df, phi, theta],
    rm_geotech_bearing
);
export_record!(
    rm_geotech_hansen_bearing_capacity,
    "Hansen bearing capacity (angles in rad).",
    bearing::hansen_bearing_capacity,
    [c, q, gamma, b, l, df, phi, v, h, ca, eta, beta],
    rm_geotech_bearing
);
export_record!(
    rm_geotech_general_bearing_capacity,
    "General bearing capacity from the factors nc, nq, ng and the shape terms pc, pq, pg.",
    bearing::general_bearing_capacity,
    [c, q, gamma, b, nc, nq, ng, pc, pq, pg],
    rm_geotech_bearing
);
export_record!(
    rm_geotech_groundwater_bearing_correction,
    "Surcharge and unit weight for a water table at depth dw (m).",
    bearing::groundwater_bearing_correction,
    [gamma, gamma_sat, df, b, dw],
    rm_geotech_groundwater_correction
);
export_record_with!(
    rm_geotech_groundwater_bearing_correction_with,
    "The same with the settings.",
    bearing::groundwater_bearing_correction_with,
    [gamma, gamma_sat, df, b, dw],
    rm_geotech_groundwater_correction
);
export_record!(
    rm_geotech_effective_footing,
    "Effective footing dimensions B - 2 `e_b` and L - 2 `e_l` (m).",
    bearing::effective_footing,
    [b, l, e_b, e_l],
    rm_geotech_effective_footing_result
);
export_scalar!(
    rm_geotech_gross_factor_of_safety,
    "Gross factor of safety.",
    bearing::gross_factor_of_safety,
    [q_ult, q_applied]
);
export_scalar!(
    rm_geotech_net_factor_of_safety,
    "Net factor of safety.",
    bearing::net_factor_of_safety,
    [q_ult, q_applied, q0]
);

/// Terzaghi bearing capacity. `shape` is `RM_GEOTECH_SHAPE_*`; `local_shear` is 0 or 1.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_terzaghi_bearing_capacity(
    c: f64,
    q: f64,
    gamma: f64,
    b: f64,
    phi: f64,
    shape: i32,
    local_shear: i32,
    out: *mut rm_geotech_bearing,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_ptr(out) }
                        },
                        detail
                    );
                    let Some(sh) = shape_of(shape) else {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { bad_enum("shape", detail) }
                        };
                    };
                    match bearing::terzaghi_bearing_capacity(
                        c,
                        q,
                        gamma,
                        b,
                        phi,
                        sh,
                        local_shear != 0,
                    ) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { o.write(v.into()) }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(s, d, detail) }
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

/// Terzaghi bearing capacity with the settings (`local_shear_fraction`).
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_terzaghi_bearing_capacity_with(
    settings: *const c_void,
    c: f64,
    q: f64,
    gamma: f64,
    b: f64,
    phi: f64,
    shape: i32,
    local_shear: i32,
    out: *mut rm_geotech_bearing,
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
                    let Some(sh) = shape_of(shape) else {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { bad_enum("shape", detail) }
                        };
                    };
                    match bearing::terzaghi_bearing_capacity_with(
                        st,
                        c,
                        q,
                        gamma,
                        b,
                        phi,
                        sh,
                        local_shear != 0,
                    ) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { o.write(v.into()) }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(s, d, detail) }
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

/// Terzaghi bearing capacity with the settings and a calibration set of Table 5-2 given by its key (a text).
/// An unknown key gives `RM_GEOTECH_ERR_CFG_UNKNOWN_SET`.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_terzaghi_bearing_capacity_table(
    settings: *const c_void,
    set_key: *const c_char,
    set_key_len: usize,
    c: f64,
    q: f64,
    gamma: f64,
    b: f64,
    phi: f64,
    shape: i32,
    local_shear: i32,
    out: *mut rm_geotech_bearing,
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
                    let Some(sh) = shape_of(shape) else {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { bad_enum("shape", detail) }
                        };
                    };
                    let Some(table) = UfcTable52::by_key(key) else {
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
                    match bearing::terzaghi_bearing_capacity_table(
                        st,
                        &table,
                        c,
                        q,
                        gamma,
                        b,
                        phi,
                        sh,
                        local_shear != 0,
                    ) {
                        Ok(v) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { o.write(v.into()) }
                            };
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { finish(s, d, detail) }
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
