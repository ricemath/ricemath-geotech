//! Soil phase relations, effective stress, seepage and shear strength.
//!
//! Units are SI: lengths in m, volumes in m^3, masses in kg, unit weights in N/m^3 and pressures in Pa.
//! Angles are in radians. The unit weight of water is the setting `unit_weight_water`.
//!
//! Each function has the forms of `spec/uncertainty.md`: the plain call, `_with` when it uses a setting,
//! `_u` and `_propagate`. A function with a slice input has the plain and `_with` forms only, because the
//! length of its input is not known at compile time. The derivatives are exact formulas.

#![expect(
    clippy::indexing_slicing,
    reason = "numeric code: the indices are bounded by the loop limits and the checked lengths"
)]
#![expect(
    clippy::many_single_char_names,
    clippy::trivially_copy_pass_by_ref,
    clippy::neg_cmp_op_on_partial_ord,
    clippy::needless_range_loop,
    clippy::doc_markdown,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]

use crate::error::Error;
use crate::settings::Settings;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, Warning, WarningKind};
use core::f64::consts::FRAC_PI_2;

const NO_LIMIT: f64 = f64::INFINITY;

/// The value of a function, its partial derivatives and the derivative with respect to the unit weight of water.
struct Eval<const N: usize> {
    value: f64,
    grad: [f64; N],
    d_gw: f64,
}

type EvalFn<const N: usize> = fn(&Settings, &[f64; N]) -> Result<Eval<N>, Error>;

fn out_of_range(argument: &'static str) -> Error {
    Error::OutOfRange { argument }
}

/// An argument that is finite and at least `lo`.
fn at_least(x: f64, lo: f64, argument: &'static str) -> Result<(), Error> {
    if x.is_finite() && x >= lo {
        Ok(())
    } else {
        Err(out_of_range(argument))
    }
}

/// An argument that is finite and above `lo`.
fn above(x: f64, lo: f64, argument: &'static str) -> Result<(), Error> {
    if x.is_finite() && x > lo {
        Ok(())
    } else {
        Err(out_of_range(argument))
    }
}

fn finite(x: f64, argument: &'static str) -> Result<(), Error> {
    if x.is_finite() {
        Ok(())
    } else {
        Err(out_of_range(argument))
    }
}

fn eval_ok<const N: usize>(value: f64, grad: [f64; N], d_gw: f64) -> Result<Eval<N>, Error> {
    if value.is_finite() && grad.iter().all(|g| g.is_finite()) && d_gw.is_finite() {
        Ok(Eval { value, grad, d_gw })
    } else {
        Err(Error::NotFinite { argument: "result" })
    }
}

fn water(s: &Settings) -> Result<f64, Error> {
    let gw = s.unit_weight_water.value();
    above(gw, 0.0, "unit_weight_water")?;
    Ok(gw)
}

/// Check the correlation matrix: symmetric, unit diagonal, positive semidefinite.
pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    let tol = 1.0 / 1e9; // exact-ok: tolerance of a matrix test
    for i in 0..N {
        if !((r[i][i] - 1.0).abs() <= tol) {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            if !((r[i][j] - r[j][i]).abs() <= tol) {
                return bad("is not symmetric");
            }
        }
    }
    // Cholesky factor with a tolerance: a zero pivot needs a zero column below it.
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = r[j][j];
        for k in 0..j {
            d -= l[j][k] * l[j][k];
        }
        if d < -tol {
            return bad("is not positive semidefinite");
        }
        if d <= tol {
            for i in (j + 1)..N {
                let mut v = r[i][j];
                for k in 0..j {
                    v -= l[i][k] * l[j][k];
                }
                if !(v.abs() <= tol) {
                    return bad("is not positive semidefinite");
                }
            }
        } else {
            let p = libm::sqrt(d);
            l[j][j] = p;
            for i in (j + 1)..N {
                let mut v = r[i][j];
                for k in 0..j {
                    v -= l[i][k] * l[j][k];
                }
                l[i][j] = v / p;
            }
        }
    }
    Ok(())
}

