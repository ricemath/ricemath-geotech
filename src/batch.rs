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
            } => write!(
                f,
                "input `{argument}` has length {found}, expected {expected}"
            ),
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for BatchError {}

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

/// Void ratio from the porosity, for each element: `soil::void_ratio_from_porosity`.
///
/// ```
/// use ricemath_geotech::batch::void_ratio_from_porosity_batch;
/// let mut out = [0.0; 2];
/// void_ratio_from_porosity_batch(&[0.5, 0.2], &mut out).unwrap();
/// assert_eq!(out[0], 1.0);
/// ```
///
/// # Errors
/// `BatchError::LengthMismatch` when an input slice and the result slice differ in length.
/// An element with an invalid input gets NaN; the `Ok` value holds the first such index and
/// the error of the plain function.
pub fn void_ratio_from_porosity_batch(porosity: &[f64], out: &mut [f64]) -> BatchResult {
    check("porosity", porosity, out)?;
    let mut first = None;
    let mut base = 0;
    for (o, c0) in out
        .chunks_mut(kernel::CHUNK)
        .zip(porosity.chunks(kernel::CHUNK))
    {
        merge(
            &mut first,
            kernel::chunk1(c0, o, soil::void_ratio_from_porosity),
            base,
        );
        base += o.len();
    }
    Ok(first)
}

/// Effective vertical stress, for each element: `soil::effective_vertical_stress`.
///
/// ```
/// use ricemath_geotech::batch::effective_vertical_stress_batch;
/// let mut out = [0.0; 1];
/// effective_vertical_stress_batch(&[100e3], &[30e3], &mut out).unwrap();
/// assert_eq!(out[0], 70e3);
/// ```
///
/// # Errors
/// `BatchError::LengthMismatch` when an input slice and the result slice differ in length.
/// An element with an invalid input gets NaN; the `Ok` value holds the first such index and
/// the error of the plain function.
pub fn effective_vertical_stress_batch(
    total_stress: &[f64],
    pore_pressure: &[f64],
    out: &mut [f64],
) -> BatchResult {
    check("total_stress", total_stress, out)?;
    check("pore_pressure", pore_pressure, out)?;
    let mut first = None;
    let mut base = 0;
    for ((o, c0), c1) in out
        .chunks_mut(kernel::CHUNK)
        .zip(total_stress.chunks(kernel::CHUNK))
        .zip(pore_pressure.chunks(kernel::CHUNK))
    {
        merge(
            &mut first,
            kernel::chunk2(c0, c1, o, soil::effective_vertical_stress),
            base,
        );
        base += o.len();
    }
    Ok(first)
}

/// Darcy velocity, for each element: `soil::darcy_velocity`.
///
/// ```
/// use ricemath_geotech::batch::darcy_velocity_batch;
/// let mut out = [0.0; 1];
/// darcy_velocity_batch(&[1e-5], &[0.5], &mut out).unwrap();
/// assert_eq!(out[0], 5e-6);
/// ```
///
/// # Errors
/// `BatchError::LengthMismatch` when an input slice and the result slice differ in length.
/// An element with an invalid input gets NaN; the `Ok` value holds the first such index and
/// the error of the plain function.
pub fn darcy_velocity_batch(
    permeability: &[f64],
    gradient: &[f64],
    out: &mut [f64],
) -> BatchResult {
    check("permeability", permeability, out)?;
    check("gradient", gradient, out)?;
    let mut first = None;
    let mut base = 0;
    for ((o, c0), c1) in out
        .chunks_mut(kernel::CHUNK)
        .zip(permeability.chunks(kernel::CHUNK))
        .zip(gradient.chunks(kernel::CHUNK))
    {
        merge(
            &mut first,
            kernel::chunk2(c0, c1, o, soil::darcy_velocity),
            base,
        );
        base += o.len();
    }
    Ok(first)
}

/// Critical hydraulic gradient, for each element: `soil::critical_hydraulic_gradient`.
///
/// ```
/// use ricemath_geotech::batch::critical_hydraulic_gradient_batch;
/// let mut out = [0.0; 1];
/// critical_hydraulic_gradient_batch(&[2.7], &[0.6], &mut out).unwrap();
/// assert_eq!(out[0], 1.0625);
/// ```
///
/// # Errors
/// `BatchError::LengthMismatch` when an input slice and the result slice differ in length.
/// An element with an invalid input gets NaN; the `Ok` value holds the first such index and
/// the error of the plain function.
pub fn critical_hydraulic_gradient_batch(
    specific_gravity: &[f64],
    void_ratio: &[f64],
    out: &mut [f64],
) -> BatchResult {
    check("specific_gravity", specific_gravity, out)?;
    check("void_ratio", void_ratio, out)?;
    let mut first = None;
    let mut base = 0;
    for ((o, c0), c1) in out
        .chunks_mut(kernel::CHUNK)
        .zip(specific_gravity.chunks(kernel::CHUNK))
        .zip(void_ratio.chunks(kernel::CHUNK))
    {
        merge(
            &mut first,
            kernel::chunk2(c0, c1, o, soil::critical_hydraulic_gradient),
            base,
        );
        base += o.len();
    }
    Ok(first)
}

