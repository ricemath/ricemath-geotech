//! A first liquefaction check: cyclic stress ratio, magnitude scaling factor and the factor of safety.
//!
//! Units are SI: stresses in Pa, `a_max/g` and the ratios dimensionless. The formulas are the definitions of
//! the NIST report PB99117897 (NIST GCR 99-777): Eq. 2.1 (cyclic stress ratio) and Eq. 2.13 (magnitude scaling
//! factor). The clean-sand curve CRR7.5 against (N1)60 is not printed as an equation in a document of this
//! library, so it is left out: the caller gives CRR7.5 to [`liquefaction_safety`].

use crate::error::Error;
use crate::settings::{MsfSet, Settings};
use crate::slope::{ANY, D, POS, UNIT, bad, forms, nonneg, positive, propagate, value_of, within};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};

fn eval_csr(x: &[D<5>; 5]) -> Result<D<5>, Error> {
    // fraction, a_max/g, sigma_v, sigma_v_eff, r_d
    if !(x[0].v.is_finite() && x[0].v > 0.0 && x[0].v <= 1.0) {
        return Err(bad("equivalent_stress_fraction"));
    }
    nonneg(x[1].v, "a_max_over_g")?;
    positive(x[2].v, "sigma_v")?;
    positive(x[3].v, "sigma_v_eff")?;
    within(x[4].v, 0.0, 1.0, "r_d")?;
    Ok(x[0] * x[1] * (x[2] / x[3]) * x[4])
}

/// Cyclic stress ratio `CSR = f a/g (sigma_v/sigma_v') r_d` with the default `equivalent_stress_fraction`
/// f = 0.65 (NIST GCR 99-777 Eq. 2.1).
///
/// Units: `a_max_over_g` (peak ground acceleration over g) and `r_d` dimensionless; `sigma_v` (total) and
/// `sigma_v_eff` (effective vertical stress) in Pa; result dimensionless.
/// Range: `a_max_over_g >= 0`, `sigma_v > 0`, `sigma_v_eff > 0`, `0 <= r_d <= 1`.
///
/// # Errors
/// `OutOfRange` for an argument outside the range.
///
/// ```
/// use ricemath_geotech::liquefaction::cyclic_stress_ratio;
/// let c = cyclic_stress_ratio(0.2, 100e3, 60e3, 0.95).unwrap();
/// assert!((c - 0.65 * 0.2 * (100.0 / 60.0) * 0.95).abs() < 1e-15);
/// ```
pub fn cyclic_stress_ratio(
    a_max_over_g: f64,
    sigma_v: f64,
    sigma_v_eff: f64,
    r_d: f64,
) -> Result<f64, Error> {
    cyclic_stress_ratio_with(&Settings::DEFAULT, a_max_over_g, sigma_v, sigma_v_eff, r_d)
}

/// The same with the settings of the caller (`equivalent_stress_fraction`).
///
/// # Errors
/// As the plain call; `OutOfRange` also for a setting outside (0, 1].
pub fn cyclic_stress_ratio_with(
    settings: &Settings,
    a_max_over_g: f64,
    sigma_v: f64,
    sigma_v_eff: f64,
    r_d: f64,
) -> Result<f64, Error> {
    value_of(
        &[
            settings.equivalent_stress_fraction.value(),
            a_max_over_g,
            sigma_v,
            sigma_v_eff,
            r_d,
        ],
        eval_csr,
    )
}

const CSR_NAMES: [&str; 5] = [
    "equivalent_stress_fraction",
    "a_max_over_g",
    "sigma_v",
    "sigma_v_eff",
    "r_d",
];

/// The same with a standard deviation for each input and for `equivalent_stress_fraction` (default: exact).
///
/// # Errors
/// As the plain call, and `BadStdDev` for a negative or non-finite standard deviation.
pub fn cyclic_stress_ratio_u(
    a_max_over_g: Measured<f64>,
    sigma_v: Measured<f64>,
    sigma_v_eff: Measured<f64>,
    r_d: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    cyclic_stress_ratio_with_u(&Settings::DEFAULT, a_max_over_g, sigma_v, sigma_v_eff, r_d)
}

/// As [`cyclic_stress_ratio_u`] with the settings of the caller; their standard deviation counts.
///
/// # Errors
/// As [`cyclic_stress_ratio_u`].
pub fn cyclic_stress_ratio_with_u(
    settings: &Settings,
    a_max_over_g: Measured<f64>,
    sigma_v: Measured<f64>,
    sigma_v_eff: Measured<f64>,
    r_d: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let f = settings.equivalent_stress_fraction;
    Ok(cyclic_stress_ratio_propagate(
        &[
            f.value(),
            a_max_over_g.value(),
            sigma_v.value(),
            sigma_v_eff.value(),
            r_d.value(),
        ],
        &[
            f.std_dev(),
            a_max_over_g.std_dev(),
            sigma_v.std_dev(),
            sigma_v_eff.std_dev(),
            r_d.std_dev(),
        ],
        None,
    )?
    .output)
}