/// The common `_propagate` computation: the first-order variance of the inputs, with correlation, and of the
/// unit weight of water. `limits` gives the closed range of each input for the warning `near_limit`.
fn propagate<const N: usize>(
    s: &Settings,
    values: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    names: &[&'static str; N],
    limits: &[(f64, f64); N],
    eval: EvalFn<N>,
) -> Result<Propagated<f64, N>, UncertainError> {
    for (sd, name) in std_devs.iter().zip(names) {
        if !(sd.is_finite() && *sd >= 0.0) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    let sd_water = s.unit_weight_water.std_dev();
    if !(sd_water.is_finite() && sd_water >= 0.0) {
        return Err(UncertainError::BadStdDev {
            input: "unit_weight_water",
        });
    }
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let e = eval(s, values)?;
    let mut var = 0.0;
    for i in 0..N {
        for j in 0..N {
            let r = match correlation {
                Some(r) => r[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            var += e.grad[i] * e.grad[j] * std_devs[i] * std_devs[j] * r;
        }
    }
    let from_water = e.d_gw * sd_water;
    var += from_water * from_water;
    let std_dev = libm::sqrt(var.max(0.0));
    if !std_dev.is_finite() {
        return Err(Error::NotFinite { argument: "result" }.into());
    }
    let mut warning = None;
    for i in 0..N {
        let (lo, hi) = limits[i];
        if values[i] - 2.0 * std_devs[i] < lo || values[i] + 2.0 * std_devs[i] > hi {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: names[i],
            });
            break;
        }
    }
    Ok(Propagated {
        output: Uncertain {
            value: e.value,
            std_dev,
            warning,
        },
        gradient: e.grad,
    })
}

/// The four forms of a function that uses the settings.
macro_rules! forms_with {
    ($with:ident, $u:ident, $prop:ident, $eval:ident, $n:literal,
     [$($a:ident : $lim:expr),+]) => {
        /// The same with the settings of the caller.
        ///
        /// # Errors
        /// As the plain call, and `OutOfRange` when the unit weight of water is not above 0.
        pub fn $with(settings: &Settings, $($a: f64),+) -> Result<f64, Error> {
            Ok($eval(settings, &[$($a),+])?.value)
        }

        /// The same with a standard deviation for each input and for the settings.
        ///
        /// # Errors
        /// As the plain call, and `BadStdDev` for a negative or non-finite standard deviation.
        pub fn $u(settings: &Settings, $($a: Measured<f64>),+) -> Result<Uncertain<f64>, UncertainError> {
            Ok($prop(settings, &[$($a.value()),+], &[$($a.std_dev()),+], None)?.output)
        }

        /// The low-level form: correlated inputs, and the gradient (one entry for each input).
        ///
        /// # Errors
        /// As the `_u` form, and `BadCorrelation` for a matrix that is not symmetric, has a diagonal other
        /// than 1 or is not positive semidefinite.
        pub fn $prop(
            settings: &Settings,
            values: &[f64; $n],
            std_devs: &[f64; $n],
            correlation: Option<&[[f64; $n]; $n]>,
        ) -> Result<Propagated<f64, $n>, UncertainError> {
            propagate(settings, values, std_devs, correlation, &[$(stringify!($a)),+], &[$($lim),+], $eval)
        }
    };
}

/// The three forms of a function that uses no setting.
macro_rules! forms_plain {
    ($u:ident, $prop:ident, $eval:ident, $n:literal,
     [$($a:ident : $lim:expr),+]) => {
        /// The same with a standard deviation for each input.
        ///
        /// # Errors
        /// As the plain call, and `BadStdDev` for a negative or non-finite standard deviation.
        pub fn $u($($a: Measured<f64>),+) -> Result<Uncertain<f64>, UncertainError> {
            Ok($prop(&[$($a.value()),+], &[$($a.std_dev()),+], None)?.output)
        }

        /// The low-level form: correlated inputs, and the gradient (one entry for each input).
        ///
        /// # Errors
        /// As the `_u` form, and `BadCorrelation` for a matrix that is not symmetric, has a diagonal other
        /// than 1 or is not positive semidefinite.
        pub fn $prop(
            values: &[f64; $n],
            std_devs: &[f64; $n],
            correlation: Option<&[[f64; $n]; $n]>,
        ) -> Result<Propagated<f64, $n>, UncertainError> {
            propagate(&Settings::DEFAULT, values, std_devs, correlation, &[$(stringify!($a)),+], &[$($lim),+], $eval)
        }
    };
}

const POS: (f64, f64) = (0.0, NO_LIMIT);
const ANY: (f64, f64) = (f64::NEG_INFINITY, NO_LIMIT);
const UNIT: (f64, f64) = (0.0, 1.0);
const FRICTION: (f64, f64) = (0.0, FRAC_PI_2);

// ---------------------------------------------------------------------------------------------------------
// Phase relations

fn eval_void_ratio_from_porosity(_: &Settings, v: &[f64; 1]) -> Result<Eval<1>, Error> {
    let n = v[0];
    if !(n.is_finite() && (0.0..1.0).contains(&n)) {
        return Err(out_of_range("porosity"));
    }
    let d = 1.0 - n;
    eval_ok(n / d, [1.0 / (d * d)], 0.0)
}

/// Void ratio e = n/(1 - n) from the porosity n (0 up to, not including, 1).
///
/// # Errors
/// `OutOfRange` for a porosity outside 0 to 1 (1 excluded).
///
/// ```
/// use ricemath_geotech::soil::void_ratio_from_porosity;
/// assert_eq!(void_ratio_from_porosity(0.5).unwrap(), 1.0);
/// ```
pub fn void_ratio_from_porosity(porosity: f64) -> Result<f64, Error> {
    Ok(eval_void_ratio_from_porosity(&Settings::DEFAULT, &[porosity])?.value)
}

forms_plain! {
    void_ratio_from_porosity_u, void_ratio_from_porosity_propagate, eval_void_ratio_from_porosity, 1, [porosity: (0.0, 1.0)]
}

fn eval_porosity_from_void_ratio(_: &Settings, v: &[f64; 1]) -> Result<Eval<1>, Error> {
    let e = v[0];
    at_least(e, 0.0, "void_ratio")?;
    let d = 1.0 + e;
    eval_ok(e / d, [1.0 / (d * d)], 0.0)
}

/// Porosity n = e/(1 + e) from the void ratio e.
///
/// # Errors
/// `OutOfRange` for a void ratio below 0.
///
/// ```
/// use ricemath_geotech::soil::porosity_from_void_ratio;
/// assert_eq!(porosity_from_void_ratio(1.0).unwrap(), 0.5);
/// ```
pub fn porosity_from_void_ratio(void_ratio: f64) -> Result<f64, Error> {
    Ok(eval_porosity_from_void_ratio(&Settings::DEFAULT, &[void_ratio])?.value)
}

forms_plain! {
    porosity_from_void_ratio_u, porosity_from_void_ratio_propagate, eval_porosity_from_void_ratio, 1, [void_ratio: POS]
}

fn eval_void_ratio_from_volumes(_: &Settings, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let [vv, vs] = *v;
    at_least(vv, 0.0, "void_volume")?;
    above(vs, 0.0, "solid_volume")?;
    eval_ok(vv / vs, [1.0 / vs, -vv / (vs * vs)], 0.0)
}

/// Void ratio e = Vv/Vs from the volume of voids and the volume of solids (m^3).
///
/// # Errors
/// `OutOfRange` for a void volume below 0 or a solid volume not above 0.
///
/// ```
/// use ricemath_geotech::soil::void_ratio_from_volumes;
/// assert_eq!(void_ratio_from_volumes(0.6, 1.0).unwrap(), 0.6);
/// ```
pub fn void_ratio_from_volumes(void_volume: f64, solid_volume: f64) -> Result<f64, Error> {
    Ok(eval_void_ratio_from_volumes(&Settings::DEFAULT, &[void_volume, solid_volume])?.value)
}

forms_plain! {
    void_ratio_from_volumes_u, void_ratio_from_volumes_propagate, eval_void_ratio_from_volumes, 2, [void_volume: POS, solid_volume: POS]
}

fn eval_porosity_from_volumes(_: &Settings, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let [vv, vt] = *v;
    at_least(vv, 0.0, "void_volume")?;
    above(vt, 0.0, "total_volume")?;
    if vv > vt {
        return Err(out_of_range("void_volume"));
    }
    eval_ok(vv / vt, [1.0 / vt, -vv / (vt * vt)], 0.0)
}

/// Porosity n = Vv/V from the volume of voids and the total volume (m^3).
///
/// # Errors
/// `OutOfRange` for a void volume below 0 or above the total volume, or a total volume not above 0.
///
/// ```
/// use ricemath_geotech::soil::porosity_from_volumes;
/// assert_eq!(porosity_from_volumes(0.375, 1.0).unwrap(), 0.375);
/// ```
pub fn porosity_from_volumes(void_volume: f64, total_volume: f64) -> Result<f64, Error> {
    Ok(eval_porosity_from_volumes(&Settings::DEFAULT, &[void_volume, total_volume])?.value)
}

forms_plain! {
    porosity_from_volumes_u, porosity_from_volumes_propagate, eval_porosity_from_volumes, 2, [void_volume: POS, total_volume: POS]
}

fn eval_degree_of_saturation(_: &Settings, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let [vw, vv] = *v;
    at_least(vw, 0.0, "water_volume")?;
    above(vv, 0.0, "void_volume")?;
    if vw > vv {
        return Err(out_of_range("water_volume"));
    }
    eval_ok(vw / vv, [1.0 / vv, -vw / (vv * vv)], 0.0)
}

/// Degree of saturation S = Vw/Vv from the volume of water and the volume of voids (m^3).
///
/// # Errors
/// `OutOfRange` for a water volume below 0 or above the void volume (a saturation above 1), or a void
/// volume not above 0.
///
/// ```
/// use ricemath_geotech::soil::degree_of_saturation;
/// assert_eq!(degree_of_saturation(0.3, 0.6).unwrap(), 0.5);
/// ```
pub fn degree_of_saturation(water_volume: f64, void_volume: f64) -> Result<f64, Error> {
    Ok(eval_degree_of_saturation(&Settings::DEFAULT, &[water_volume, void_volume])?.value)
}

forms_plain! {
    degree_of_saturation_u, degree_of_saturation_propagate, eval_degree_of_saturation, 2, [water_volume: POS, void_volume: POS]
}

fn eval_water_content(_: &Settings, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let [mw, ms] = *v;
    at_least(mw, 0.0, "water_mass")?;
    above(ms, 0.0, "solid_mass")?;
    eval_ok(mw / ms, [1.0 / ms, -mw / (ms * ms)], 0.0)
}

/// Water content w = mw/ms (a ratio, not a percentage) from the mass of water and the mass of solids (kg).
///
/// # Errors
/// `OutOfRange` for a water mass below 0 or a solid mass not above 0.
///
/// ```
/// use ricemath_geotech::soil::water_content;
/// assert_eq!(water_content(0.25, 1.0).unwrap(), 0.25);
/// ```
pub fn water_content(water_mass: f64, solid_mass: f64) -> Result<f64, Error> {
    Ok(eval_water_content(&Settings::DEFAULT, &[water_mass, solid_mass])?.value)
}

forms_plain! {
    water_content_u, water_content_propagate, eval_water_content, 2, [water_mass: POS, solid_mass: POS]
}

fn eval_saturation_from_water_content(_: &Settings, v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let [w, gs, e] = *v;
    at_least(w, 0.0, "water_content")?;
    above(gs, 0.0, "specific_gravity")?;
    above(e, 0.0, "void_ratio")?;
    let s = w * gs / e;
    if s > 1.0 {
        return Err(out_of_range("water_content"));
    }
    eval_ok(s, [gs / e, w / e, -s / e], 0.0)
}

/// Degree of saturation S = w Gs/e from the water content w, the specific gravity of the solids Gs and
/// the void ratio e.
///
/// # Errors
/// `OutOfRange` for a water content below 0, a Gs or e not above 0, or a result above 1.
///
/// ```
/// use ricemath_geotech::soil::saturation_from_water_content;
/// assert!((saturation_from_water_content(0.1, 2.7, 0.54).unwrap() - 0.5).abs() < 1e-12);
/// ```
pub fn saturation_from_water_content(
    water_content: f64,
    specific_gravity: f64,
    void_ratio: f64,
) -> Result<f64, Error> {
    Ok(eval_saturation_from_water_content(
        &Settings::DEFAULT,
        &[water_content, specific_gravity, void_ratio],
    )?
    .value)
}

forms_plain! {
    saturation_from_water_content_u, saturation_from_water_content_propagate, eval_saturation_from_water_content, 3, [water_content: POS, specific_gravity: POS, void_ratio: POS]
}

// ---------------------------------------------------------------------------------------------------------
// Unit weights

fn phase_inputs(gs: f64, e: f64) -> Result<(), Error> {
    above(gs, 0.0, "specific_gravity")?;
    at_least(e, 0.0, "void_ratio")
}

fn eval_unit_weight_dry(s: &Settings, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let [gs, e] = *v;
    phase_inputs(gs, e)?;
    let gw = water(s)?;
    let d = 1.0 + e;
    eval_ok(gs * gw / d, [gw / d, -gs * gw / (d * d)], gs / d)
}

/// Dry unit weight Gs gw/(1 + e), N/m^3.
///
/// # Errors
/// `OutOfRange` for a Gs not above 0 or a void ratio below 0.
///
/// ```
/// use ricemath_geotech::soil::unit_weight_dry;
/// assert!((unit_weight_dry(2.7, 0.6).unwrap() - 16548.721875).abs() < 1e-6);
/// ```
pub fn unit_weight_dry(specific_gravity: f64, void_ratio: f64) -> Result<f64, Error> {
    unit_weight_dry_with(&Settings::DEFAULT, specific_gravity, void_ratio)
}

forms_with! {
    unit_weight_dry_with, unit_weight_dry_u, unit_weight_dry_propagate, eval_unit_weight_dry, 2, [specific_gravity: POS, void_ratio: POS]
}

fn eval_unit_weight_moist(s: &Settings, v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let [gs, e, sr] = *v;
    phase_inputs(gs, e)?;
    at_least(sr, 0.0, "saturation")?;
    if sr > 1.0 {
        return Err(out_of_range("saturation"));
    }
    let gw = water(s)?;
    let d = 1.0 + e;
    eval_ok(
        (gs + sr * e) * gw / d,
        [gw / d, gw * (sr - gs) / (d * d), e * gw / d],
        (gs + sr * e) / d,
    )
}

/// Moist unit weight (Gs + S e) gw/(1 + e), N/m^3, for the degree of saturation S (0 to 1).
///
/// # Errors
/// `OutOfRange` for a Gs not above 0, a void ratio below 0 or a saturation outside 0 to 1.
///
/// ```
/// use ricemath_geotech::soil::unit_weight_moist;
/// assert!((unit_weight_moist(2.7, 0.6, 0.5).unwrap() - 18387.46875).abs() < 1e-6);
/// ```
pub fn unit_weight_moist(
    specific_gravity: f64,
    void_ratio: f64,
    saturation: f64,
) -> Result<f64, Error> {
    unit_weight_moist_with(&Settings::DEFAULT, specific_gravity, void_ratio, saturation)
}

forms_with! {
    unit_weight_moist_with, unit_weight_moist_u, unit_weight_moist_propagate, eval_unit_weight_moist, 3, [specific_gravity: POS, void_ratio: POS, saturation: UNIT]
}

fn eval_unit_weight_saturated(s: &Settings, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let [gs, e] = *v;
    phase_inputs(gs, e)?;
    let gw = water(s)?;
    let d = 1.0 + e;
    eval_ok(
        (gs + e) * gw / d,
        [gw / d, gw * (1.0 - gs) / (d * d)],
        (gs + e) / d,
    )
}

/// Saturated unit weight (Gs + e) gw/(1 + e), N/m^3.
///
/// # Errors
/// `OutOfRange` for a Gs not above 0 or a void ratio below 0.
///
/// ```
/// use ricemath_geotech::soil::unit_weight_saturated;
/// assert!((unit_weight_saturated(2.7, 0.6).unwrap() - 20226.215625).abs() < 1e-6);
/// ```
pub fn unit_weight_saturated(specific_gravity: f64, void_ratio: f64) -> Result<f64, Error> {
    unit_weight_saturated_with(&Settings::DEFAULT, specific_gravity, void_ratio)
}

forms_with! {
    unit_weight_saturated_with, unit_weight_saturated_u, unit_weight_saturated_propagate, eval_unit_weight_saturated, 2, [specific_gravity: POS, void_ratio: POS]
}

fn eval_unit_weight_buoyant(s: &Settings, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let sat = eval_unit_weight_saturated(s, v)?;
    let [gs, e] = *v;
    let gw = water(s)?;
    let d = 1.0 + e;
    eval_ok(
        sat.value - gw,
        [gw / d, -(gs - 1.0) * gw / (d * d)],
        (gs - 1.0) / d,
    )
}

/// Buoyant unit weight: the saturated unit weight minus gw, N/m^3.
///
/// # Errors
/// `OutOfRange` for a Gs not above 0 or a void ratio below 0.
///
/// ```
/// use ricemath_geotech::soil::unit_weight_buoyant;
/// assert!((unit_weight_buoyant(2.7, 0.6).unwrap() - 10419.565625).abs() < 1e-6);
/// ```
pub fn unit_weight_buoyant(specific_gravity: f64, void_ratio: f64) -> Result<f64, Error> {
    unit_weight_buoyant_with(&Settings::DEFAULT, specific_gravity, void_ratio)
}

forms_with! {
    unit_weight_buoyant_with, unit_weight_buoyant_u, unit_weight_buoyant_propagate, eval_unit_weight_buoyant, 2, [specific_gravity: POS, void_ratio: POS]
}

/// The four unit weights of a soil, N/m^3.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitWeights {
    /// Dry unit weight.
    pub dry: f64,
    /// Moist unit weight at the given degree of saturation.
    pub moist: f64,
    /// Saturated unit weight.
    pub saturated: f64,
    /// Buoyant unit weight.
    pub buoyant: f64,
}

/// The four unit weights of a soil from Gs, e and S, with the default settings.
///
/// # Errors
/// As the four single functions.
///
/// ```
/// use ricemath_geotech::soil::unit_weights;
/// let w = unit_weights(2.7, 0.6, 0.5).unwrap();
/// assert!((w.buoyant - 10419.565625).abs() < 1e-6);
/// ```
pub fn unit_weights(gs: f64, e: f64, s: f64) -> Result<UnitWeights, Error> {
    unit_weights_with(&Settings::DEFAULT, gs, e, s)
}

/// The same with the settings of the caller.
///
/// # Errors
/// As [`unit_weights`].
pub fn unit_weights_with(
    settings: &Settings,
    gs: f64,
    e: f64,
    s: f64,
) -> Result<UnitWeights, Error> {
    Ok(UnitWeights {
        dry: unit_weight_dry_with(settings, gs, e)?,
        moist: unit_weight_moist_with(settings, gs, e, s)?,
        saturated: unit_weight_saturated_with(settings, gs, e)?,
        buoyant: unit_weight_buoyant_with(settings, gs, e)?,
    })
}

/// The four unit weights with their standard deviations (each from its own `_u` form).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitWeightsU {
    /// Dry unit weight.
    pub dry: Uncertain<f64>,
    /// Moist unit weight.
    pub moist: Uncertain<f64>,
    /// Saturated unit weight.
    pub saturated: Uncertain<f64>,
    /// Buoyant unit weight.
    pub buoyant: Uncertain<f64>,
}

