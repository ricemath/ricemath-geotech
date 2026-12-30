//! Formulas for soil mechanics: bearing capacity, earth pressure, settlement, slopes and piles with uncertainty.
//!
//! This library holds the short formulas of soil mechanics: phase relations, effective stress, seepage,
//! bearing capacity, earth pressure, retaining walls, stress under loads, consolidation, settlement,
//! slopes, piles and a first liquefaction check.
//!
//! Three rules make it different from code that is written again for each paper:
//!
//! 1. A function holds only the form of a formula. Each number that a paper measured, fitted or chose is a
//!    setting with a citation, and the caller can change it.
//! 2. Each number is measured (a value and a standard deviation) or exact, and each result can carry its
//!    standard deviation.
//! 3. The library is `no_std`, does not allocate memory and has one dependency (`libm`).
//!
//! For a system without the standard library, use this dependency in `Cargo.toml`:
//!
//! ```toml
//! ricemath-geotech = { version = "0.1.0", default-features = false }
//! ```
//!
//! The default `std` feature adds `std::error::Error` implementations for the error types. The optional `simd`
//! feature enables SIMD kernels for batch calls.
//!
//! Status: in development. This version has the modules `soil`, `bearing`, `wall`, `settlement`, `slope`, `pile` and `liquefaction`.
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

pub mod batch;
pub mod bearing;
pub mod config;
pub mod error;
pub mod exact;
pub mod liquefaction;
mod numeric_slope;
pub mod pile;
pub mod settings;
pub mod settlement;
pub mod slope;
pub mod soil;
pub mod uncertain;
pub mod wall;

pub use error::Error;

// All transcendental mathematics of this library goes through `libm`.
use libm as _;
