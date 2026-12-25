//! Batch calls: one slice for each input, results in a slice of the caller.
//!
//! The result for an element has the same bits as the plain function for that element. An element with
//! an invalid input gets NaN; the call returns the first such index with the error of the plain
//! function. The calls work in chunks of at most 64 elements and allocate no memory.
//!
//! ```
//! use ricemath_geotech::batch::darcy_velocity_batch;
//! let mut out = [0.0; 2];
//! let bad = darcy_velocity_batch(&[1e-5, 2e-5], &[0.5, 0.25], &mut out).unwrap();
//! assert!(bad.is_none());
//! assert_eq!(out, [5e-6, 5e-6]);
//! ```

mod kernel;

use crate::Error;
use crate::settings::Settings;
use crate::soil;
use core::fmt;

/// The error of a batch call: the slices do not have the same length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input slice has another length than the result slice.
    LengthMismatch {
        /// The name of the input.
        argument: &'static str,
        /// The length of the result slice.
        expected: usize,
        /// The length of the input slice.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                argument,
                expected,
                found,
            } => write!(f, "input `{argument}` has length {found}, expected {expected}"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for BatchError {}

/// The first element of a batch call with an invalid input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementError {
    /// The index of the element.
    pub index: usize,
    /// The error of the plain function for that element.
    pub error: Error,
}

/// The result of a batch call: the first invalid element, or `None`.
pub type BatchResult = Result<Option<ElementError>, BatchError>;

/// The name of the kernel that the batch calls use: `"scalar"`.
///
/// ```
/// assert_eq!(ricemath_geotech::batch::batch_kernel(), "scalar");
/// ```
#[must_use]
pub fn batch_kernel() -> &'static str {
    kernel::NAME
}

fn check(argument: &'static str, input: &[f64], out: &[f64]) -> Result<(), BatchError> {
    if input.len() == out.len() {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch {
            argument,
            expected: out.len(),
            found: input.len(),
        })
    }
}

fn merge(first: &mut Option<ElementError>, found: kernel::First, base: usize) {
    if first.is_none() {
        if let Some((i, error)) = found {
            *first = Some(ElementError {
                index: base + i,
                error,
            });
        }
    }
}