/// The four unit weights with standard deviations. Each result has its own standard deviation: the results
/// share their inputs, so use the `_propagate` form of a single weight when the correlation matters.
///
/// # Errors
/// As the four single `_u` functions.
pub fn unit_weights_u(
    settings: &Settings,
    gs: Measured<f64>,
    e: Measured<f64>,
    s: Measured<f64>,
) -> Result<UnitWeightsU, UncertainError> {
    Ok(UnitWeightsU {
        dry: unit_weight_dry_u(settings, gs, e)?,
        moist: unit_weight_moist_u(settings, gs, e, s)?,
        saturated: unit_weight_saturated_u(settings, gs, e)?,
        buoyant: unit_weight_buoyant_u(settings, gs, e)?,
    })
}

// ---------------------------------------------------------------------------------------------------------
// Relative density

fn eval_relative_density(_: &Settings, v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let [e, e_max, e_min] = *v;
    at_least(e, 0.0, "void_ratio")?;
    at_least(e_min, 0.0, "e_min")?;
    finite(e_max, "e_max")?;
    if e_max <= e_min {
        return Err(out_of_range("e_max"));
    }
    let r = e_max - e_min;
    eval_ok(
        (e_max - e) / r,
        [-1.0 / r, (e - e_min) / (r * r), (e_max - e) / (r * r)],
        0.0,
    )
}

