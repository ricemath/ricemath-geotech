//! The plain calls and the calls with settings of the modules `soil`, `bearing` and `wall`.
//!
//! Each call writes its result through an out pointer and gives the status. A call with the suffix `_with`
//! takes the settings block as its first argument. A slice is a pointer and a length. After an error the
//! outputs are unchanged. `tools/gen_capi.py` reads the macro lines of this file for the header.

use super::*;
use ricemath_geotech::soil;

/// A plain call: `f64` arguments, one `f64` result.
macro_rules! export_scalar {
    ($name:ident, $doc:literal, $f:path, [$($a:ident),+]) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($a: f64,)+
            out: *mut f64,
            detail: *mut rm_geotech_detail,
        ) -> i32 {
            // SAFETY: the contract of this export is in the header.
            unsafe {
                guard(detail, || {
                    let o = tri!(out_ptr(out), detail);
                    match $f($($a),+) {
                        Ok(v) => {
                            o.write(v);
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            finish(s, d, detail)
                        }
                    }
                })
            }
        }
    };
}

/// A call with settings: the settings block first, then `f64` arguments, one `f64` result.
macro_rules! export_scalar_with {
    ($name:ident, $doc:literal, $f:path, [$($a:ident),+]) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *const c_void,
            $($a: f64,)+
            out: *mut f64,
            detail: *mut rm_geotech_detail,
        ) -> i32 {
            // SAFETY: the contract of this export is in the header.
            unsafe {
                guard(detail, || {
                    let s = tri!(settings_ref(settings), detail);
                    let o = tri!(out_ptr(out), detail);
                    match $f(s, $($a),+) {
                        Ok(v) => {
                            o.write(v);
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (st, d) = error_status(&e);
                            finish(st, d, detail)
                        }
                    }
                })
            }
        }
    };
}

/// A plain call with a record result (the record has a `From` impl).
macro_rules! export_record {
    ($name:ident, $doc:literal, $f:path, [$($a:ident),+], $rec:ident) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($a: f64,)+
            out: *mut $rec,
            detail: *mut rm_geotech_detail,
        ) -> i32 {
            // SAFETY: the contract of this export is in the header.
            unsafe {
                guard(detail, || {
                    let o = tri!(out_ptr(out), detail);
                    match $f($($a),+) {
                        Ok(v) => {
                            o.write($rec::from(v));
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (s, d) = error_status(&e);
                            finish(s, d, detail)
                        }
                    }
                })
            }
        }
    };
}

/// A call with settings and a record result.
macro_rules! export_record_with {
    ($name:ident, $doc:literal, $f:path, [$($a:ident),+], $rec:ident) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *const c_void,
            $($a: f64,)+
            out: *mut $rec,
            detail: *mut rm_geotech_detail,
        ) -> i32 {
            // SAFETY: the contract of this export is in the header.
            unsafe {
                guard(detail, || {
                    let s = tri!(settings_ref(settings), detail);
                    let o = tri!(out_ptr(out), detail);
                    match $f(s, $($a),+) {
                        Ok(v) => {
                            o.write($rec::from(v));
                            RM_GEOTECH_OK
                        }
                        Err(e) => {
                            let (st, d) = error_status(&e);
                            finish(st, d, detail)
                        }
                    }
                })
            }
        }
    };
}

// ---------------------------------------------------------------------------------------------------------
// soil

/// The four unit weights, N/m3.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_unit_weights {
    pub dry: f64,
    pub moist: f64,
    pub saturated: f64,
    pub buoyant: f64,
}

