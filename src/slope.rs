//! Slope stability: the infinite slope, with or without water.
//!
//! Units are SI: lengths in m, unit weights in N/m^3, stresses in Pa. Angles are in radians. The forms `_u`
//! and `_propagate` give exact derivatives (forward-mode differentiation of the formula). No function of
//! this module uses a setting, so there are no `_with` forms.

#![allow(
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::too_many_arguments,
    clippy::needless_range_loop,
    clippy::doc_markdown,
    clippy::suboptimal_flops,
    clippy::neg_cmp_op_on_partial_ord,
    dead_code
)]

use crate::error::Error;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};
use core::f64::consts::FRAC_PI_2;
use core::ops::{Add, Div, Mul, Neg, Sub};

// ---------------------------------------------------------------------------------------------------------
// Forward-mode differentiation: a value and its exact partial derivatives.

#[derive(Clone, Copy)]
struct D<const N: usize> {
    v: f64,
    d: [f64; N],
}

impl<const N: usize> D<N> {
    fn c(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }
    fn var(v: f64, i: usize) -> Self {
        let mut d = [0.0; N];
        d[i] = 1.0;
        Self { v, d }
    }
    fn map(self, f: f64, df: f64) -> Self {
        let mut d = self.d;
        for x in &mut d {
            *x *= df;
        }
        Self { v: f, d }
    }
    fn sin(self) -> Self {
        self.map(libm::sin(self.v), libm::cos(self.v))
    }
    fn cos(self) -> Self {
        self.map(libm::cos(self.v), -libm::sin(self.v))
    }
    fn sqrt(self) -> Self {
        let s = libm::sqrt(self.v);
        self.map(s, 1.0 / (2.0 * s))
    }
    fn atan(self) -> Self {
        self.map(libm::atan(self.v), 1.0 / (1.0 + self.v * self.v))
    }
    fn abs(self) -> Self {
        if self.v < 0.0 { -self } else { self }
    }
    /// `self` to the power `p` (a measured exponent), for `self` above 0.
    fn pow(self, p: Self) -> Self {
        let value = libm::pow(self.v, p.v);
        let dx = p.v * libm::pow(self.v, p.v - 1.0);
        let dp = value * libm::log(self.v);
        let mut d = [0.0; N];
        for i in 0..N {
            d[i] = dx * self.d[i] + dp * p.d[i];
        }
        Self { v: value, d }
    }
}

impl<const N: usize> Add for D<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let mut d = self.d;
        for i in 0..N {
            d[i] += o.d[i];
        }
        Self { v: self.v + o.v, d }
    }
}
impl<const N: usize> Sub for D<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        let mut d = self.d;
        for i in 0..N {
            d[i] -= o.d[i];
        }
        Self { v: self.v - o.v, d }
    }
}
impl<const N: usize> Neg for D<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::c(0.0) - self
    }
}
impl<const N: usize> Mul for D<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let mut d = [0.0; N];
        for i in 0..N {
            d[i] = self.d[i] * o.v + self.v * o.d[i];
        }
        Self { v: self.v * o.v, d }
    }
}
impl<const N: usize> Div for D<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let mut d = [0.0; N];
        for i in 0..N {
            d[i] = (self.d[i] * o.v - self.v * o.d[i]) / (o.v * o.v);
        }
        Self { v: self.v / o.v, d }
    }
}
impl<const N: usize> Mul<f64> for D<N> {
    type Output = Self;
    fn mul(self, o: f64) -> Self {
        self * Self::c(o)
    }
}
impl<const N: usize> Add<f64> for D<N> {
    type Output = Self;
    fn add(self, o: f64) -> Self {
        self + Self::c(o)
    }
}
impl<const N: usize> Sub<f64> for D<N> {
    type Output = Self;
    fn sub(self, o: f64) -> Self {
        self - Self::c(o)
    }
}
impl<const N: usize> Div<f64> for D<N> {
    type Output = Self;
    fn div(self, o: f64) -> Self {
        self / Self::c(o)
    }
}

fn bad(argument: &'static str) -> Error {
    Error::OutOfRange { argument }
}