/// Relative density (e_max - e)/(e_max - e_min) as a number, not cut to 0 and 1. The function
/// [`relative_density`] adds the flag.
///
/// # Errors
/// `OutOfRange` for a negative void ratio or e_min, or an e_max that is not above e_min.
pub fn relative_density_value(void_ratio: f64, e_max: f64, e_min: f64) -> Result<f64, Error> {
    Ok(eval_relative_density(&Settings::DEFAULT, &[void_ratio, e_max, e_min])?.value)
}

forms_plain! {
    relative_density_u, relative_density_propagate, eval_relative_density, 3, [void_ratio: POS, e_max: POS, e_min: POS]
}

/// A relative density and the flag that says it is outside 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RelativeDensity {
    /// The value, not cut.
    pub value: f64,
    /// True when the value is below 0 or above 1: the void ratio is outside the limits of the test.
    pub outside_limits: bool,
}

/// Relative density (e_max - e)/(e_max - e_min). A value outside 0 to 1 is returned with a flag, not cut.
///
/// # Errors
/// `OutOfRange` for a negative void ratio or e_min, or an e_max that is not above e_min.
///
/// ```
/// use ricemath_geotech::soil::relative_density;
/// let d = relative_density(0.6, 0.9, 0.4).unwrap();
/// assert!((d.value - 0.6).abs() < 1e-12 && !d.outside_limits);
/// assert!(relative_density(1.0, 0.9, 0.4).unwrap().outside_limits);
/// ```
pub fn relative_density(e: f64, e_max: f64, e_min: f64) -> Result<RelativeDensity, Error> {
    let value = relative_density_value(e, e_max, e_min)?;
    Ok(RelativeDensity {
        value,
        outside_limits: !(0.0..=1.0).contains(&value),
    })
}