impl From<soil::UnitWeights> for rm_geotech_unit_weights {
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
pub struct rm_geotech_relative_density {
    pub value: f64,
    pub outside_limits: i32,
}

impl From<soil::RelativeDensity> for rm_geotech_relative_density {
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
    pub total: f64,
    pub pore: f64,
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
    pub velocity: f64,
    pub flow: f64,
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
pub struct rm_geotech_equivalent_permeability {
    pub along: f64,
    pub across: f64,
}

export_scalar!(rm_geotech_void_ratio_from_porosity, "Void ratio from the porosity.", soil::void_ratio_from_porosity, [porosity]);
export_scalar!(rm_geotech_porosity_from_void_ratio, "Porosity from the void ratio.", soil::porosity_from_void_ratio, [void_ratio]);
export_scalar!(rm_geotech_void_ratio_from_volumes, "Void ratio from the void and solid volumes, m3.", soil::void_ratio_from_volumes, [void_volume, solid_volume]);
export_scalar!(rm_geotech_porosity_from_volumes, "Porosity from the void and total volumes, m3.", soil::porosity_from_volumes, [void_volume, total_volume]);
export_scalar!(rm_geotech_degree_of_saturation, "Degree of saturation from the water and void volumes, m3.", soil::degree_of_saturation, [water_volume, void_volume]);
export_scalar!(rm_geotech_water_content, "Water content from the water and solid masses, kg.", soil::water_content, [water_mass, solid_mass]);
export_scalar!(rm_geotech_saturation_from_water_content, "Degree of saturation from the water content, specific gravity and void ratio.", soil::saturation_from_water_content, [water_content, specific_gravity, void_ratio]);
export_scalar!(rm_geotech_unit_weight_dry, "Dry unit weight, N/m3.", soil::unit_weight_dry, [specific_gravity, void_ratio]);
export_scalar_with!(rm_geotech_unit_weight_dry_with, "Dry unit weight, N/m3, with the settings.", soil::unit_weight_dry_with, [specific_gravity, void_ratio]);
export_scalar!(rm_geotech_unit_weight_moist, "Moist unit weight, N/m3.", soil::unit_weight_moist, [specific_gravity, void_ratio, saturation]);
export_scalar_with!(rm_geotech_unit_weight_moist_with, "Moist unit weight, N/m3, with the settings.", soil::unit_weight_moist_with, [specific_gravity, void_ratio, saturation]);
export_scalar!(rm_geotech_unit_weight_saturated, "Saturated unit weight, N/m3.", soil::unit_weight_saturated, [specific_gravity, void_ratio]);
export_scalar_with!(rm_geotech_unit_weight_saturated_with, "Saturated unit weight, N/m3, with the settings.", soil::unit_weight_saturated_with, [specific_gravity, void_ratio]);
export_scalar!(rm_geotech_unit_weight_buoyant, "Buoyant unit weight, N/m3.", soil::unit_weight_buoyant, [specific_gravity, void_ratio]);
export_scalar_with!(rm_geotech_unit_weight_buoyant_with, "Buoyant unit weight, N/m3, with the settings.", soil::unit_weight_buoyant_with, [specific_gravity, void_ratio]);
export_record!(rm_geotech_unit_weights, "The four unit weights from Gs, e and S.", soil::unit_weights, [gs, e, s], rm_geotech_unit_weights);
export_record_with!(rm_geotech_unit_weights_with, "The four unit weights with the settings.", soil::unit_weights_with, [gs, e, s], rm_geotech_unit_weights);
export_scalar!(rm_geotech_relative_density_value, "Relative density as a number.", soil::relative_density_value, [void_ratio, e_max, e_min]);
export_record!(rm_geotech_relative_density, "Relative density with the flag for a value outside 0 to 1.", soil::relative_density, [e, e_max, e_min], rm_geotech_relative_density);
export_scalar!(rm_geotech_effective_vertical_stress, "Effective vertical stress, Pa.", soil::effective_vertical_stress, [total_stress, pore_pressure]);
export_scalar!(rm_geotech_darcy_velocity, "Darcy velocity, m/s.", soil::darcy_velocity, [permeability, gradient]);
export_scalar!(rm_geotech_darcy_flow, "Darcy flow, m3/s.", soil::darcy_flow, [permeability, gradient, area]);
export_scalar!(rm_geotech_seepage_velocity, "Seepage velocity, m/s.", soil::seepage_velocity, [permeability, gradient, porosity]);
export_record!(rm_geotech_darcy_seepage, "Darcy velocity, flow and seepage velocity.", soil::darcy_seepage, [k, i, area, porosity], rm_geotech_seepage);
export_scalar!(rm_geotech_critical_hydraulic_gradient, "Critical hydraulic gradient.", soil::critical_hydraulic_gradient, [specific_gravity, void_ratio]);
export_scalar!(rm_geotech_exit_gradient_safety, "Safety factor against the exit gradient.", soil::exit_gradient_safety, [critical_gradient, exit_gradient]);
export_scalar!(rm_geotech_mohr_coulomb_shear_strength, "Mohr-Coulomb shear strength, Pa.", soil::mohr_coulomb_shear_strength, [cohesion, effective_stress, friction_angle]);
export_scalar!(rm_geotech_mohr_coulomb_safety, "Mohr-Coulomb safety factor.", soil::mohr_coulomb_safety, [major_stress, minor_stress, cohesion, friction_angle]);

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
    unsafe { Ok((slice::from_raw_parts(a, n), slice::from_raw_parts(b, n))) }
}

/// Stresses at depth `z` in `n` layers (`thickness` m, `unit_weight` N/m3), water table at `water_depth` m.
#[unsafe(no_mangle)]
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
    unsafe {
        guard(detail, || {
            let (t, u) = tri!(slice_pair(thickness, unit_weight, n), detail);
            let o = tri!(out_ptr(out), detail);
            match soil::layered_vertical_stress(t, u, water_depth, z) {
                Ok(v) => {
                    o.write(v.into());
                    RM_GEOTECH_OK
                }
                Err(e) => {
                    let (s, d) = error_status(&e);
                    finish(s, d, detail)
                }
            }
        })
    }
}

