//! Measured numbers, results with a standard deviation and the budget of an estimate.
//!
//! See `spec/uncertainty.md`. The library is `f64` only.

use crate::error::Error;
use core::fmt;

/// A number with a standard deviation. A standard deviation of 0 means an exact number.
///
/// ```
/// use ricemath_geotech::uncertain::Measured;
/// let g = Measured::new(9.81, 0.01).unwrap();
/// assert_eq!(g.value(), 9.81);
/// assert_eq!(Measured::exact(2.0).std_dev(), 0.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl Measured<f64> {
    /// Make a measured number. The value is not checked: the function that receives it checks its range.
    ///
    /// # Errors
    /// `BadStdDev` (with an empty input name) when `std_dev` is negative, infinite or NaN.
    ///
    /// ```
    /// use ricemath_geotech::uncertain::Measured;
    /// assert!(Measured::new(1.0, -1.0).is_err());
    /// ```
    pub fn new(value: f64, std_dev: f64) -> Result<Self, UncertainError> {
        if std_dev.is_nan() || std_dev.is_infinite() || std_dev < 0.0 {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }

    /// An exact number (standard deviation 0).
    ///
    /// ```
    /// use ricemath_geotech::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0).std_dev(), 0.0);
    /// ```
    #[must_use]
    pub const fn exact(value: f64) -> Self {
        Self {
            value,
            std_dev: 0.0,
        }
    }

    /// The value.
    ///
    /// ```
    /// use ricemath_geotech::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0).value(), 3.0);
    /// ```
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }

    /// The standard deviation.
    ///
    /// ```
    /// use ricemath_geotech::uncertain::Measured;
    /// assert_eq!(Measured::new(3.0, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    #[must_use]
    pub const fn std_dev(&self) -> f64 {
        self.std_dev
    }

    /// For the constants of the library, whose standard deviation is known to be valid.
    pub(crate) const fn new_unchecked(value: f64, std_dev: f64) -> Self {
        Self { value, std_dev }
    }
}

/// The kind of a warning.
///
/// ```
/// use ricemath_geotech::uncertain::WarningKind;
/// assert_eq!(WarningKind::NearLimit, WarningKind::NearLimit);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The value plus or minus 2 standard deviations leaves the range of an input.
    NearLimit,
    /// An input is outside the range where the calibration set was fitted.
    OutsideCalibration,
}

/// A warning about an input.
///
/// ```
/// use ricemath_geotech::uncertain::{Warning, WarningKind};
/// let w = Warning { kind: WarningKind::NearLimit, input: "phi" };
/// assert_eq!(w.to_string(), "near_limit: phi");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind of the warning.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
            WarningKind::OutsideCalibration => write!(f, "outside_calibration: {}", self.input),
        }
    }
}

/// A result with its standard deviation.
///
/// ```
/// use ricemath_geotech::uncertain::Uncertain;
/// let u = Uncertain { value: 2.0, std_dev: 0.5, warning: None };
/// assert_eq!(u.to_string(), "2 +/- 0.5");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value, with the same bits as the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// One output of a function that cannot give its standard deviation.
///
/// ```
/// use ricemath_geotech::uncertain::Unavailable;
/// assert_eq!(Unavailable { reason: "seam" }.to_string(), "unavailable: seam");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why the output is not available.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of the forms with uncertainty.
///
/// ```
/// use ricemath_geotech::uncertain::UncertainError;
/// let e = UncertainError::BadStdDev { input: "depth" };
/// assert_eq!(e.to_string(), "std_dev of input `depth` is negative, infinite or NaN");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input, or an empty text when it is not known.
        input: &'static str,
    },
    /// A correlation matrix is not symmetric, has a diagonal other than 1 or is not positive semidefinite.
    BadCorrelation {
        /// What is wrong with the matrix.
        reason: &'static str,
    },
    /// An output is not available.
    Unavailable(Unavailable),
    /// The plain error.
    Plain(Error),
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for UncertainError {}

/// The result of a `_propagate` form with one output.
///
/// ```
/// use ricemath_geotech::uncertain::{Propagated, Uncertain};
/// let p = Propagated { output: Uncertain { value: 1.0, std_dev: 0.1, warning: None }, gradient: [2.0, 3.0] };
/// assert_eq!(p.gradient.len(), 2);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The value and its standard deviation.
    pub output: Uncertain<T>,
    /// The partial derivative for each input.
    pub gradient: [T; N],
}