// ---------------------------------------------------------------------------------------------------------
// Stress

fn eval_effective_vertical_stress(_: &Settings, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let [sigma, u] = *v;
    at_least(sigma, 0.0, "total_stress")?;
    finite(u, "pore_pressure")?;
    eval_ok(sigma - u, [1.0, -1.0], 0.0)
}

/// Effective vertical stress sigma' = sigma - u, Pa. A pore pressure below 0 (suction) is allowed.
///
/// # Errors
/// `OutOfRange` for a total stress below 0 or a value that is not finite.
///
/// ```
/// use ricemath_geotech::soil::effective_vertical_stress;
/// assert_eq!(effective_vertical_stress(100e3, 30e3).unwrap(), 70e3);
/// ```
pub fn effective_vertical_stress(total_stress: f64, pore_pressure: f64) -> Result<f64, Error> {
    Ok(eval_effective_vertical_stress(&Settings::DEFAULT, &[total_stress, pore_pressure])?.value)
}

forms_plain! {
    effective_vertical_stress_u, effective_vertical_stress_propagate, eval_effective_vertical_stress, 2, [total_stress: POS, pore_pressure: ANY]
}

/// Total stress, pore pressure and effective stress at a depth, Pa.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StressProfile {
    /// Total vertical stress.
    pub total: f64,
    /// Pore pressure (hydrostatic below the water table, 0 above it).
    pub pore: f64,
    /// Effective vertical stress, total minus pore.
    pub effective: f64,
}