/// The same with the settings of the caller.
#[unsafe(no_mangle)]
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
    unsafe {
        guard(detail, || {
            let st = tri!(settings_ref(settings), detail);
            let (t, u) = tri!(slice_pair(thickness, unit_weight, n), detail);
            let o = tri!(out_ptr(out), detail);
            match soil::layered_vertical_stress_with(st, t, u, water_depth, z) {
                Ok(v) => {
                    o.write(v.into());
                    RM_GEOTECH_OK
                }
                Err(e) => {
                    let (s, d) = error_status(&e);
                    finish(s, d, detail)
                }
            }
        })
    }
}

/// Permeability along and across `n` layers (`thickness` m, `k` m/s).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_geotech_equivalent_permeability(
    thickness: *const f64,
    k: *const f64,
    n: usize,
    out: *mut rm_geotech_equivalent_permeability,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    unsafe {
        guard(detail, || {
            let (t, kk) = tri!(slice_pair(thickness, k, n), detail);
            let o = tri!(out_ptr(out), detail);
            match soil::equivalent_permeability(t, kk) {
                Ok(v) => {
                    o.write(rm_geotech_equivalent_permeability {
                        along: v.along,
                        across: v.across,
                    });
                    RM_GEOTECH_OK
                }
                Err(e) => {
                    let (s, d) = error_status(&e);
                    finish(s, d, detail)
                }
            }
        })
    }
}

// ---------------------------------------------------------------------------------------------------------
// wall (no function of this module takes settings, so there are no `_with` calls)

use ricemath_geotech::wall;

/// The active and passive coefficients.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_earth_pressure_coefficients {
    pub ka: f64,
    pub kp: f64,
}

/// The pressures (Pa) and forces (N/m) of a Rankine wall. `has_arm_kept` and `has_arm_cut` are 1 when the arm is defined.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_lateral_force {
    pub top_pressure: f64,
    pub bottom_pressure: f64,
    pub force_kept: f64,
    pub has_arm_kept: i32,
    pub arm_kept: f64,
    pub force_cut: f64,
    pub has_arm_cut: i32,
    pub arm_cut: f64,
}

/// A force on a wall (N/m) with its arms (m).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_wall_force {
    pub vertical: f64,
    pub horizontal: f64,
    pub arm_x: f64,
    pub arm_y: f64,
}

/// The stability numbers of a retaining wall.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_wall_stability {
    pub vertical: f64,
    pub horizontal: f64,
    pub resisting_moment: f64,
    pub overturning_moment: f64,
    pub overturning: f64,
    pub sliding: f64,
    pub eccentricity: f64,
    pub q_max: f64,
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