/// The result of a `_budget` form: three sources of uncertainty and their total.
///
/// ```
/// use ricemath_geotech::uncertain::Budget;
/// let b = Budget { value: 1.0, from_inputs: 3.0, from_settings: 4.0, scatter: 0.0, total: 5.0, warning: None };
/// assert_eq!(b.total, 5.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Budget<T> {
    /// The value.
    pub value: T,
    /// The part from the inputs of the caller.
    pub from_inputs: T,
    /// The part from the coefficients and other settings.
    pub from_settings: T,
    /// The intrinsic scatter of the relation.
    pub scatter: T,
    /// The square root of the sum of the squares of the three parts.
    pub total: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

/// Value, lower bound and upper bound (at one standard deviation) of a quantity from its log10.
///
/// This function has no error: it does not check the value of the measured number, so a NaN value gives NaN.
///
/// ```
/// use ricemath_geotech::uncertain::{linear_from_log10, Measured};
/// let (v, lo, hi) = linear_from_log10(Measured::new(2.0, 0.0).unwrap());
/// assert!((v - 100.0).abs() < 1e-9 && lo == v && hi == v);
/// ```
#[must_use]
pub fn linear_from_log10(value_dex: Measured<f64>) -> (f64, f64, f64) {
    let v = value_dex.value();
    let s = value_dex.std_dev();
    (
        libm::pow(10.0, v),
        libm::pow(10.0, v - s),
        libm::pow(10.0, v + s),
    )
}

/// Change a linear value and its standard deviation into log10 and dex (first order).
///
/// # Errors
/// `Error::OutOfRange` when `value` is not finite and above 0; `BadStdDev` when `std_dev` is negative,
/// infinite or NaN.
///
/// ```
/// use ricemath_geotech::uncertain::log10_from_linear;
/// let m = log10_from_linear(100.0, 0.0).unwrap();
/// assert!((m.value() - 2.0).abs() < 1e-12);
/// ```
pub fn log10_from_linear(value: f64, std_dev: f64) -> Result<Measured<f64>, UncertainError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(Error::OutOfRange { argument: "value" }.into());
    }
    let dex = libm::log10(value);
    let s = std_dev / (value * core::f64::consts::LN_10);
    Measured::new(dex, s)
}