macro_rules! batch1 {
    ($(#[$m:meta])* $name:ident, $plain:path, $a:ident) => {
        $(#[$m])*
        ///
        /// # Errors
        /// `BatchError::LengthMismatch` when an input slice and the result slice differ in length.
        /// An element with an invalid input gets NaN; the `Ok` value holds the first such index and
        /// the error of the plain function.
        pub fn $name($a: &[f64], out: &mut [f64]) -> BatchResult {
            check(stringify!($a), $a, out)?;
            let mut first = None;
            let mut base = 0;
            for (o, a) in out.chunks_mut(kernel::CHUNK).zip($a.chunks(kernel::CHUNK)) {
                merge(&mut first, kernel::chunk1(a, o, $plain), base);
                base += o.len();
            }
            Ok(first)
        }
    };
}

macro_rules! batch2 {
    ($(#[$m:meta])* $name:ident, $plain:path, $a:ident, $b:ident) => {
        $(#[$m])*
        ///
        /// # Errors
        /// `BatchError::LengthMismatch` when an input slice and the result slice differ in length.
        /// An element with an invalid input gets NaN; the `Ok` value holds the first such index and
        /// the error of the plain function.
        pub fn $name($a: &[f64], $b: &[f64], out: &mut [f64]) -> BatchResult {
            check(stringify!($a), $a, out)?;
            check(stringify!($b), $b, out)?;
            let mut first = None;
            let mut base = 0;
            for ((o, a), b) in out
                .chunks_mut(kernel::CHUNK)
                .zip($a.chunks(kernel::CHUNK))
                .zip($b.chunks(kernel::CHUNK))
            {
                merge(&mut first, kernel::chunk2(a, b, o, $plain), base);
                base += o.len();
            }
            Ok(first)
        }
    };
}

macro_rules! batch2s {
    ($(#[$m:meta])* $name:ident, $plain:path, $a:ident, $b:ident) => {
        $(#[$m])*
        ///
        /// # Errors
        /// `BatchError::LengthMismatch` when an input slice and the result slice differ in length.
        /// An element with an invalid input, or settings with a unit weight of water that is not above
        /// 0, gets NaN; the `Ok` value holds the first such index and the error of the plain function.
        pub fn $name(settings: &Settings, $a: &[f64], $b: &[f64], out: &mut [f64]) -> BatchResult {
            check(stringify!($a), $a, out)?;
            check(stringify!($b), $b, out)?;
            let mut first = None;
            let mut base = 0;
            for ((o, a), b) in out
                .chunks_mut(kernel::CHUNK)
                .zip($a.chunks(kernel::CHUNK))
                .zip($b.chunks(kernel::CHUNK))
            {
                merge(&mut first, kernel::chunk2(a, b, o, |x, y| $plain(settings, x, y)), base);
                base += o.len();
            }
            Ok(first)
        }
    };
}

macro_rules! batch3 {
    ($(#[$m:meta])* $name:ident, $plain:path, $a:ident, $b:ident, $c:ident) => {
        $(#[$m])*
        ///
        /// # Errors
        /// `BatchError::LengthMismatch` when an input slice and the result slice differ in length.
        /// An element with an invalid input gets NaN; the `Ok` value holds the first such index and
        /// the error of the plain function.
        pub fn $name($a: &[f64], $b: &[f64], $c: &[f64], out: &mut [f64]) -> BatchResult {
            check(stringify!($a), $a, out)?;
            check(stringify!($b), $b, out)?;
            check(stringify!($c), $c, out)?;
            let mut first = None;
            let mut base = 0;
            for (((o, a), b), c) in out
                .chunks_mut(kernel::CHUNK)
                .zip($a.chunks(kernel::CHUNK))
                .zip($b.chunks(kernel::CHUNK))
                .zip($c.chunks(kernel::CHUNK))
            {
                merge(&mut first, kernel::chunk3(a, b, c, o, $plain), base);
                base += o.len();
            }
            Ok(first)
        }
    };
}

batch1! {
    /// Void ratio from the porosity, for each element: `soil::void_ratio_from_porosity`.
    ///
    /// ```
    /// use ricemath_geotech::batch::void_ratio_from_porosity_batch;
    /// let mut out = [0.0; 2];
    /// void_ratio_from_porosity_batch(&[0.5, 0.2], &mut out).unwrap();
    /// assert_eq!(out[0], 1.0);
    /// ```
    void_ratio_from_porosity_batch, soil::void_ratio_from_porosity, porosity
}

batch2! {
    /// Effective vertical stress, for each element: `soil::effective_vertical_stress`.
    ///
    /// ```
    /// use ricemath_geotech::batch::effective_vertical_stress_batch;
    /// let mut out = [0.0; 1];
    /// effective_vertical_stress_batch(&[100e3], &[30e3], &mut out).unwrap();
    /// assert_eq!(out[0], 70e3);
    /// ```
    effective_vertical_stress_batch, soil::effective_vertical_stress, total_stress, pore_pressure
}

batch2! {
    /// Darcy velocity, for each element: `soil::darcy_velocity`.
    ///
    /// ```
    /// use ricemath_geotech::batch::darcy_velocity_batch;
    /// let mut out = [0.0; 1];
    /// darcy_velocity_batch(&[1e-5], &[0.5], &mut out).unwrap();
    /// assert_eq!(out[0], 5e-6);
    /// ```
    darcy_velocity_batch, soil::darcy_velocity, permeability, gradient
}

batch2! {
    /// Critical hydraulic gradient, for each element: `soil::critical_hydraulic_gradient`.
    ///
    /// ```
    /// use ricemath_geotech::batch::critical_hydraulic_gradient_batch;
    /// let mut out = [0.0; 1];
    /// critical_hydraulic_gradient_batch(&[2.7], &[0.6], &mut out).unwrap();
    /// assert_eq!(out[0], 1.0625);
    /// ```
    critical_hydraulic_gradient_batch, soil::critical_hydraulic_gradient, specific_gravity, void_ratio
}

batch2s! {
    /// Dry unit weight, for each element: `soil::unit_weight_dry_with`.
    ///
    /// ```
    /// use ricemath_geotech::batch::unit_weight_dry_batch;
    /// use ricemath_geotech::settings::Settings;
    /// let mut out = [0.0; 1];
    /// unit_weight_dry_batch(&Settings::DEFAULT, &[2.7], &[0.6], &mut out).unwrap();
    /// assert!((out[0] - 16548.721875).abs() < 1e-6);
    /// ```
    unit_weight_dry_batch, soil::unit_weight_dry_with, specific_gravity, void_ratio
}

batch2s! {
    /// Saturated unit weight, for each element: `soil::unit_weight_saturated_with`.
    ///
    /// ```
    /// use ricemath_geotech::batch::unit_weight_saturated_batch;
    /// use ricemath_geotech::settings::Settings;
    /// let mut out = [0.0; 1];
    /// unit_weight_saturated_batch(&Settings::DEFAULT, &[2.7], &[0.6], &mut out).unwrap();
    /// assert!((out[0] - 20226.215625).abs() < 1e-6);
    /// ```
    unit_weight_saturated_batch, soil::unit_weight_saturated_with, specific_gravity, void_ratio
}

batch3! {
    /// Mohr-Coulomb shear strength, for each element: `soil::mohr_coulomb_shear_strength`.
    ///
    /// ```
    /// use ricemath_geotech::batch::mohr_coulomb_shear_strength_batch;
    /// let mut out = [0.0; 1];
    /// mohr_coulomb_shear_strength_batch(&[10e3], &[100e3], &[0.5], &mut out).unwrap();
    /// assert!(out[0] > 10e3);
    /// ```
    mohr_coulomb_shear_strength_batch, soil::mohr_coulomb_shear_strength, cohesion, effective_stress, friction_angle
}