/// Stresses at depth `z` in layers, with the default settings.
///
/// The caller slices the profile: `thickness[i]` (m) and `unit_weight[i]` (N/m^3) of layer i, from the top.
/// The unit weight of each layer is the one that holds at its water state (moist above the water table,
/// saturated below it). The pore pressure is hydrostatic: `unit_weight_water` times the depth below the
/// water table; give `f64::INFINITY` as the water depth for a profile with no water table.
///
/// # Errors
/// `OutOfRange` for slices that are empty or of different length, a thickness or unit weight not above 0,
/// a negative water depth, or a depth outside 0 to the sum of the thicknesses.
///
/// ```
/// use ricemath_geotech::soil::layered_vertical_stress;
/// let p = layered_vertical_stress(&[2.0, 3.0], &[18000.0, 20000.0], 2.0, 4.0).unwrap();
/// assert_eq!(p.total, 76000.0);
/// assert!((p.pore - 19613.3).abs() < 1e-9);
/// ```
pub fn layered_vertical_stress(
    thickness: &[f64],
    unit_weight: &[f64],
    water_depth: f64,
    z: f64,
) -> Result<StressProfile, Error> {
    layered_vertical_stress_with(&Settings::DEFAULT, thickness, unit_weight, water_depth, z)
}

/// The same with the settings of the caller. There is no `_u` or `_propagate` form: the inputs are slices.
///
/// # Errors
/// As [`layered_vertical_stress`].
pub fn layered_vertical_stress_with(
    settings: &Settings,
    thickness: &[f64],
    unit_weight: &[f64],
    water_depth: f64,
    z: f64,
) -> Result<StressProfile, Error> {
    if thickness.is_empty() || thickness.len() != unit_weight.len() {
        return Err(out_of_range("thickness"));
    }
    if water_depth.is_nan() || water_depth < 0.0 {
        return Err(out_of_range("water_depth"));
    }
    let gw = water(settings)?;
    let mut top = 0.0;
    let mut total = 0.0;
    for (h, g) in thickness.iter().zip(unit_weight) {
        above(*h, 0.0, "thickness")?;
        above(*g, 0.0, "unit_weight")?;
        let inside = (z - top).max(0.0).min(*h);
        total += inside * g;
        top += h;
    }
    if !(z.is_finite() && z >= 0.0 && z <= top) {
        return Err(out_of_range("z"));
    }
    let pore = gw * (z - water_depth).max(0.0);
    let r = StressProfile {
        total,
        pore,
        effective: total - pore,
    };
    if r.total.is_finite() && r.pore.is_finite() {
        Ok(r)
    } else {
        Err(Error::NotFinite { argument: "result" })
    }
}

// ---------------------------------------------------------------------------------------------------------
// Seepage

fn eval_darcy_velocity(_: &Settings, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let [k, i] = *v;
    above(k, 0.0, "permeability")?;
    finite(i, "gradient")?;
    eval_ok(k * i, [i, k], 0.0)
}

/// Darcy velocity v = k i, m/s, from the permeability k (m/s) and the hydraulic gradient i.
///
/// # Errors
/// `OutOfRange` for a permeability not above 0 or a gradient that is not finite.
///
/// ```
/// use ricemath_geotech::soil::darcy_velocity;
/// assert_eq!(darcy_velocity(1e-5, 0.5).unwrap(), 5e-6);
/// ```
pub fn darcy_velocity(permeability: f64, gradient: f64) -> Result<f64, Error> {
    Ok(eval_darcy_velocity(&Settings::DEFAULT, &[permeability, gradient])?.value)
}

forms_plain! {
    darcy_velocity_u, darcy_velocity_propagate, eval_darcy_velocity, 2, [permeability: POS, gradient: ANY]
}

fn eval_darcy_flow(_: &Settings, v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let [k, i, area] = *v;
    above(k, 0.0, "permeability")?;
    finite(i, "gradient")?;
    above(area, 0.0, "area")?;
    eval_ok(k * i * area, [i * area, k * area, k * i], 0.0)
}

/// Flow q = k i A, m^3/s, through the area A (m^2).
///
/// # Errors
/// `OutOfRange` for a permeability or area not above 0, or a gradient that is not finite.
///
/// ```
/// use ricemath_geotech::soil::darcy_flow;
/// assert_eq!(darcy_flow(1e-5, 0.5, 2.0).unwrap(), 1e-5);
/// ```
pub fn darcy_flow(permeability: f64, gradient: f64, area: f64) -> Result<f64, Error> {
    Ok(eval_darcy_flow(&Settings::DEFAULT, &[permeability, gradient, area])?.value)
}

forms_plain! {
    darcy_flow_u, darcy_flow_propagate, eval_darcy_flow, 3, [permeability: POS, gradient: ANY, area: POS]
}

fn eval_seepage_velocity(_: &Settings, v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let [k, i, n] = *v;
    above(k, 0.0, "permeability")?;
    finite(i, "gradient")?;
    above(n, 0.0, "porosity")?;
    if n > 1.0 {
        return Err(out_of_range("porosity"));
    }
    let q = k * i / n;
    eval_ok(q, [i / n, k / n, -q / n], 0.0)
}