/// A finite argument in the closed range.
fn within(x: f64, lo: f64, hi: f64, argument: &'static str) -> Result<(), Error> {
    if x.is_finite() && x >= lo && x <= hi {
        Ok(())
    } else {
        Err(bad(argument))
    }
}

fn positive(x: f64, argument: &'static str) -> Result<(), Error> {
    if x.is_finite() && x > 0.0 {
        Ok(())
    } else {
        Err(bad(argument))
    }
}

fn nonneg(x: f64, argument: &'static str) -> Result<(), Error> {
    if x.is_finite() && x >= 0.0 {
        Ok(())
    } else {
        Err(bad(argument))
    }
}

fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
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

fn value_of<const N: usize>(
    values: &[f64; N],
    eval: impl Fn(&[D<N>; N]) -> Result<D<N>, Error>,
) -> Result<f64, Error> {
    let mut x = [D::<N>::c(0.0); N];
    for i in 0..N {
        x[i] = D::var(values[i], i);
    }
    let r = eval(&x)?;
    if r.v.is_finite() {
        Ok(r.v)
    } else {
        Err(Error::NotFinite { argument: "result" })
    }
}

fn propagate<const N: usize>(
    values: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    names: &[&'static str; N],
    limits: &[(f64, f64); N],
    eval: impl Fn(&[D<N>; N]) -> Result<D<N>, Error>,
) -> Result<Propagated<f64, N>, UncertainError> {
    for (sd, name) in std_devs.iter().zip(names) {
        if !(sd.is_finite() && *sd >= 0.0) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let mut x = [D::<N>::c(0.0); N];
    for i in 0..N {
        x[i] = D::var(values[i], i);
    }
    let r = eval(&x)?;
    if !r.v.is_finite() {
        return Err(Error::NotFinite { argument: "result" }.into());
    }
    if !r.d.iter().all(|g| g.is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the derivative is not finite at this point",
        }));
    }
    let mut var = 0.0;
    for i in 0..N {
        for j in 0..N {
            let c = match correlation {
                Some(c) => c[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            var += r.d[i] * r.d[j] * std_devs[i] * std_devs[j] * c;
        }
    }
    let std_dev = libm::sqrt(var.max(0.0));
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
            value: r.v,
            std_dev,
            warning,
        },
        gradient: r.d,
    })
}

const ANY: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);
const POS: (f64, f64) = (0.0, f64::INFINITY);
const ANGLE: (f64, f64) = (0.0, FRAC_PI_2);
const UNIT: (f64, f64) = (0.0, 1.0);

/// The plain call and the forms `_u` and `_propagate` of a function with a fixed list of inputs.
macro_rules! forms {
    ($plain:item, $u:ident, $prop:ident, $eval:ident, $n:literal,
     [$($a:ident : $lim:expr),+]) => {
        $plain

        /// The same with a standard deviation for each input.
        ///
        /// # Errors
        /// As the plain call, and `BadStdDev` for a negative or non-finite standard deviation. A point
        /// where a derivative is not finite gives `Unavailable`.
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
            propagate(values, std_devs, correlation, &[$(stringify!($a)),+], &[$($lim),+], $eval)
        }
    };
}

// ---------------------------------------------------------------------------------------------------------
// Infinite slope

fn eval_infinite(x: &[D<5>; 5]) -> Result<D<5>, Error> {
    // beta, h, gamma, c, phi
    within(x[0].v, 0.0, FRAC_PI_2, "beta")?;
    if !(x[0].v > 0.0 && x[0].v < FRAC_PI_2) {
        return Err(bad("beta"));
    }
    positive(x[1].v, "h")?;
    positive(x[2].v, "gamma")?;
    nonneg(x[3].v, "c")?;
    within(x[4].v, 0.0, FRAC_PI_2, "phi")?;
    let tb = x[0].sin() / x[0].cos();
    let tp = x[4].sin() / x[4].cos();
    let cb = x[0].cos();
    Ok(x[3] / (x[2] * x[1] * cb * cb * tb) + tp / tb)
}

