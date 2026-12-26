//! The error type of the library.

use core::fmt;

/// The error of a plain function.
///
/// Each variant names the argument that caused it.
///
/// ```
/// use ricemath_geotech::Error;
/// let e = Error::OutOfRange { argument: "depth" };
/// assert_eq!(e.to_string(), "argument `depth` is outside its range");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is outside the range where the formula is defined.
    OutOfRange {
        /// The name of the argument.
        argument: &'static str,
    },
    /// A result is not finite (infinite or NaN).
    NotFinite {
        /// The name of the argument or result.
        argument: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange { argument } => {
                write!(f, "argument `{argument}` is outside its range")
            }
            Self::NotFinite { argument } => write!(f, "result for `{argument}` is not finite"),
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for Error {}