/// Seepage velocity k i/n, m/s, through the pores of porosity n (above 0, at most 1).
///
/// # Errors
/// `OutOfRange` for a permeability not above 0, a gradient that is not finite or a porosity outside 0 to 1.
///
/// ```
/// use ricemath_geotech::soil::seepage_velocity;
/// assert_eq!(seepage_velocity(1e-5, 0.5, 0.5).unwrap(), 1e-5);
/// ```
pub fn seepage_velocity(permeability: f64, gradient: f64, porosity: f64) -> Result<f64, Error> {
    Ok(eval_seepage_velocity(&Settings::DEFAULT, &[permeability, gradient, porosity])?.value)
}

forms_plain! {
    seepage_velocity_u, seepage_velocity_propagate, eval_seepage_velocity, 3, [permeability: POS, gradient: ANY, porosity: UNIT]
}

/// The three results of Darcy's law.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seepage {
    /// Darcy velocity k i, m/s.
    pub velocity: f64,
    /// Flow k i A, m^3/s.
    pub flow: f64,
    /// Seepage velocity k i/n, m/s.
    pub seepage_velocity: f64,
}

/// Darcy velocity k i, flow k i A and seepage velocity k i/n.
///
/// # Errors
/// As the three single functions.
///
/// ```
/// use ricemath_geotech::soil::darcy_seepage;
/// let s = darcy_seepage(1e-5, 0.5, 2.0, 0.5).unwrap();
/// assert_eq!(s.velocity, 5e-6);
/// assert_eq!(s.seepage_velocity, 1e-5);
/// ```
pub fn darcy_seepage(k: f64, i: f64, area: f64, porosity: f64) -> Result<Seepage, Error> {
    Ok(Seepage {
        velocity: darcy_velocity(k, i)?,
        flow: darcy_flow(k, i, area)?,
        seepage_velocity: seepage_velocity(k, i, porosity)?,
    })
}

/// The three results of Darcy's law with standard deviations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeepageU {
    /// Darcy velocity.
    pub velocity: Uncertain<f64>,
    /// Flow.
    pub flow: Uncertain<f64>,
    /// Seepage velocity.
    pub seepage_velocity: Uncertain<f64>,
}

/// [`darcy_seepage`] with standard deviations. Each result has its own standard deviation; use the
/// `_propagate` form of a single result when the correlation between results matters.
///
/// # Errors
/// As the three single `_u` functions.
pub fn darcy_seepage_u(
    k: Measured<f64>,
    i: Measured<f64>,
    area: Measured<f64>,
    porosity: Measured<f64>,
) -> Result<SeepageU, UncertainError> {
    Ok(SeepageU {
        velocity: darcy_velocity_u(k, i)?,
        flow: darcy_flow_u(k, i, area)?,
        seepage_velocity: seepage_velocity_u(k, i, porosity)?,
    })
}

/// The permeability of a layered soil along and across the layers, m/s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EquivalentPermeability {
    /// Along the layers: sum(k h)/sum(h).
    pub along: f64,
    /// Across the layers: sum(h)/sum(h/k).
    pub across: f64,
}

/// Equivalent permeability of layers of thickness `thickness[i]` (m) and permeability `k[i]` (m/s).
///
/// There is no `_u` or `_propagate` form: the inputs are slices.
///
/// # Errors
/// `OutOfRange` for slices that are empty or of different length, or a value not above 0.
///
/// ```
/// use ricemath_geotech::soil::equivalent_permeability;
/// let p = equivalent_permeability(&[1.0, 1.0], &[1e-4, 1e-6]).unwrap();
/// assert!((p.along - 5.05e-5).abs() < 1e-12);
/// assert!((p.across - 2.0 / 1_010_000.0).abs() < 1e-15);
/// ```
pub fn equivalent_permeability(
    thickness: &[f64],
    k: &[f64],
) -> Result<EquivalentPermeability, Error> {
    if thickness.is_empty() || thickness.len() != k.len() {
        return Err(out_of_range("thickness"));
    }
    let (mut h_sum, mut kh, mut resistance) = (0.0, 0.0, 0.0);
    for (h, ki) in thickness.iter().zip(k) {
        above(*h, 0.0, "thickness")?;
        above(*ki, 0.0, "permeability")?;
        h_sum += h;
        kh += ki * h;
        resistance += h / ki;
    }
    let r = EquivalentPermeability {
        along: kh / h_sum,
        across: h_sum / resistance,
    };
    if r.along.is_finite() && r.across.is_finite() && r.across > 0.0 {
        Ok(r)
    } else {
        Err(Error::NotFinite { argument: "result" })
    }
}

fn eval_critical_hydraulic_gradient(_: &Settings, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let [gs, e] = *v;
    at_least(gs, 1.0, "specific_gravity")?;
    at_least(e, 0.0, "void_ratio")?;
    let d = 1.0 + e;
    eval_ok((gs - 1.0) / d, [1.0 / d, -(gs - 1.0) / (d * d)], 0.0)
}

/// Critical hydraulic gradient (Gs - 1)/(1 + e). It equals the buoyant unit weight over the unit weight
/// of water.
///
/// # Errors
/// `OutOfRange` for a Gs below 1 or a void ratio below 0.
///
/// ```
/// use ricemath_geotech::soil::critical_hydraulic_gradient;
/// assert_eq!(critical_hydraulic_gradient(2.7, 0.6).unwrap(), 1.0625);
/// ```
pub fn critical_hydraulic_gradient(specific_gravity: f64, void_ratio: f64) -> Result<f64, Error> {
    Ok(
        eval_critical_hydraulic_gradient(&Settings::DEFAULT, &[specific_gravity, void_ratio])?
            .value,
    )
}