forms! {
    /// Safety factor of an infinite slope without water: `F = c/(gamma H cos^2 b tan b) + tan(phi)/tan b`.
    ///
    /// `h` is the depth of the slip plane measured vertically.
    ///
    /// Units: `beta`, `phi` in rad; `h` in m; `gamma` in N/m^3; `c` in Pa.
    /// Range: `0 < beta < pi/2`, `0 <= phi < pi/2`, `h > 0`, `gamma > 0`, `c >= 0`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::slope::infinite_slope_safety;
    /// let f = infinite_slope_safety(20.0_f64.to_radians(), 5.0, 18e3, 5e3, 30.0_f64.to_radians()).unwrap();
    /// assert!((f - 1.7591150307).abs() < 1e-9);
    /// ```
    pub fn infinite_slope_safety(beta: f64, h: f64, gamma: f64, c: f64, phi: f64) -> Result<f64, Error> {
        value_of(&[beta, h, gamma, c, phi], eval_infinite)
    },
    infinite_slope_safety_u, infinite_slope_safety_propagate, eval_infinite, 5,
    [beta: ANGLE, h: POS, gamma: POS, c: POS, phi: ANGLE]
}

fn eval_infinite_water(x: &[D<8>; 8]) -> Result<D<8>, Error> {
    // beta, h, gamma (above the water table), gamma_sat, gamma_w, c, phi, m
    within(x[0].v, 0.0, FRAC_PI_2, "beta")?;
    if !(x[0].v > 0.0 && x[0].v < FRAC_PI_2) {
        return Err(bad("beta"));
    }
    positive(x[1].v, "h")?;
    positive(x[2].v, "gamma")?;
    positive(x[3].v, "gamma_sat")?;
    positive(x[4].v, "gamma_w")?;
    nonneg(x[5].v, "c")?;
    within(x[6].v, 0.0, FRAC_PI_2, "phi")?;
    within(x[7].v, 0.0, 1.0, "m")?;
    let sb = x[0].sin();
    let cb = x[0].cos();
    let m = x[7];
    // Total normal stress and shear stress on the plane; pore pressure of the water m H above the plane.
    let weight = x[2] * (-m + 1.0) + x[3] * m; // mean unit weight over the depth H
    let sigma = weight * x[1] * cb * cb;
    let u = x[4] * m * x[1] * cb * cb;
    let tau = weight * x[1] * sb * cb;
    let tp = x[6].sin() / x[6].cos();
    Ok((x[5] + (sigma - u) * tp) / tau)
}

forms! {
    /// Safety factor of an infinite slope with a water table at the part `m` of the depth `h` above the
    /// slip plane, with seepage parallel to the slope.
    ///
    /// `F = (c + (sigma - u) tan(phi)) / tau` with `sigma = g_m H cos^2 b`, `u = gamma_w m H cos^2 b`,
    /// `tau = g_m H sin b cos b` and `g_m = gamma (1 - m) + gamma_sat m`. For `m = 0` it equals the dry
    /// case of [`infinite_slope_safety`]; for `m = 1` it is `c/(gamma_sat H cos^2 b tan b) +
    /// (gamma'/gamma_sat) tan(phi)/tan b` with `gamma' = gamma_sat - gamma_w`.
    ///
    /// Units: as [`infinite_slope_safety`]; `gamma_sat`, `gamma_w` in N/m^3; `m` is dimensionless.
    /// Range: those of the dry case, and `0 <= m <= 1`, `gamma_sat > 0`, `gamma_w > 0`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::slope::infinite_slope_safety_water;
    /// let b = 20.0_f64.to_radians();
    /// let p = 30.0_f64.to_radians();
    /// let f = infinite_slope_safety_water(b, 5.0, 18e3, 20e3, 9810.0, 0.0, p, 1.0).unwrap();
    /// assert!((f - (10190.0 / 20e3) * p.tan() / b.tan()).abs() < 1e-12);
    /// ```
    pub fn infinite_slope_safety_water(beta: f64, h: f64, gamma: f64, gamma_sat: f64, gamma_w: f64, c: f64, phi: f64, m: f64) -> Result<f64, Error> {
        value_of(&[beta, h, gamma, gamma_sat, gamma_w, c, phi, m], eval_infinite_water)
    },
    infinite_slope_safety_water_u, infinite_slope_safety_water_propagate, eval_infinite_water, 8,
    [beta: ANGLE, h: POS, gamma: POS, gamma_sat: POS, gamma_w: POS, c: POS, phi: ANGLE, m: UNIT]
}