/// Dry unit weight, for each element: `soil::unit_weight_dry_with`.
///
/// ```
/// use ricemath_geotech::batch::unit_weight_dry_batch;
/// use ricemath_geotech::settings::Settings;
/// let mut out = [0.0; 1];
/// unit_weight_dry_batch(&Settings::DEFAULT, &[2.7], &[0.6], &mut out).unwrap();
/// assert!((out[0] - 16548.721875).abs() < 1e-6);
/// ```
///
/// # Errors
/// `BatchError::LengthMismatch` when an input slice and the result slice differ in length.
/// An element with an invalid input gets NaN; the `Ok` value holds the first such index and
/// the error of the plain function.
pub fn unit_weight_dry_batch(
    settings: &Settings,
    specific_gravity: &[f64],
    void_ratio: &[f64],
    out: &mut [f64],
) -> BatchResult {
    check("specific_gravity", specific_gravity, out)?;
    check("void_ratio", void_ratio, out)?;
    let mut first = None;
    let mut base = 0;
    for ((o, c0), c1) in out
        .chunks_mut(kernel::CHUNK)
        .zip(specific_gravity.chunks(kernel::CHUNK))
        .zip(void_ratio.chunks(kernel::CHUNK))
    {
        merge(
            &mut first,
            kernel::chunk2(c0, c1, o, |x, y| soil::unit_weight_dry_with(settings, x, y)),
            base,
        );
        base += o.len();
    }
    Ok(first)
}

/// Saturated unit weight, for each element: `soil::unit_weight_saturated_with`.
///
/// ```
/// use ricemath_geotech::batch::unit_weight_saturated_batch;
/// use ricemath_geotech::settings::Settings;
/// let mut out = [0.0; 1];
/// unit_weight_saturated_batch(&Settings::DEFAULT, &[2.7], &[0.6], &mut out).unwrap();
/// assert!((out[0] - 20226.215625).abs() < 1e-6);
/// ```
///
/// # Errors
/// `BatchError::LengthMismatch` when an input slice and the result slice differ in length.
/// An element with an invalid input gets NaN; the `Ok` value holds the first such index and
/// the error of the plain function.
pub fn unit_weight_saturated_batch(
    settings: &Settings,
    specific_gravity: &[f64],
    void_ratio: &[f64],
    out: &mut [f64],
) -> BatchResult {
    check("specific_gravity", specific_gravity, out)?;
    check("void_ratio", void_ratio, out)?;
    let mut first = None;
    let mut base = 0;
    for ((o, c0), c1) in out
        .chunks_mut(kernel::CHUNK)
        .zip(specific_gravity.chunks(kernel::CHUNK))
        .zip(void_ratio.chunks(kernel::CHUNK))
    {
        merge(
            &mut first,
            kernel::chunk2(c0, c1, o, |x, y| {
                soil::unit_weight_saturated_with(settings, x, y)
            }),
            base,
        );
        base += o.len();
    }
    Ok(first)
}

/// Mohr-Coulomb shear strength, for each element: `soil::mohr_coulomb_shear_strength`.
///
/// ```
/// use ricemath_geotech::batch::mohr_coulomb_shear_strength_batch;
/// let mut out = [0.0; 1];
/// mohr_coulomb_shear_strength_batch(&[10e3], &[100e3], &[0.5], &mut out).unwrap();
/// assert!(out[0] > 10e3);
/// ```
///
/// # Errors
/// `BatchError::LengthMismatch` when an input slice and the result slice differ in length.
/// An element with an invalid input gets NaN; the `Ok` value holds the first such index and
/// the error of the plain function.
pub fn mohr_coulomb_shear_strength_batch(
    cohesion: &[f64],
    effective_stress: &[f64],
    friction_angle: &[f64],
    out: &mut [f64],
) -> BatchResult {
    check("cohesion", cohesion, out)?;
    check("effective_stress", effective_stress, out)?;
    check("friction_angle", friction_angle, out)?;
    let mut first = None;
    let mut base = 0;
    for (((o, c0), c1), c2) in out
        .chunks_mut(kernel::CHUNK)
        .zip(cohesion.chunks(kernel::CHUNK))
        .zip(effective_stress.chunks(kernel::CHUNK))
        .zip(friction_angle.chunks(kernel::CHUNK))
    {
        merge(
            &mut first,
            kernel::chunk3(c0, c1, c2, o, soil::mohr_coulomb_shear_strength),
            base,
        );
        base += o.len();
    }
    Ok(first)
}