forms_plain! {
    critical_hydraulic_gradient_u, critical_hydraulic_gradient_propagate, eval_critical_hydraulic_gradient, 2, [specific_gravity: (1.0, NO_LIMIT), void_ratio: POS]
}

fn eval_exit_gradient_safety(_: &Settings, v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let [ic, ie] = *v;
    at_least(ic, 0.0, "critical_gradient")?;
    above(ie, 0.0, "exit_gradient")?;
    eval_ok(ic / ie, [1.0 / ie, -ic / (ie * ie)], 0.0)
}

/// Safety factor against an exit gradient: the critical gradient over the exit gradient.
///
/// # Errors
/// `OutOfRange` for a critical gradient below 0 or an exit gradient not above 0.
///
/// ```
/// use ricemath_geotech::soil::exit_gradient_safety;
/// assert_eq!(exit_gradient_safety(1.0, 0.5).unwrap(), 2.0);
/// ```
pub fn exit_gradient_safety(critical_gradient: f64, exit_gradient: f64) -> Result<f64, Error> {
    Ok(eval_exit_gradient_safety(&Settings::DEFAULT, &[critical_gradient, exit_gradient])?.value)
}

forms_plain! {
    exit_gradient_safety_u, exit_gradient_safety_propagate, eval_exit_gradient_safety, 2, [critical_gradient: POS, exit_gradient: POS]
}

// ---------------------------------------------------------------------------------------------------------
// Shear strength

fn eval_mohr_coulomb_shear_strength(_: &Settings, v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let [c, sigma, phi] = *v;
    at_least(c, 0.0, "cohesion")?;
    at_least(sigma, 0.0, "effective_stress")?;
    if !(0.0..FRAC_PI_2).contains(&phi) {
        return Err(out_of_range("friction_angle"));
    }
    let t = libm::tan(phi);
    eval_ok(c + sigma * t, [1.0, t, sigma * (1.0 + t * t)], 0.0)
}

/// Mohr-Coulomb shear strength c + sigma' tan(phi), Pa, for an effective normal stress sigma' of 0 or more.
/// The friction angle phi is in radians, from 0 up to, not including, pi/2.
///
/// # Errors
/// `OutOfRange` for a cohesion or effective stress below 0 or a friction angle outside its range.
///
/// ```
/// use ricemath_geotech::soil::mohr_coulomb_shear_strength;
/// let tau = mohr_coulomb_shear_strength(10e3, 100e3, 30.0_f64.to_radians()).unwrap();
/// assert!((tau - 67735.026919).abs() < 1e-5);
/// ```
pub fn mohr_coulomb_shear_strength(
    cohesion: f64,
    effective_stress: f64,
    friction_angle: f64,
) -> Result<f64, Error> {
    Ok(eval_mohr_coulomb_shear_strength(
        &Settings::DEFAULT,
        &[cohesion, effective_stress, friction_angle],
    )?
    .value)
}

forms_plain! {
    mohr_coulomb_shear_strength_u, mohr_coulomb_shear_strength_propagate, eval_mohr_coulomb_shear_strength, 3, [cohesion: POS, effective_stress: POS, friction_angle: FRICTION]
}

fn eval_mohr_coulomb_safety(_: &Settings, v: &[f64; 4]) -> Result<Eval<4>, Error> {
    let [s1, s3, c, phi] = *v;
    at_least(s3, 0.0, "minor_stress")?;
    finite(s1, "major_stress")?;
    if s1 <= s3 {
        return Err(out_of_range("major_stress"));
    }
    at_least(c, 0.0, "cohesion")?;
    if !(0.0..FRAC_PI_2).contains(&phi) {
        return Err(out_of_range("friction_angle"));
    }
    let (sin, cos) = (libm::sin(phi), libm::cos(phi));
    let p = f64::midpoint(s1, s3);
    let q = (s1 - s3) / 2.0;
    let strength = c * cos + p * sin;
    let f = strength / q;
    // d/ds1 and d/ds3 of (c cos + p sin)/q, with p = (s1 + s3)/2 and q = (s1 - s3)/2
    let a = sin / (2.0 * q);
    let b = strength / (2.0 * q * q);
    eval_ok(f, [a - b, a + b, cos / q, (p * cos - c * sin) / q], 0.0)
}

/// Safety of a stress state against the Mohr-Coulomb line: the radius of the circle that touches the
/// strength line, c cos(phi) + p sin(phi) with p = (s1 + s3)/2, over the radius of the stress circle
/// q = (s1 - s3)/2. The stresses are effective stresses in Pa. A value below 1 means the circle crosses
/// the line.
///
/// # Errors
/// `OutOfRange` for a minor stress or cohesion below 0, a major stress that is not above the minor
/// stress, or a friction angle outside 0 up to pi/2.
///
/// ```
/// use ricemath_geotech::soil::mohr_coulomb_safety;
/// let f = mohr_coulomb_safety(300e3, 100e3, 0.0, 30.0_f64.to_radians()).unwrap();
/// assert!((f - 1.0).abs() < 1e-12);
/// ```
pub fn mohr_coulomb_safety(
    major_stress: f64,
    minor_stress: f64,
    cohesion: f64,
    friction_angle: f64,
) -> Result<f64, Error> {
    Ok(eval_mohr_coulomb_safety(
        &Settings::DEFAULT,
        &[major_stress, minor_stress, cohesion, friction_angle],
    )?
    .value)
}

forms_plain! {
    mohr_coulomb_safety_u, mohr_coulomb_safety_propagate, eval_mohr_coulomb_safety, 4, [major_stress: POS, minor_stress: POS, cohesion: POS, friction_angle: FRICTION]
}