export_scalar!(rm_geotech_rankine_ka, "Rankine active coefficient (phi and beta in rad).", wall::rankine_ka, [phi, beta]);
export_scalar!(rm_geotech_rankine_kp, "Rankine passive coefficient (phi and beta in rad).", wall::rankine_kp, [phi, beta]);
export_record!(rm_geotech_rankine_coefficients, "Rankine active and passive coefficients (phi and beta in rad).", wall::rankine_coefficients, [phi, beta], rm_geotech_earth_pressure_coefficients);
export_scalar!(rm_geotech_rankine_tension_crack_depth, "Depth of the tension crack, m.", wall::rankine_tension_crack_depth, [c, gamma, ka]);
export_scalar!(rm_geotech_coulomb_ka, "Coulomb active coefficient (angles in rad).", wall::coulomb_ka, [phi, delta, beta, theta]);
export_scalar!(rm_geotech_coulomb_kp, "Coulomb passive coefficient (angles in rad).", wall::coulomb_kp, [phi, delta, beta, theta]);
export_record!(rm_geotech_coulomb_coefficients, "Coulomb active and passive coefficients (angles in rad).", wall::coulomb_coefficients, [phi, delta, beta, theta], rm_geotech_earth_pressure_coefficients);
export_scalar!(rm_geotech_at_rest_coefficient, "At-rest coefficient from the friction angle (rad) and the OCR.", wall::at_rest_coefficient, [phi, ocr]);
export_scalar!(rm_geotech_mononobe_okabe_ka, "Mononobe-Okabe active coefficient (angles in rad).", wall::mononobe_okabe_ka, [phi, delta, beta, theta, kh, kv]);
export_scalar!(rm_geotech_mononobe_okabe_kp, "Mononobe-Okabe passive coefficient (angles in rad).", wall::mononobe_okabe_kp, [phi, delta, beta, theta, kh, kv]);
export_scalar!(rm_geotech_mononobe_okabe_force, "Mononobe-Okabe active force, N/m.", wall::mononobe_okabe_force, [phi, delta, beta, theta, kh, kv, gamma, h]);
export_scalar!(rm_geotech_overturning_safety_factor, "Safety factor against overturning.", wall::overturning_safety_factor, [resisting_moment, overturning_moment]);
export_scalar!(rm_geotech_sliding_safety_factor, "Safety factor against sliding.", wall::sliding_safety_factor, [vertical, base_friction, adhesion, b, passive, horizontal]);
export_scalar!(rm_geotech_eccentricity, "Eccentricity of the base resultant, m.", wall::eccentricity, [b, resisting_moment, overturning_moment, vertical]);
export_scalar!(rm_geotech_base_pressure_max, "Largest base pressure, Pa.", wall::base_pressure_max, [vertical, b, e]);
export_scalar!(rm_geotech_base_pressure_min, "Smallest base pressure, Pa.", wall::base_pressure_min, [vertical, b, e]);

/// Rankine lateral pressures and forces. `active` is 1 for the active state and 0 for the passive state.
#[unsafe(no_mangle)]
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
    unsafe {
        guard(detail, || {
            let o = tri!(out_ptr(out), detail);
            match wall::rankine_lateral_force(k, gamma, h, c, surcharge, active != 0) {
                Ok(v) => {
                    o.write(rm_geotech_lateral_force {
                        top_pressure: v.top_pressure,
                        bottom_pressure: v.bottom_pressure,
                        force_kept: v.force_kept,
                        has_arm_kept: i32::from(v.arm_kept.is_some()),
                        arm_kept: v.arm_kept.unwrap_or(0.0),
                        force_cut: v.force_cut,
                        has_arm_cut: i32::from(v.arm_cut.is_some()),
                        arm_cut: v.arm_cut.unwrap_or(0.0),
                    });
                    RM_GEOTECH_OK
                }
                Err(e) => {
                    let (s, d) = error_status(&e);
                    finish(s, d, detail)
                }
            }
        })
    }
}

/// Stability of a retaining wall from `n` forces, the base width `b` (m), the base friction, the adhesion and the passive force.
#[unsafe(no_mangle)]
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
    unsafe {
        guard(detail, || {
            if forces.is_null() {
                return fail(RM_GEOTECH_ERR_NULL_POINTER, detail);
            }
            if (forces as usize) % align_of::<rm_geotech_wall_force>() != 0 {
                return fail(RM_GEOTECH_ERR_MISALIGNED, detail);
            }
            let o = tri!(out_ptr(out), detail);
            // SAFETY: the caller gives `n` readable force records at `forces`; they are aligned (checked).
            let raw = slice::from_raw_parts(forces, n);
            // The record has the field order of the Rust struct; build the Rust values one by one.
            let fs: std::vec::Vec<wall::WallForce> = raw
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
                    });
                    RM_GEOTECH_OK
                }
                Err(e) => {
                    let (s, d) = error_status(&e);
                    finish(s, d, detail)
                }
            }
        })
    }
}
