//! Slope stability: the infinite slope, with or without water.
//!
//! Units are SI: lengths in m, unit weights in N/m^3, stresses in Pa. Angles are in radians. The forms `_u`
//! and `_propagate` give exact derivatives (forward-mode differentiation of the formula). No function of
//! this module uses a setting, so there are no `_with` forms.

#![expect(
    clippy::indexing_slicing,
    reason = "numeric code: the indices are bounded by the loop limits and the checked lengths"
)]
#![expect(
    clippy::many_single_char_names,
    clippy::too_many_arguments,
    clippy::needless_range_loop,
    clippy::cast_precision_loss,
    clippy::suboptimal_flops,
    clippy::neg_cmp_op_on_partial_ord,
    dead_code,
    reason = "kept from the earlier code: the lint fires and the result does not change"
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
pub(crate) struct D<const N: usize> {
    pub(crate) v: f64,
    pub(crate) d: [f64; N],
}

impl<const N: usize> D<N> {
    pub(crate) fn c(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }
    pub(crate) fn var(v: f64, i: usize) -> Self {
        let mut d = [0.0; N];
        d[i] = 1.0;
        Self { v, d }
    }
    pub(crate) fn map(self, f: f64, df: f64) -> Self {
        let mut d = self.d;
        for x in &mut d {
            *x *= df;
        }
        Self { v: f, d }
    }
    pub(crate) fn sin(self) -> Self {
        self.map(libm::sin(self.v), libm::cos(self.v))
    }
    pub(crate) fn cos(self) -> Self {
        self.map(libm::cos(self.v), -libm::sin(self.v))
    }
    pub(crate) fn sqrt(self) -> Self {
        let s = libm::sqrt(self.v);
        self.map(s, 1.0 / (2.0 * s))
    }
    pub(crate) fn atan(self) -> Self {
        self.map(libm::atan(self.v), 1.0 / (1.0 + self.v * self.v))
    }
    pub(crate) fn abs(self) -> Self {
        if self.v < 0.0 { -self } else { self }
    }
    /// `self` to the power `p` (a measured exponent), for `self` above 0.
    pub(crate) fn pow(self, p: Self) -> Self {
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

pub(crate) fn bad(argument: &'static str) -> Error {
    Error::OutOfRange { argument }
}

/// A finite argument in the closed range.
pub(crate) fn within(x: f64, lo: f64, hi: f64, argument: &'static str) -> Result<(), Error> {
    if x.is_finite() && x >= lo && x <= hi {
        Ok(())
    } else {
        Err(bad(argument))
    }
}

pub(crate) fn positive(x: f64, argument: &'static str) -> Result<(), Error> {
    if x.is_finite() && x > 0.0 {
        Ok(())
    } else {
        Err(bad(argument))
    }
}

pub(crate) fn nonneg(x: f64, argument: &'static str) -> Result<(), Error> {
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

pub(crate) fn value_of<const N: usize>(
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

pub(crate) fn propagate<const N: usize>(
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

pub(crate) const ANY: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);
pub(crate) const POS: (f64, f64) = (0.0, f64::INFINITY);
pub(crate) const ANGLE: (f64, f64) = (0.0, FRAC_PI_2);
pub(crate) const UNIT: (f64, f64) = (0.0, 1.0);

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

pub(crate) use forms;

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

// ---------------------------------------------------------------------------------------------------------
// Method of slices

/// One slice of a slip mass.
///
/// The same type holds the values, the standard deviations and the gradient of one slice. Units: `weight`
/// in N per m of slope length; `width` in m; `alpha` in rad (positive when the base falls in the direction of
/// the slide); `u` (pore pressure at the base) and `c` in Pa; `phi` in rad.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Slice {
    /// Weight of the slice per metre of slope length.
    pub weight: f64,
    /// Horizontal width of the slice.
    pub width: f64,
    /// Angle of the base to the horizontal.
    pub alpha: f64,
    /// Pore pressure at the base.
    pub u: f64,
    /// Cohesion at the base.
    pub c: f64,
    /// Friction angle at the base.
    pub phi: f64,
}

impl Slice {
    fn array(&self) -> [f64; 6] {
        [
            self.weight,
            self.width,
            self.alpha,
            self.u,
            self.c,
            self.phi,
        ]
    }
    fn set(&mut self, a: [f64; 6]) {
        self.weight = a[0];
        self.width = a[1];
        self.alpha = a[2];
        self.u = a[3];
        self.c = a[4];
        self.phi = a[5];
    }
}

/// The result of a Bishop iteration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BishopOutcome {
    /// The safety factor at the last iteration.
    pub factor: f64,
    /// The number of iterations that were done.
    pub iterations: u32,
    /// `true` when the change of the last step was within the tolerance.
    pub converged: bool,
    /// `true` when `m_a` is below 0.2 for a slice (the result is not reliable).
    pub low_m_a: bool,
}

const M_A_LIMIT: f64 = 0.2; // exact-ok: limit of the Bishop m_a warning (a limit of an algorithm)

fn check_slices(slices: &[Slice]) -> Result<(), Error> {
    if slices.is_empty() {
        return Err(bad("slices"));
    }
    let mut driving = 0.0;
    for s in slices {
        nonneg(s.weight, "weight")?;
        positive(s.width, "width")?;
        if !(s.alpha.is_finite() && s.alpha > -FRAC_PI_2 && s.alpha < FRAC_PI_2) {
            return Err(bad("alpha"));
        }
        nonneg(s.u, "u")?;
        nonneg(s.c, "c")?;
        within(s.phi, 0.0, FRAC_PI_2, "phi")?;
        if s.phi >= FRAC_PI_2 {
            return Err(bad("phi"));
        }
        driving += s.weight * libm::sin(s.alpha);
    }
    if driving > 0.0 {
        Ok(())
    } else {
        Err(bad("slices")) // no driving moment: the factor is not defined
    }
}

fn slice_vars(s: &Slice) -> [D<7>; 6] {
    let a = s.array();
    let mut x = [D::<7>::c(0.0); 6];
    for i in 0..6 {
        x[i] = D::var(a[i], i);
    }
    x
}

/// Resisting and driving terms of the ordinary method for one slice.
fn fellenius_terms(x: &[D<7>; 6]) -> (D<7>, D<7>) {
    // weight, width, alpha, u, c, phi
    let l = x[1] / x[2].cos();
    let tp = x[5].sin() / x[5].cos();
    let resist = x[4] * l + (x[0] * x[2].cos() - x[3] * l) * tp;
    (resist, x[0] * x[2].sin())
}

/// Resisting and driving terms of the simplified Bishop method for one slice, at the factor `f`.
fn bishop_terms(x: &[D<7>; 6], f: D<7>) -> (D<7>, D<7>) {
    let tp = x[5].sin() / x[5].cos();
    let m_a = x[2].cos() + x[2].sin() * tp / f;
    let resist = (x[4] * x[1] + (x[0] - x[3] * x[1]) * tp) / m_a;
    (resist, x[0] * x[2].sin())
}

fn bishop_value(slices: &[Slice], f: f64) -> (f64, bool) {
    let (mut num, mut den, mut low) = (0.0, 0.0, false);
    for s in slices {
        let tp = libm::tan(s.phi);
        let m_a = libm::cos(s.alpha) + libm::sin(s.alpha) * tp / f;
        low |= m_a < M_A_LIMIT;
        num += (s.c * s.width + (s.weight - s.u * s.width) * tp) / m_a;
        den += s.weight * libm::sin(s.alpha);
    }
    (num / den, low)
}

/// Safety factor of a slip mass by the ordinary method of slices (Fellenius):
/// `F = sum(c l + (W cos a - u l) tan phi) / sum(W sin a)` with the base length `l = b / cos a`.
///
/// Units: see [`Slice`]. Range: `weight >= 0`, `width > 0`, `-pi/2 < alpha < pi/2`, `u >= 0`, `c >= 0`,
/// `0 <= phi < pi/2`, at least one slice, and `sum(W sin a) > 0`.
///
/// # Errors
/// `OutOfRange` for a value outside the range (the name is that of the field, or `slices`).
///
/// ```
/// use ricemath_geotech::slope::{fellenius_slices, Slice};
/// let s = Slice { weight: 100.0, width: 1.0, alpha: 0.4, u: 0.0, c: 0.0, phi: 0.5 };
/// let f = fellenius_slices(&[s]).unwrap();
/// assert!((f - 0.5_f64.tan() / 0.4_f64.tan()).abs() < 1e-12);
/// ```
pub fn fellenius_slices(slices: &[Slice]) -> Result<f64, Error> {
    check_slices(slices)?;
    let (mut num, mut den) = (0.0, 0.0);
    for s in slices {
        let l = s.width / libm::cos(s.alpha);
        num += s.c * l + (s.weight * libm::cos(s.alpha) - s.u * l) * libm::tan(s.phi);
        den += s.weight * libm::sin(s.alpha);
    }
    let f = num / den;
    if f.is_finite() {
        Ok(f)
    } else {
        Err(Error::NotFinite { argument: "result" })
    }
}

fn slices_uncertain(
    slices: &[Slice],
    std_devs: &[Slice],
    gradient: Option<&mut [Slice]>,
    value: f64,
    denominator: f64,
    partial: impl Fn(&[D<7>; 6]) -> (D<7>, D<7>),
    f_partial: f64,
    low_m_a: bool,
) -> Result<Uncertain<f64>, UncertainError> {
    if std_devs.len() != slices.len() {
        return Err(bad("std_devs").into());
    }
    let mut grads = gradient;
    if let Some(g) = grads.as_deref() {
        if g.len() != slices.len() {
            return Err(bad("gradient").into());
        }
    }
    let mut var = 0.0;
    for (i, s) in slices.iter().enumerate() {
        let sd = std_devs[i].array();
        if !sd.iter().all(|v| v.is_finite() && *v >= 0.0) {
            return Err(UncertainError::BadStdDev { input: "slices" });
        }
        let x = slice_vars(s);
        let (nu, de) = partial(&x);
        // dF/dx = (dN - F dD) / D, divided again by (1 - dG/dF) for the implicit Bishop form
        let mut g = [0.0; 6];
        for k in 0..6 {
            g[k] = (nu.d[k] - value * de.d[k]) / denominator / f_partial;
            var += g[k] * g[k] * sd[k] * sd[k];
        }
        if !g.iter().all(|v| v.is_finite()) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "the derivative is not finite at this point",
            }));
        }
        if let Some(out) = grads.as_deref_mut() {
            out[i].set(g);
        }
    }
    Ok(Uncertain {
        value,
        std_dev: libm::sqrt(var),
        warning: if low_m_a {
            Some(Warning {
                kind: WarningKind::NearLimit,
                input: "alpha",
            })
        } else {
            None
        },
    })
}