/// Symmetric, unit diagonal, positive semidefinite (Cholesky with a tolerance).
pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let fail = |reason| UncertainError::BadCorrelation { reason };
    let tol = 1.0 / 1e9; // exact-ok: tolerance of a matrix test
    for (i, row) in r.iter().enumerate() {
        let diagonal = row
            .get(i)
            .ok_or_else(|| fail("has a diagonal other than 1"))?;
        if (diagonal - 1.0)
            .abs()
            .partial_cmp(&tol)
            .is_none_or(core::cmp::Ordering::is_gt)
        {
            return Err(fail("has a diagonal other than 1"));
        }
        for (&entry, other) in row.iter().zip(r).take(i) {
            let transpose = other.get(i).ok_or_else(|| fail("is not symmetric"))?;
            if (entry - transpose)
                .abs()
                .partial_cmp(&tol)
                .is_none_or(core::cmp::Ordering::is_gt)
            {
                return Err(fail("is not symmetric"));
            }
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for (j, row) in r.iter().enumerate() {
        let (prior, rest) = l.split_at_mut(j);
        let (diagonal, following) = rest
            .split_first_mut()
            .ok_or_else(|| fail("is not positive semidefinite"))?;
        let mut d = *row
            .get(j)
            .ok_or_else(|| fail("has a diagonal other than 1"))?;
        for &entry in diagonal.iter().take(prior.len()) {
            d -= entry * entry;
        }
        if d < -tol {
            return Err(fail("is not positive semidefinite"));
        }
        if d <= tol {
            for (source, lower) in r.iter().skip(j + 1).zip(following) {
                let mut v = *source.get(j).ok_or_else(|| fail("is not symmetric"))?;
                for (&a, &b) in lower.iter().zip(diagonal.iter()).take(j) {
                    v -= a * b;
                }
                if v.abs()
                    .partial_cmp(&tol)
                    .is_none_or(core::cmp::Ordering::is_gt)
                {
                    return Err(fail("is not positive semidefinite"));
                }
            }
        } else {
            let p = libm::sqrt(d);
            *diagonal
                .get_mut(j)
                .ok_or_else(|| fail("is not positive semidefinite"))? = p;
            for (source, lower) in r.iter().skip(j + 1).zip(following) {
                let mut v = *source.get(j).ok_or_else(|| fail("is not symmetric"))?;
                for (&a, &b) in lower.iter().zip(diagonal.iter()).take(j) {
                    v -= a * b;
                }
                *lower
                    .get_mut(j)
                    .ok_or_else(|| fail("is not positive semidefinite"))? = v / p;
            }
        }
    }
    Ok(())
}

/// Sum in the original row-major order, preserving finite results and rescaling only after overflow.
pub(crate) fn variance<const N: usize>(
    gradient: &[f64],
    std_devs: &[f64],
    correlation: Option<&[[f64; N]; N]>,
) -> f64 {
    let matrix = correlation
        .copied()
        .unwrap_or_else(|| core::array::from_fn(|i| core::array::from_fn(|j| f64::from(i == j))));
    let mut var = 0.0;
    let mut scale: f64 = 0.0;
    for ((&gi, &si), row) in gradient.iter().zip(std_devs).zip(matrix) {
        for ((&gj, &sj), r) in gradient.iter().zip(std_devs).zip(row) {
            if si == 0.0 || sj == 0.0 || r == 0.0 {
                continue;
            }
            var += gi * gj * si * sj * r;
            scale = scale.max((gi * si).abs()).max((gj * sj).abs());
        }
    }
    if var.is_finite() {
        return var;
    }
    if !scale.is_finite() {
        return f64::INFINITY;
    }
    let mut scaled = 0.0;
    for ((&gi, &si), row) in gradient.iter().zip(std_devs).zip(matrix) {
        for ((&gj, &sj), r) in gradient.iter().zip(std_devs).zip(row) {
            if si == 0.0 || sj == 0.0 || r == 0.0 {
                continue;
            }
            scaled += (gi * si / scale) * (gj * sj / scale) * r;
        }
    }
    scale * libm::sqrt(scaled.max(0.0))
}

/// Standard deviation from correlated inputs, retaining a finite result after variance overflow.
pub(crate) fn standard_deviation<const N: usize>(
    gradient: &[f64],
    std_devs: &[f64],
    correlation: Option<&[[f64; N]; N]>,
) -> f64 {
    let var = variance(gradient, std_devs, correlation);
    if var.is_finite() {
        return libm::sqrt(var.max(0.0));
    }
    let matrix = correlation
        .copied()
        .unwrap_or_else(|| core::array::from_fn(|i| core::array::from_fn(|j| f64::from(i == j))));
    let mut scale: f64 = 0.0;
    for ((&g, &s), _) in gradient.iter().zip(std_devs).zip(matrix) {
        scale = scale.max((g * s).abs());
    }
    if !scale.is_finite() {
        return f64::INFINITY;
    }
    let mut scaled = 0.0;
    for ((&gi, &si), row) in gradient.iter().zip(std_devs).zip(matrix) {
        for ((&gj, &sj), r) in gradient.iter().zip(std_devs).zip(row) {
            if si == 0.0 || sj == 0.0 || r == 0.0 {
                continue;
            }
            scaled += (gi * si / scale) * (gj * sj / scale) * r;
        }
    }
    scale * libm::sqrt(scaled.max(0.0))
}

#[cfg(test)]
mod overflow_tests {
    use super::standard_deviation;

    #[test]
    fn zero_deviation_skips_overflowing_gradient_products() {
        assert_eq!(
            standard_deviation::<2>(&[1e200, 1.0], &[0.0, 1.0], None),
            1.0
        );
    }

    #[test]
    fn negative_correlation_cancels_large_terms_after_scaling() {
        let correlation = [[1.0, -0.5], [-0.5, 1.0]];
        assert_eq!(
            standard_deviation(&[1e200, 1e200], &[1.0, 1.0], Some(&correlation)),
            1e200
        );
    }

    #[test]
    fn ordinary_variance_keeps_its_result() {
        assert_eq!(
            standard_deviation::<2>(&[3.0, 4.0], &[0.1, 0.2], None),
            0.854_400_374_531_753_2
        );
    }
}