/// The low-level form: inputs in the order `equivalent_stress_fraction`, `a_max_over_g`, `sigma_v`,
/// `sigma_v_eff`, `r_d`; correlated inputs; the gradient has one entry for each input.
///
/// # Errors
/// As the `_u` form, and `BadCorrelation` for a matrix that is not symmetric, has a diagonal other than 1
/// or is not positive semidefinite.
pub fn cyclic_stress_ratio_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    propagate(
        values,
        std_devs,
        correlation,
        &CSR_NAMES,
        &[UNIT, POS, POS, POS, UNIT],
        eval_csr,
    )
}

fn eval_msf(x: &[D<2>; 2]) -> Result<D<2>, Error> {
    // m, n
    positive(x[0].v, "m")?;
    if !x[1].v.is_finite() {
        return Err(bad("n"));
    }
    Ok((x[0] / D::c(7.5)).pow(x[1]))
}

forms! {
    /// Magnitude scaling factor `MSF = (M/7.5)^n` (NIST GCR 99-777 Eq. 2.13). The named exponents are
    /// [`MsfSet::NCEER_LOWER`] (n = -2.56) and [`MsfSet::NCEER_UPPER`] (n = -3.3, for M at or below 7.5).
    ///
    /// Units: `m` moment magnitude; `n` the exponent; result dimensionless. Range: `m > 0`, `n` finite.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::liquefaction::magnitude_scaling_factor;
    /// assert_eq!(magnitude_scaling_factor(7.5, -2.56).unwrap(), 1.0);
    /// let f = magnitude_scaling_factor(6.0, -2.56).unwrap();
    /// assert!((f - 1.7704743258).abs() < 1e-9);
    /// ```
    pub fn magnitude_scaling_factor(m: f64, n: f64) -> Result<f64, Error> {
        value_of(&[m, n], eval_msf)
    },
    magnitude_scaling_factor_u, magnitude_scaling_factor_propagate, eval_msf, 2,
    [m: POS, n: ANY]
}

/// The magnitude scaling factor with a named exponent set.
///
/// # Errors
/// `OutOfRange` for `m` outside the range of the set (the upper set ends at M = 7.5) or outside `m > 0`.
///
/// ```
/// use ricemath_geotech::{liquefaction::magnitude_scaling_factor_set, settings::MsfSet};
/// let f = magnitude_scaling_factor_set(6.0, &MsfSet::NCEER_UPPER).unwrap();
/// assert!((f - (6.0_f64 / 7.5).powf(-3.3)).abs() < 1e-12);
/// ```
pub fn magnitude_scaling_factor_set(m: f64, set: &MsfSet) -> Result<f64, Error> {
    if m > set.valid_max_m {
        return Err(bad("m"));
    }
    magnitude_scaling_factor(m, set.n)
}

/// The same as [`magnitude_scaling_factor_set`] with a standard deviation for the magnitude.
///
/// The exponent of the set is a constant of the set and has no standard deviation here. The value is the plain
/// result bit for bit.
///
/// # Errors
/// As the plain call; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_geotech::{liquefaction::magnitude_scaling_factor_set_u, settings::MsfSet, uncertain::Measured};
/// let m = Measured::new(6.0, 0.1).unwrap();
/// let f = magnitude_scaling_factor_set_u(m, &MsfSet::NCEER_UPPER).unwrap();
/// assert!(f.std_dev > 0.0);
/// ```
pub fn magnitude_scaling_factor_set_u(
    m: Measured<f64>,
    set: &MsfSet,
) -> Result<Uncertain<f64>, UncertainError> {
    let value = magnitude_scaling_factor_set(m.value(), set)?;
    let mut r = magnitude_scaling_factor_u(m, Measured::exact(set.n))?;
    r.value = value;
    Ok(r)
}

fn eval_safety(x: &[D<3>; 3]) -> Result<D<3>, Error> {
    // crr75, msf, csr
    nonneg(x[0].v, "crr75")?;
    positive(x[1].v, "msf")?;
    positive(x[2].v, "csr")?;
    Ok(x[0] * x[1] / x[2])
}

forms! {
    /// Factor of safety against liquefaction `FS = CRR7.5 MSF / CSR`.
    ///
    /// Units: all dimensionless. Range: `crr75 >= 0`, `msf > 0`, `csr > 0`. `crr75` is an argument: this
    /// library prints no curve of CRR against (N1)60.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::liquefaction::liquefaction_safety;
    /// assert_eq!(liquefaction_safety(0.25, 2.0, 0.5).unwrap(), 1.0);
    /// ```
    pub fn liquefaction_safety(crr75: f64, msf: f64, csr: f64) -> Result<f64, Error> {
        value_of(&[crr75, msf, csr], eval_safety)
    },
    liquefaction_safety_u, liquefaction_safety_propagate, eval_safety, 3,
    [crr75: POS, msf: POS, csr: POS]
}