/// The same as [`fellenius_slices`] with a standard deviation for each value of each slice (independent).
///
/// # Errors
/// As the plain call, `BadStdDev`, and `OutOfRange` when `std_devs` has not the length of `slices`.
pub fn fellenius_slices_u(
    slices: &[Slice],
    std_devs: &[Slice],
) -> Result<Uncertain<f64>, UncertainError> {
    fellenius_slices_run(slices, std_devs, None)
}

/// The low-level form: also writes the exact gradient of `F` for each slice into `gradient`.
///
/// # Errors
/// As [`fellenius_slices_u`]; `gradient` must have the length of `slices`.
pub fn fellenius_slices_propagate(
    slices: &[Slice],
    std_devs: &[Slice],
    gradient: &mut [Slice],
) -> Result<Uncertain<f64>, UncertainError> {
    fellenius_slices_run(slices, std_devs, Some(gradient))
}

fn fellenius_slices_run(
    slices: &[Slice],
    std_devs: &[Slice],
    gradient: Option<&mut [Slice]>,
) -> Result<Uncertain<f64>, UncertainError> {
    let f = fellenius_slices(slices)?;
    let den: f64 = slices.iter().map(|s| s.weight * libm::sin(s.alpha)).sum();
    slices_uncertain(
        slices,
        std_devs,
        gradient,
        f,
        den,
        fellenius_terms,
        1.0,
        false,
    )
}

/// Safety factor by the simplified method of Bishop, by iteration:
/// `F = sum((c b + (W - u b) tan phi) / m_a) / sum(W sin a)` with `m_a = cos a + sin a tan phi / F`.
///
/// The iteration starts at the ordinary-method value (or 1 when that is not positive) and stops when the
/// relative change is at most `tolerance`, or after `max_iterations` steps. The outcome tells whether it
/// converged, and whether `m_a` is below 0.2 for a slice (a flag for an unreliable result).
///
/// Range: that of [`fellenius_slices`], `max_iterations >= 1`, `tolerance > 0`.
///
/// # Errors
/// `OutOfRange` for a value outside the range; `NotFinite` when `m_a` is not above 0 for a slice.
///
/// ```
/// use ricemath_geotech::slope::{bishop_simplified_slices, Slice};
/// let s = Slice { weight: 100.0, width: 1.0, alpha: 0.4, u: 0.0, c: 0.0, phi: 0.5 };
/// let o = bishop_simplified_slices(&[s], 50, 1e-12).unwrap();
/// assert!(o.converged);
/// assert!((o.factor - 0.5_f64.tan() / 0.4_f64.tan()).abs() < 1e-10);
/// ```
pub fn bishop_simplified_slices(
    slices: &[Slice],
    max_iterations: u32,
    tolerance: f64,
) -> Result<BishopOutcome, Error> {
    check_slices(slices)?;
    if max_iterations == 0 {
        return Err(bad("max_iterations"));
    }
    positive(tolerance, "tolerance")?;
    let mut f = match fellenius_slices(slices) {
        Ok(v) if v > 0.0 => v,
        _ => 1.0,
    };
    let (mut iterations, mut converged, mut low) = (0, false, false);
    while iterations < max_iterations {
        let (next, l) = bishop_value(slices, f);
        iterations += 1;
        low = l;
        if !(next.is_finite() && next > 0.0) {
            return Err(Error::NotFinite { argument: "result" });
        }
        let done = (next - f).abs() <= tolerance * next;
        f = next;
        if done {
            converged = true;
            break;
        }
    }
    let (_, low_final) = bishop_value(slices, f);
    Ok(BishopOutcome {
        factor: f,
        iterations,
        converged,
        low_m_a: low || low_final,
    })
}

/// The same as [`bishop_simplified_slices`] with a standard deviation for each value of each slice.
///
/// The derivative follows from the implicit equation `F = G(F, x)`: `dF/dx = (dG/dx) / (1 - dG/dF)`.
/// A warning `NearLimit` on `alpha` is set when `m_a` is below 0.2.
///
/// # Errors
/// As the plain call, `BadStdDev`, `Unavailable` for a result that did not converge.
pub fn bishop_simplified_slices_u(
    slices: &[Slice],
    std_devs: &[Slice],
    max_iterations: u32,
    tolerance: f64,
) -> Result<Uncertain<f64>, UncertainError> {
    bishop_run(slices, std_devs, max_iterations, tolerance, None)
}

/// The low-level form: also writes the exact gradient of `F` for each slice into `gradient`.
///
/// # Errors
/// As [`bishop_simplified_slices_u`]; `gradient` must have the length of `slices`.
pub fn bishop_simplified_slices_propagate(
    slices: &[Slice],
    std_devs: &[Slice],
    max_iterations: u32,
    tolerance: f64,
    gradient: &mut [Slice],
) -> Result<Uncertain<f64>, UncertainError> {
    bishop_run(slices, std_devs, max_iterations, tolerance, Some(gradient))
}

fn bishop_run(
    slices: &[Slice],
    std_devs: &[Slice],
    max_iterations: u32,
    tolerance: f64,
    gradient: Option<&mut [Slice]>,
) -> Result<Uncertain<f64>, UncertainError> {
    let o = bishop_simplified_slices(slices, max_iterations, tolerance)?;
    if !o.converged {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the iteration did not converge",
        }));
    }
    let f = o.factor;
    let den: f64 = slices.iter().map(|s| s.weight * libm::sin(s.alpha)).sum();
    // dG/dF at the solution, from the same terms
    let mut dg_df = 0.0;
    for s in slices {
        let x = slice_vars(s);
        let (nu, _) = bishop_terms(&x, D::var(f, 6));
        dg_df += nu.d[6];
    }
    dg_df /= den;
    let one_minus = 1.0 - dg_df;
    slices_uncertain(
        slices,
        std_devs,
        gradient,
        f,
        den,
        |x| bishop_terms(x, D::c(f)),
        one_minus,
        o.low_m_a,
    )
}

/// Cuts a circular slip surface under a straight slope into slices of equal width.
///
/// The ground is at height `height` for `x <= 0`, falls at the angle `beta` to the toe at
/// `x = height / tan(beta)`, and is at 0 beyond. The mass slides towards `+x`. The circle has the centre
/// `(xc, yc)` and the radius `radius`. The slices cover `x_left` to `x_right`; their number is the length
/// of `out`. Each slice has the weight `gamma h b` (`h` is the ground height above the base at the middle of
/// the slice, so the weight converges as the slices get narrower), the base angle
/// `alpha = asin((xc - x)/radius)` at the middle, the pore pressure `u = ru gamma h`, and the given `c`
/// and `phi`.
///
/// Units: lengths in m, `gamma`, `c` in N/m^3 and Pa, angles in rad; `ru` is dimensionless.
/// Range: `height > 0`, `0 < beta < pi/2`, `radius > 0`, `x_left < x_right`, `gamma > 0`, `c >= 0`,
/// `0 <= phi < pi/2`, `0 <= ru <= 1`, at least one slice, and the circle below the ground along the span.
///
/// # Errors
/// `OutOfRange` for a value outside the range, or `x_left` / `x_right` when the circle is not below the
/// ground (or outside the circle) at the middle of a slice.
///
/// ```
/// use ricemath_geotech::slope::{circle_slices, fellenius_slices, Slice};
/// let mut s = [Slice::default(); 20];
/// circle_slices(5.0, 0.6, 3.0, 9.0, 9.5, -1.0, 7.0, 18e3, 5e3, 0.5, 0.0, &mut s).unwrap();
/// assert!(fellenius_slices(&s).unwrap() > 0.0);
/// ```
pub fn circle_slices(
    height: f64,
    beta: f64,
    xc: f64,
    yc: f64,
    radius: f64,
    x_left: f64,
    x_right: f64,
    gamma: f64,
    c: f64,
    phi: f64,
    ru: f64,
    out: &mut [Slice],
) -> Result<(), Error> {
    positive(height, "height")?;
    if !(beta.is_finite() && beta > 0.0 && beta < FRAC_PI_2) {
        return Err(bad("beta"));
    }
    if !(xc.is_finite() && yc.is_finite()) {
        return Err(bad("xc"));
    }
    positive(radius, "radius")?;
    if !(x_left.is_finite() && x_right.is_finite() && x_left < x_right) {
        return Err(bad("x_left"));
    }
    positive(gamma, "gamma")?;
    nonneg(c, "c")?;
    if !(phi.is_finite() && (0.0..FRAC_PI_2).contains(&phi)) {
        return Err(bad("phi"));
    }
    within(ru, 0.0, 1.0, "ru")?;
    if out.is_empty() {
        return Err(bad("out"));
    }
    let n = out.len();
    let width = (x_right - x_left) / n as f64;
    let toe = height / libm::tan(beta);
    for (i, slot) in out.iter_mut().enumerate() {
        let xm = x_left + width * (i as f64 + 0.5);
        let dx = xc - xm;
        if !(libm::fabs(dx) < radius) {
            return Err(bad("x_left"));
        }
        let ground = if xm <= 0.0 {
            height
        } else if xm >= toe {
            0.0
        } else {
            height - xm * libm::tan(beta)
        };
        let base = yc - libm::sqrt(radius * radius - dx * dx);
        let h = ground - base;
        if !(h > 0.0) {
            return Err(bad("x_right"));
        }
        let slice = Slice {
            weight: gamma * h * width,
            width,
            alpha: libm::asin(dx / radius),
            u: ru * gamma * h,
            c,
            phi,
        };
        if !slice.array().iter().all(|v| v.is_finite()) {
            return Err(Error::NotFinite { argument: "result" });
        }
        *slot = slice;
    }
    Ok(())
}
