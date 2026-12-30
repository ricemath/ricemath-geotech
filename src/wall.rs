//! Earth pressure coefficients, wall forces and the stability of a gravity retaining wall.
//!
//! Units are SI: lengths in m, unit weights in N/m^3, pressures in Pa, forces in N per m of wall and
//! moments in N m per m of wall. Angles are in radians.
//!
//! Symbols: `phi` friction angle of the soil, `delta` friction angle between soil and wall, `beta` slope of
//! the backfill (positive upward, away from the wall) and `theta` angle of the back of the wall from the
//! vertical. `theta` is positive when the top of the wall back leans into the fill, as in the Coulomb and
//! Mononobe-Okabe equations (Eq. 4-15 of UFC 3-220-20 uses `cos(delta + theta + psi)`); the oracle
//! `tools/oracle/wall.py` checks this sign with a trial wedge.
//!
//! No function uses a setting, so there are no `_with` forms (spec/uncertainty.md section 2). The forms
//! `_u` and `_propagate` give exact derivatives (forward-mode differentiation of the formula). A function with
//! more than one result has one `_u` and `_propagate` form for each result, or takes an output selector.

#![expect(
    clippy::indexing_slicing,
    reason = "numeric code: the indices are bounded by the loop limits and the checked lengths"
)]
#![expect(
    clippy::many_single_char_names,
    clippy::needless_range_loop,
    clippy::suboptimal_flops,
    clippy::neg_cmp_op_on_partial_ord,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]

use crate::error::Error;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};
use core::f64::consts::{FRAC_PI_2, FRAC_PI_4};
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
// Rankine

fn rankine_s<const N: usize>(phi: D<N>, beta: D<N>) -> D<N> {
    let cb = beta.cos();
    let cp = phi.cos();
    (cb * cb - cp * cp).sqrt()
}

fn rankine_check(phi: f64, beta: f64) -> Result<(), Error> {
    within(phi, 0.0, FRAC_PI_2, "phi")?;
    within(beta, 0.0, FRAC_PI_2, "beta")?;
    if beta > phi {
        return Err(bad("beta"));
    }
    Ok(())
}

fn eval_rankine_ka(x: &[D<2>; 2]) -> Result<D<2>, Error> {
    rankine_check(x[0].v, x[1].v)?;
    let s = rankine_s(x[0], x[1]);
    let cb = x[1].cos();
    Ok(cb * (cb - s) / (cb + s))
}

fn eval_rankine_kp(x: &[D<2>; 2]) -> Result<D<2>, Error> {
    rankine_check(x[0].v, x[1].v)?;
    let s = rankine_s(x[0], x[1]);
    let cb = x[1].cos();
    Ok(cb * (cb + s) / (cb - s))
}

forms! {
    /// Rankine active coefficient `Ka = cos b (cos b - s)/(cos b + s)`, `s = sqrt(cos^2 b - cos^2 phi)`.
    ///
    /// For a level backfill (`beta = 0`) this is `tan^2(pi/4 - phi/2)`; the formula is one expression for
    /// all slopes, so the level case is the limit of the slope case.
    ///
    /// Units: `phi` and `beta` in rad. Range: `0 <= beta <= phi <= pi/2`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range, in particular `beta > phi`. At `beta = phi` the
    /// `_u` form gives `Unavailable` (the derivative is not finite).
    ///
    /// ```
    /// use ricemath_geotech::wall::rankine_ka;
    /// let ka = rankine_ka(30.0_f64.to_radians(), 0.0).unwrap();
    /// assert!((ka - 1.0 / 3.0).abs() < 1e-12);
    /// ```
    pub fn rankine_ka(phi: f64, beta: f64) -> Result<f64, Error> {
        value_of(&[phi, beta], eval_rankine_ka)
    },
    rankine_ka_u, rankine_ka_propagate, eval_rankine_ka, 2, [phi: ANGLE, beta: ANGLE]
}

forms! {
    /// Rankine passive coefficient `Kp = cos b (cos b + s)/(cos b - s)`; see [`rankine_ka`].
    ///
    /// Units: `phi` and `beta` in rad. Range: `0 <= beta <= phi < pi/2`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range, in particular `beta > phi`; `NotFinite` when
    /// `beta = phi = pi/2`.
    ///
    /// ```
    /// use ricemath_geotech::wall::rankine_kp;
    /// let kp = rankine_kp(30.0_f64.to_radians(), 0.0).unwrap();
    /// assert!((kp - 3.0).abs() < 1e-12);
    /// ```
    pub fn rankine_kp(phi: f64, beta: f64) -> Result<f64, Error> {
        value_of(&[phi, beta], eval_rankine_kp)
    },
    rankine_kp_u, rankine_kp_propagate, eval_rankine_kp, 2, [phi: ANGLE, beta: ANGLE]
}

/// Active and passive Rankine coefficients.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RankineCoefficients {
    /// Active coefficient.
    pub ka: f64,
    /// Passive coefficient.
    pub kp: f64,
}

/// Rankine coefficients `Ka` and `Kp` for the friction angle `phi` and the backfill slope `beta` (rad).
///
/// # Errors
/// As [`rankine_ka`].
///
/// ```
/// use ricemath_geotech::wall::rankine_coefficients;
/// let k = rankine_coefficients(30.0_f64.to_radians(), 0.0).unwrap();
/// assert!((k.ka * k.kp - 1.0).abs() < 1e-12);
/// ```
pub fn rankine_coefficients(phi: f64, beta: f64) -> Result<RankineCoefficients, Error> {
    Ok(RankineCoefficients {
        ka: rankine_ka(phi, beta)?,
        kp: rankine_kp(phi, beta)?,
    })
}

/// The Rankine coefficients with their standard deviations (each from its own `_u` form).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RankineCoefficientsU {
    /// Active coefficient.
    pub ka: Uncertain<f64>,
    /// Passive coefficient.
    pub kp: Uncertain<f64>,
}

/// The same as [`rankine_coefficients`] with a standard deviation for `phi` and `beta`. The two results share
/// their inputs: use the `_propagate` form of one coefficient when the correlation matters.
///
/// # Errors
/// As [`rankine_ka_u`] and [`rankine_kp_u`].
///
/// ```
/// use ricemath_geotech::{wall::rankine_coefficients_u, uncertain::Measured};
/// let phi = Measured::new(30.0_f64.to_radians(), 0.02).unwrap();
/// let k = rankine_coefficients_u(phi, Measured::exact(0.0)).unwrap();
/// assert!(k.ka.std_dev > 0.0 && k.kp.std_dev > 0.0);
/// ```
pub fn rankine_coefficients_u(
    phi: Measured<f64>,
    beta: Measured<f64>,
) -> Result<RankineCoefficientsU, UncertainError> {
    Ok(RankineCoefficientsU {
        ka: rankine_ka_u(phi, beta)?,
        kp: rankine_kp_u(phi, beta)?,
    })
}

fn eval_crack(x: &[D<3>; 3]) -> Result<D<3>, Error> {
    nonneg(x[0].v, "c")?;
    positive(x[1].v, "gamma")?;
    positive(x[2].v, "ka")?;
    Ok(x[0] * 2.0 / (x[1] * x[2].sqrt()))
}

forms! {
    /// Depth of the tension crack `2 c / (gamma sqrt(Ka))` in m.
    ///
    /// Units: `c` in Pa, `gamma` in N/m^3, `ka` dimensionless. Range: `c >= 0`, `gamma > 0`, `ka > 0`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::wall::rankine_tension_crack_depth;
    /// let z = rankine_tension_crack_depth(10_000.0, 18_000.0, 1.0 / 3.0).unwrap();
    /// assert!((z - 2.0 * 10_000.0 / (18_000.0 * (1.0_f64 / 3.0).sqrt())).abs() < 1e-12);
    /// ```
    pub fn rankine_tension_crack_depth(c: f64, gamma: f64, ka: f64) -> Result<f64, Error> {
        value_of(&[c, gamma, ka], eval_crack)
    },
    rankine_tension_crack_depth_u, rankine_tension_crack_depth_propagate, eval_crack, 3, [c: POS, gamma: POS, ka: POS]
}

/// One of the results of [`rankine_lateral_force`], for the `_u` and `_propagate` forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LateralOutput {
    /// Pressure at the top (Pa); negative for tension.
    TopPressure,
    /// Pressure at the bottom (Pa).
    BottomPressure,
    /// Force (N/m) with the tension zone kept (signed sum over the whole height).
    ForceKept,
    /// Height of the line of action above the base (m) with the tension zone kept.
    ArmKept,
    /// Force (N/m) with the tension zone left out.
    ForceCut,
    /// Height of the line of action above the base (m) with the tension zone left out.
    ArmCut,
}

fn eval_lateral(out: LateralOutput, active: bool, x: &[D<5>; 5]) -> Result<D<5>, Error> {
    let (k, g, h, c, q) = (x[0], x[1], x[2], x[3], x[4]);
    positive(k.v, "k")?;
    positive(g.v, "gamma")?;
    positive(h.v, "h")?;
    nonneg(c.v, "c")?;
    nonneg(q.v, "surcharge")?;
    let two_c_rk = c * 2.0 * k.sqrt();
    let top = if active {
        k * q - two_c_rk
    } else {
        k * q + two_c_rk
    };
    let bottom = top + k * g * h;
    let kept_f = h * (top + bottom) / 2.0;
    // Height of the line of action: h (2 top + bottom) / (3 (top + bottom)).
    let sum = top + bottom;
    let kept_arm = || -> Result<D<5>, Error> {
        if sum.v.abs() > 0.0 {
            Ok(h * (top * 2.0 + bottom) / (sum * 3.0))
        } else {
            Err(bad("surcharge"))
        }
    };
    let cut = top.v < 0.0 && active;
    // Part below the point where the pressure is 0: height hp = bottom/(k gamma).
    let hp = bottom / (k * g);
    let cut_f = if !cut {
        kept_f
    } else if bottom.v <= 0.0 {
        D::c(0.0)
    } else {
        bottom * hp / 2.0
    };
    let cut_arm = || -> Result<D<5>, Error> {
        if !cut {
            kept_arm()
        } else if bottom.v <= 0.0 {
            Err(bad("h"))
        } else {
            Ok(hp / 3.0)
        }
    };
    match out {
        LateralOutput::TopPressure => Ok(top),
        LateralOutput::BottomPressure => Ok(bottom),
        LateralOutput::ForceKept => Ok(kept_f),
        LateralOutput::ArmKept => kept_arm(),
        LateralOutput::ForceCut => Ok(cut_f),
        LateralOutput::ArmCut => cut_arm(),
    }
}

/// The results of [`rankine_lateral_force`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LateralForce {
    /// Pressure at the top (Pa); negative for tension.
    pub top_pressure: f64,
    /// Pressure at the bottom (Pa).
    pub bottom_pressure: f64,
    /// Force (N/m) with the tension zone kept: the signed sum over the whole height.
    pub force_kept: f64,
    /// Height of its line of action above the base (m); `None` when the force is 0.
    pub arm_kept: Option<f64>,
    /// Force (N/m) with the tension zone left out (equal to `force_kept` when there is no tension).
    pub force_cut: f64,
    /// Height of its line of action above the base (m); `None` when the force is 0.
    pub arm_cut: Option<f64>,
}

const LATERAL_NAMES: [&str; 5] = ["k", "gamma", "h", "c", "surcharge"];
const LATERAL_LIMITS: [(f64, f64); 5] = [POS, POS, POS, POS, POS];

/// Rankine lateral pressure on a vertical wall of height `h`: `sigma = k (q + gamma z) -+ 2 c sqrt(k)`
/// (minus for the active case, plus for the passive case).
///
/// Units: `k` dimensionless, `gamma` in N/m^3, `h` in m, `c` and `surcharge` in Pa; forces in N per m of wall.
/// Range: `k, gamma, h > 0`, `c, surcharge >= 0`. For the active case with cohesion, the result has two
/// answers: the tension zone kept (the pressure is integrated over the whole height, the tension part counts
/// as negative) and the tension zone left out (only the positive pressure counts). A passive result, or an
/// active one without tension, has the same two answers.
///
/// # Errors
/// `OutOfRange` for an argument outside the range.
///
/// ```
/// use ricemath_geotech::wall::rankine_lateral_force;
/// let f = rankine_lateral_force(1.0 / 3.0, 18_000.0, 5.0, 0.0, 0.0, true).unwrap();
/// assert!((f.force_kept - 18_000.0 * 25.0 / 6.0).abs() < 1e-6);
/// assert!((f.arm_kept.unwrap() - 5.0 / 3.0).abs() < 1e-12);
/// ```
pub fn rankine_lateral_force(
    k: f64,
    gamma: f64,
    h: f64,
    c: f64,
    surcharge: f64,
    active: bool,
) -> Result<LateralForce, Error> {
    let v = [k, gamma, h, c, surcharge];
    let mut x = [D::<5>::c(0.0); 5];
    for i in 0..5 {
        x[i] = D::var(v[i], i);
    }
    let get = |o| {
        eval_lateral(o, active, &x).map(|r| r.v).and_then(|v| {
            if v.is_finite() {
                Ok(v)
            } else {
                Err(Error::NotFinite { argument: "result" })
            }
        })
    };
    let arm = |o| match get(o) {
        Ok(a) => Ok(Some(a)),
        Err(Error::OutOfRange {
            argument: "surcharge" | "h",
        }) if get(LateralOutput::ForceKept).is_ok() => Ok(None),
        Err(e) => Err(e),
    };
    Ok(LateralForce {
        top_pressure: get(LateralOutput::TopPressure)?,
        bottom_pressure: get(LateralOutput::BottomPressure)?,
        force_kept: get(LateralOutput::ForceKept)?,
        arm_kept: arm(LateralOutput::ArmKept)?,
        force_cut: get(LateralOutput::ForceCut)?,
        arm_cut: arm(LateralOutput::ArmCut)?,
    })
}

/// One result of [`rankine_lateral_force`] with a standard deviation for each input.
///
/// # Errors
/// As the plain call, and `BadStdDev` for a negative or non-finite standard deviation. A point where the
/// result has no finite derivative (a force of 0 and its line of action) gives an error or `Unavailable`.
pub fn rankine_lateral_force_u(
    output: LateralOutput,
    active: bool,
    k: Measured<f64>,
    gamma: Measured<f64>,
    h: Measured<f64>,
    c: Measured<f64>,
    surcharge: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    Ok(rankine_lateral_force_propagate(
        output,
        active,
        &[
            k.value(),
            gamma.value(),
            h.value(),
            c.value(),
            surcharge.value(),
        ],
        &[
            k.std_dev(),
            gamma.std_dev(),
            h.std_dev(),
            c.std_dev(),
            surcharge.std_dev(),
        ],
        None,
    )?
    .output)
}

/// The low-level form of one result of [`rankine_lateral_force`]: correlated inputs and the gradient.
///
/// # Errors
/// As [`rankine_lateral_force_u`], and `BadCorrelation` for a bad matrix.
pub fn rankine_lateral_force_propagate(
    output: LateralOutput,
    active: bool,
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    propagate(
        values,
        std_devs,
        correlation,
        &LATERAL_NAMES,
        &LATERAL_LIMITS,
        |x| eval_lateral(output, active, x),
    )
}

// ---------------------------------------------------------------------------------------------------------
// Coulomb, at rest and Mononobe-Okabe

fn trig_check(phi: f64, delta: f64, beta: f64, theta: f64) -> Result<(), Error> {
    within(phi, 0.0, FRAC_PI_2, "phi")?;
    within(delta, 0.0, phi, "delta")?;
    within(beta, -FRAC_PI_2, FRAC_PI_2, "beta")?;
    within(
        theta,
        -FRAC_PI_4 * 2.0 / 3.0 * 2.0,
        FRAC_PI_4 * 2.0 / 3.0 * 2.0,
        "theta",
    )?;
    Ok(())
}

/// Coulomb / Mononobe-Okabe active coefficient with the seismic angle `psi` (0 gives Coulomb).
fn active_k<const N: usize>(x: &[D<N>; 5]) -> Result<D<N>, Error> {
    let (phi, delta, beta, theta, psi) = (x[0], x[1], x[2], x[3], x[4]);
    trig_check(phi.v, delta.v, beta.v, theta.v)?;
    within(psi.v, 0.0, FRAC_PI_2, "psi")?;
    let r = phi - beta - psi;
    if r.v < 0.0 {
        return Err(bad("phi-beta-psi"));
    }
    let num = (phi - theta - psi).cos();
    let n2 = num * num;
    let ct = theta.cos();
    let a = (delta + theta + psi).cos();
    let root = (((phi + delta).sin() * r.sin()) / (a * (beta - theta).cos())).sqrt();
    let one = root + 1.0;
    Ok(n2 / (psi.cos() * ct * ct * a * one * one))
}

/// Coulomb / Mononobe-Okabe passive coefficient with the seismic angle `psi` (0 gives Coulomb).
fn passive_k<const N: usize>(x: &[D<N>; 5]) -> Result<D<N>, Error> {
    let (phi, delta, beta, theta, psi) = (x[0], x[1], x[2], x[3], x[4]);
    trig_check(phi.v, delta.v, beta.v, theta.v)?;
    within(psi.v, 0.0, FRAC_PI_2, "psi")?;
    let num = (phi + theta - psi).cos();
    let n2 = num * num;
    let ct = theta.cos();
    let a = (delta - theta + psi).cos();
    let root =
        (((phi + delta).sin() * (phi + beta - psi).sin()) / (a * (beta - theta).cos())).sqrt();
    let one = D::c(1.0) - root;
    if one.v <= 0.0 {
        return Err(bad("phi"));
    }
    Ok(n2 / (psi.cos() * ct * ct * a * one * one))
}

fn eval_coulomb_ka(x: &[D<4>; 4]) -> Result<D<4>, Error> {
    active_k(&[x[0], x[1], x[2], x[3], D::c(0.0)])
}
fn eval_coulomb_kp(x: &[D<4>; 4]) -> Result<D<4>, Error> {
    passive_k(&[x[0], x[1], x[2], x[3], D::c(0.0)])
}

forms! {
    /// Coulomb active coefficient `Ka = cos^2(phi - theta) / (cos^2 theta cos(delta + theta) (1 + sqrt(sin(phi + delta) sin(phi - beta) / (cos(delta + theta) cos(theta - beta))))^2)`.
    ///
    /// Units: all angles in rad. `theta` is positive when the top of the wall back leans into the fill.
    /// Range: `0 <= delta <= phi <= pi/2`, `|beta| <= pi/2`, `|theta| <= pi/3`, and `phi >= beta`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range (including `phi < beta`).
    ///
    /// ```
    /// use ricemath_geotech::wall::coulomb_ka;
    /// let phi = 30.0_f64.to_radians();
    /// let ka = coulomb_ka(phi, 0.0, 0.0, 0.0).unwrap();
    /// assert!((ka - 1.0 / 3.0).abs() < 1e-12); // equal to the Rankine value
    /// ```
    pub fn coulomb_ka(phi: f64, delta: f64, beta: f64, theta: f64) -> Result<f64, Error> {
        value_of(&[phi, delta, beta, theta], eval_coulomb_ka)
    },
    coulomb_ka_u, coulomb_ka_propagate, eval_coulomb_ka, 4, [phi: ANGLE, delta: ANGLE, beta: ANY, theta: ANY]
}

forms! {
    /// Coulomb passive coefficient `Kp = cos^2(phi + theta) / (cos^2 theta cos(delta - theta) (1 - sqrt(sin(phi + delta) sin(phi + beta) / (cos(delta - theta) cos(theta - beta))))^2)`.
    ///
    /// The planar wedge gives a `Kp` that is too large when `delta` is above `phi/2`; the true failure surface
    /// is curved. Use `delta <= phi/2` for a design value. Units and range as [`coulomb_ka`].
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::wall::coulomb_kp;
    /// let phi = 30.0_f64.to_radians();
    /// let kp = coulomb_kp(phi, 0.0, 0.0, 0.0).unwrap();
    /// assert!((kp - 3.0).abs() < 1e-12);
    /// ```
    pub fn coulomb_kp(phi: f64, delta: f64, beta: f64, theta: f64) -> Result<f64, Error> {
        value_of(&[phi, delta, beta, theta], eval_coulomb_kp)
    },
    coulomb_kp_u, coulomb_kp_propagate, eval_coulomb_kp, 4, [phi: ANGLE, delta: ANGLE, beta: ANY, theta: ANY]
}

/// Active and passive Coulomb coefficients.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoulombCoefficients {
    /// Active coefficient.
    pub ka: f64,
    /// Passive coefficient (too large when `delta` is above `phi/2`).
    pub kp: f64,
}

/// Coulomb coefficients `Ka` and `Kp`; see [`coulomb_ka`] and [`coulomb_kp`].
///
/// # Errors
/// As those functions.
///
/// ```
/// use ricemath_geotech::wall::coulomb_coefficients;
/// let k = coulomb_coefficients(0.5, 0.2, 0.0, 0.0).unwrap();
/// assert!(k.ka < k.kp);
/// ```
pub fn coulomb_coefficients(
    phi: f64,
    delta: f64,
    beta: f64,
    theta: f64,
) -> Result<CoulombCoefficients, Error> {
    Ok(CoulombCoefficients {
        ka: coulomb_ka(phi, delta, beta, theta)?,
        kp: coulomb_kp(phi, delta, beta, theta)?,
    })
}

/// The Coulomb coefficients with their standard deviations (each from its own `_u` form).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoulombCoefficientsU {
    /// Active coefficient.
    pub ka: Uncertain<f64>,
    /// Passive coefficient.
    pub kp: Uncertain<f64>,
}

/// The same as [`coulomb_coefficients`] with a standard deviation for each angle. The two results share
/// their inputs: use the `_propagate` form of one coefficient when the correlation matters.
///
/// # Errors
/// As [`coulomb_ka_u`] and [`coulomb_kp_u`].
///
/// ```
/// use ricemath_geotech::{wall::coulomb_coefficients_u, uncertain::Measured};
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let k = coulomb_coefficients_u(m(0.5, 0.02), m(0.2, 0.0), m(0.0, 0.0), m(0.0, 0.0)).unwrap();
/// assert!(k.ka.std_dev > 0.0);
/// ```
pub fn coulomb_coefficients_u(
    phi: Measured<f64>,
    delta: Measured<f64>,
    beta: Measured<f64>,
    theta: Measured<f64>,
) -> Result<CoulombCoefficientsU, UncertainError> {
    Ok(CoulombCoefficientsU {
        ka: coulomb_ka_u(phi, delta, beta, theta)?,
        kp: coulomb_kp_u(phi, delta, beta, theta)?,
    })
}

fn eval_at_rest(x: &[D<2>; 2]) -> Result<D<2>, Error> {
    within(x[0].v, 0.0, FRAC_PI_2, "phi")?;
    if !(x[1].v.is_finite() && x[1].v >= 1.0) {
        return Err(bad("ocr"));
    }
    let s = x[0].sin();
    Ok((D::c(1.0) - s) * x[1].pow(s))
}

forms! {
    /// At-rest coefficient `K0 = (1 - sin phi) OCR^(sin phi)` (Eq. 4-2 of UFC 3-220-20, after Mayne and
    /// Kulhawy 1982).
    ///
    /// Units: `phi` in rad, `ocr` dimensionless. Range: `0 <= phi <= pi/2`, `ocr >= 1`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::wall::at_rest_coefficient;
    /// let k0 = at_rest_coefficient(30.0_f64.to_radians(), 4.0).unwrap();
    /// assert!((k0 - 1.0).abs() < 1e-12);
    /// ```
    pub fn at_rest_coefficient(phi: f64, ocr: f64) -> Result<f64, Error> {
        value_of(&[phi, ocr], eval_at_rest)
    },
    at_rest_coefficient_u, at_rest_coefficient_propagate, eval_at_rest, 2, [phi: ANGLE, ocr: (1.0, f64::INFINITY)]
}

fn eval_mo<const N: usize>(passive: bool, x: &[D<N>; 6]) -> Result<D<N>, Error> {
    let (kh, kv) = (x[4], x[5]);
    nonneg(kh.v, "kh")?;
    within(kv.v, -1.0, 1.0, "kv")?;
    if kv.v >= 1.0 {
        return Err(bad("kv"));
    }
    let psi = (kh / (D::c(1.0) - kv)).atan();
    let y = [x[0], x[1], x[2], x[3], psi];
    if passive { passive_k(&y) } else { active_k(&y) }
}

fn eval_mo_ae(x: &[D<6>; 6]) -> Result<D<6>, Error> {
    eval_mo(false, x)
}
fn eval_mo_pe(x: &[D<6>; 6]) -> Result<D<6>, Error> {
    eval_mo(true, x)
}

forms! {
    /// Mononobe-Okabe active coefficient `K_AE` (Eq. 4-15 of UFC 3-220-20) with `psi = atan(kh / (1 - kv))`.
    ///
    /// The manual calls this procedure "very basic" and assumes cohesionless backfill with the water table
    /// below the base. `kh = 0` gives the Coulomb value. Units: angles in rad, `kh` and `kv` in units of
    /// gravity. Range as [`coulomb_ka`], `kh >= 0`, `|kv| < 1`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range. When `phi - beta - psi < 0` there is no equilibrium
    /// and the error names the argument `phi-beta-psi`.
    ///
    /// ```
    /// use ricemath_geotech::wall::{coulomb_ka, mononobe_okabe_ka};
    /// let phi = 30.0_f64.to_radians();
    /// let k = mononobe_okabe_ka(phi, 0.0, 0.0, 0.0, 0.0, 0.0).unwrap();
    /// assert!((k - coulomb_ka(phi, 0.0, 0.0, 0.0).unwrap()).abs() < 1e-12);
    /// ```
    pub fn mononobe_okabe_ka(phi: f64, delta: f64, beta: f64, theta: f64, kh: f64, kv: f64) -> Result<f64, Error> {
        value_of(&[phi, delta, beta, theta, kh, kv], eval_mo_ae)
    },
    mononobe_okabe_ka_u, mononobe_okabe_ka_propagate, eval_mo_ae, 6, [phi: ANGLE, delta: ANGLE, beta: ANY, theta: ANY, kh: POS, kv: (-1.0, 1.0)]
}

forms! {
    /// Mononobe-Okabe passive coefficient `K_PE`, derived like [`coulomb_kp`] with the seismic angle `psi`.
    ///
    /// Units and range as [`mononobe_okabe_ka`]. It is too large when `delta` is above `phi/2`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::wall::{coulomb_kp, mononobe_okabe_kp};
    /// let phi = 30.0_f64.to_radians();
    /// let k = mononobe_okabe_kp(phi, 0.0, 0.0, 0.0, 0.0, 0.0).unwrap();
    /// assert!((k - coulomb_kp(phi, 0.0, 0.0, 0.0).unwrap()).abs() < 1e-12);
    /// ```
    pub fn mononobe_okabe_kp(phi: f64, delta: f64, beta: f64, theta: f64, kh: f64, kv: f64) -> Result<f64, Error> {
        value_of(&[phi, delta, beta, theta, kh, kv], eval_mo_pe)
    },
    mononobe_okabe_kp_u, mononobe_okabe_kp_propagate, eval_mo_pe, 6, [phi: ANGLE, delta: ANGLE, beta: ANY, theta: ANY, kh: POS, kv: (-1.0, 1.0)]
}

fn eval_mo_force(x: &[D<8>; 8]) -> Result<D<8>, Error> {
    // inputs: phi, delta, beta, theta, kh, kv, gamma, h
    positive(x[6].v, "gamma")?;
    positive(x[7].v, "h")?;
    let k = eval_mo(false, &[x[0], x[1], x[2], x[3], x[4], x[5]])?;
    Ok(x[6] * x[7] * x[7] * (D::c(1.0) - x[5]) * k / 2.0)
}

forms! {
    /// Seismic active force `0.5 gamma H^2 (1 - kv) K_AE` in N per m of wall.
    ///
    /// The manual calls this procedure "very basic"; the force acts on the back of the wall. Units: angles
    /// in rad, `kh` and `kv` in gravity, `gamma` in N/m^3, `h` in m. Range as [`mononobe_okabe_ka`],
    /// `gamma > 0`, `h > 0`.
    ///
    /// # Errors
    /// As [`mononobe_okabe_ka`].
    ///
    /// ```
    /// use ricemath_geotech::wall::mononobe_okabe_force;
    /// let f = mononobe_okabe_force(0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 18_000.0, 4.0).unwrap();
    /// assert!(f > 0.0);
    /// ```
    pub fn mononobe_okabe_force(phi: f64, delta: f64, beta: f64, theta: f64, kh: f64, kv: f64, gamma: f64, h: f64) -> Result<f64, Error> {
        value_of(&[phi, delta, beta, theta, kh, kv, gamma, h], eval_mo_force)
    },
    mononobe_okabe_force_u, mononobe_okabe_force_propagate, eval_mo_force, 8, [phi: ANGLE, delta: ANGLE, beta: ANY, theta: ANY, kh: POS, kv: (-1.0, 1.0), gamma: POS, h: POS]
}

// ---------------------------------------------------------------------------------------------------------
// Stability of a gravity wall

fn eval_overturning(x: &[D<2>; 2]) -> Result<D<2>, Error> {
    positive(x[0].v, "resisting_moment")?;
    positive(x[1].v, "overturning_moment")?;
    Ok(x[0] / x[1])
}

forms! {
    /// Safety factor against overturning about the toe: `Mr / Mo`.
    ///
    /// Units: moments in N m per m of wall. Range: both above 0.
    ///
    /// # Errors
    /// `OutOfRange` when a moment is not above 0.
    ///
    /// ```
    /// use ricemath_geotech::wall::overturning_safety_factor;
    /// assert_eq!(overturning_safety_factor(300.0, 100.0).unwrap(), 3.0);
    /// ```
    pub fn overturning_safety_factor(resisting_moment: f64, overturning_moment: f64) -> Result<f64, Error> {
        value_of(&[resisting_moment, overturning_moment], eval_overturning)
    },
    overturning_safety_factor_u, overturning_safety_factor_propagate, eval_overturning, 2, [resisting_moment: POS, overturning_moment: POS]
}

fn eval_sliding(x: &[D<6>; 6]) -> Result<D<6>, Error> {
    // vertical, base friction angle, adhesion (Pa), base width, passive force, horizontal
    positive(x[0].v, "vertical")?;
    within(x[1].v, 0.0, FRAC_PI_2, "base_friction")?;
    nonneg(x[2].v, "adhesion")?;
    positive(x[3].v, "b")?;
    nonneg(x[4].v, "passive")?;
    positive(x[5].v, "horizontal")?;
    let t = x[1].sin() / x[1].cos();
    Ok((x[0] * t + x[2] * x[3] + x[4]) / x[5])
}

forms! {
    /// Safety factor against sliding: `(V tan(delta_b) + c_a B + Pp) / H`.
    ///
    /// Units: `vertical`, `passive` and `horizontal` in N per m of wall, `base_friction` in rad, `adhesion`
    /// in Pa, `b` in m. Range: `vertical > 0`, `horizontal > 0`, `0 <= base_friction < pi/2`,
    /// `adhesion >= 0`, `passive >= 0`, `b > 0`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::wall::sliding_safety_factor;
    /// let f = sliding_safety_factor(100.0, 0.0, 0.0, 2.0, 50.0, 100.0).unwrap();
    /// assert_eq!(f, 0.5);
    /// ```
    pub fn sliding_safety_factor(vertical: f64, base_friction: f64, adhesion: f64, b: f64, passive: f64, horizontal: f64) -> Result<f64, Error> {
        value_of(&[vertical, base_friction, adhesion, b, passive, horizontal], eval_sliding)
    },
    sliding_safety_factor_u, sliding_safety_factor_propagate, eval_sliding, 6, [vertical: POS, base_friction: ANGLE, adhesion: POS, b: POS, passive: POS, horizontal: POS]
}

fn eval_eccentricity(x: &[D<4>; 4]) -> Result<D<4>, Error> {
    positive(x[0].v, "b")?;
    nonneg(x[1].v, "resisting_moment")?;
    nonneg(x[2].v, "overturning_moment")?;
    positive(x[3].v, "vertical")?;
    Ok(x[0] / 2.0 - (x[1] - x[2]) / x[3])
}

forms! {
    /// Eccentricity of the base resultant from the centre of the base: `e = B/2 - (Mr - Mo)/V`.
    ///
    /// Units: `b` in m, moments in N m per m, `vertical` in N per m. Positive `e` is toward the toe.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside its range (`b > 0`, `vertical > 0`, moments >= 0).
    ///
    /// ```
    /// use ricemath_geotech::wall::eccentricity;
    /// assert_eq!(eccentricity(4.0, 400.0, 100.0, 200.0).unwrap(), 0.5);
    /// ```
    pub fn eccentricity(b: f64, resisting_moment: f64, overturning_moment: f64, vertical: f64) -> Result<f64, Error> {
        value_of(&[b, resisting_moment, overturning_moment, vertical], eval_eccentricity)
    },
    eccentricity_u, eccentricity_propagate, eval_eccentricity, 4, [b: POS, resisting_moment: POS, overturning_moment: POS, vertical: POS]
}

fn eval_q_max(x: &[D<3>; 3]) -> Result<D<3>, Error> {
    // vertical, b, e
    positive(x[0].v, "vertical")?;
    positive(x[1].v, "b")?;
    if !x[2].v.is_finite() {
        return Err(bad("e"));
    }
    let (v, b) = (x[0], x[1]);
    let ea = x[2].abs();
    let arm = b / 2.0 - ea;
    if arm.v <= 0.0 {
        return Err(bad("e"));
    }
    if ea.v <= b.v / 6.0 {
        Ok(v / b * (ea * 6.0 / b + 1.0))
    } else {
        Ok(v * 2.0 / (arm * 3.0))
    }
}

forms! {
    /// Largest pressure under the base. For `|e| <= B/6` it is `(V/B)(1 + 6|e|/B)`; for a larger `e` the
    /// contact is partial and it is `2 V / (3 (B/2 - |e|))`. The two forms agree at `|e| = B/6`.
    ///
    /// Units: `vertical` in N per m, `b` in m, `e` in m; the result is in Pa. Range: `vertical > 0`,
    /// `b > 0`, `|e| < B/2`.
    ///
    /// # Errors
    /// `OutOfRange` when `|e| >= B/2` (the resultant is outside the base).
    ///
    /// ```
    /// use ricemath_geotech::wall::base_pressure_max;
    /// assert_eq!(base_pressure_max(100.0, 2.0, 0.0).unwrap(), 50.0);
    /// ```
    pub fn base_pressure_max(vertical: f64, b: f64, e: f64) -> Result<f64, Error> {
        value_of(&[vertical, b, e], eval_q_max)
    },
    base_pressure_max_u, base_pressure_max_propagate, eval_q_max, 3, [vertical: POS, b: POS, e: ANY]
}

fn eval_q_min(x: &[D<3>; 3]) -> Result<D<3>, Error> {
    positive(x[0].v, "vertical")?;
    positive(x[1].v, "b")?;
    if !x[2].v.is_finite() || x[2].v.abs() >= x[1].v / 2.0 {
        return Err(bad("e"));
    }
    let (v, b) = (x[0], x[1]);
    let ea = x[2].abs();
    if ea.v <= b.v / 6.0 {
        Ok(v / b * (D::c(1.0) - ea * 6.0 / b))
    } else {
        Ok(D::c(0.0))
    }
}

forms! {
    /// Smallest pressure under the base: `(V/B)(1 - 6|e|/B)` for `|e| <= B/6`, else 0 (partial contact).
    ///
    /// Units and range as [`base_pressure_max`].
    ///
    /// # Errors
    /// `OutOfRange` when `|e| >= B/2`.
    ///
    /// ```
    /// use ricemath_geotech::wall::base_pressure_min;
    /// assert_eq!(base_pressure_min(100.0, 2.0, 0.0).unwrap(), 50.0);
    /// ```
    pub fn base_pressure_min(vertical: f64, b: f64, e: f64) -> Result<f64, Error> {
        value_of(&[vertical, b, e], eval_q_min)
    },
    base_pressure_min_u, base_pressure_min_propagate, eval_q_min, 3, [vertical: POS, b: POS, e: ANY]
}

/// A force on the wall, per m of wall length, with its position about the toe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallForce {
    /// Vertical part in N/m, positive downward (weight).
    pub vertical: f64,
    /// Horizontal part in N/m, positive when it pushes the wall away from the fill (it drives sliding).
    pub horizontal: f64,
    /// Horizontal distance from the toe to the line of action of the vertical part, in m.
    pub arm_x: f64,
    /// Height of the line of action of the horizontal part above the base, in m.
    pub arm_y: f64,
}

/// The results of [`retaining_wall_stability`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallStability {
    /// Sum of the vertical parts, N/m.
    pub vertical: f64,
    /// Sum of the horizontal parts, N/m.
    pub horizontal: f64,
    /// Resisting moment about the toe, N m/m.
    pub resisting_moment: f64,
    /// Overturning moment about the toe, N m/m.
    pub overturning_moment: f64,
    /// Safety factor against overturning.
    pub overturning: f64,
    /// Safety factor against sliding.
    pub sliding: f64,
    /// Eccentricity of the base resultant, m (positive toward the toe).
    pub eccentricity: f64,
    /// Largest base pressure, Pa.
    pub q_max: f64,
    /// Smallest base pressure, Pa (0 for partial contact).
    pub q_min: f64,
}

/// Stability of a gravity retaining wall against overturning and sliding, and the pressure under the base.
///
/// For each force the moment about the toe is `V x - H y`: a positive part resists overturning, a negative
/// part overturns. The sliding resistance is `V tan(base_friction) + adhesion B + passive`; the passive force is
/// not used for overturning. The pressure follows [`base_pressure_max`].
///
/// Units: forces in N per m of wall, lengths in m, `base_friction` in rad, `adhesion` in Pa.
/// Range: `b > 0`, `0 <= base_friction < pi/2`, `adhesion >= 0`, `passive >= 0`, at least one force, the
/// sum of the vertical parts above 0 and the sum of the horizontal parts above 0.
/// This function has no `_u` or `_propagate` form: the number of forces is not known at compile time. Use
/// [`overturning_safety_factor_u`], [`sliding_safety_factor_u`], [`eccentricity_u`] and
/// [`base_pressure_max_u`] for the parts.
///
/// # Errors
/// `OutOfRange` for an argument outside its range, a sum of vertical or horizontal parts that is not above
/// 0, an overturning moment of 0, or a resultant outside the base (`|e| >= B/2`).
///
/// ```
/// use ricemath_geotech::wall::{retaining_wall_stability, WallForce};
/// let forces = [
///     WallForce { vertical: 200_000.0, horizontal: 0.0, arm_x: 1.5, arm_y: 0.0 },
///     WallForce { vertical: 0.0, horizontal: 50_000.0, arm_x: 0.0, arm_y: 1.5 },
/// ];
/// let r = retaining_wall_stability(&forces, 3.0, 0.4, 0.0, 0.0).unwrap();
/// assert!((r.overturning - 4.0).abs() < 1e-12);
/// ```
pub fn retaining_wall_stability(
    forces: &[WallForce],
    b: f64,
    base_friction: f64,
    adhesion: f64,
    passive: f64,
) -> Result<WallStability, Error> {
    if forces.is_empty() {
        return Err(bad("forces"));
    }
    let (mut v, mut h, mut mr, mut mo) = (0.0, 0.0, 0.0, 0.0);
    for f in forces {
        for (x, n) in [
            (f.vertical, "vertical"),
            (f.horizontal, "horizontal"),
            (f.arm_x, "arm_x"),
            (f.arm_y, "arm_y"),
        ] {
            if !x.is_finite() {
                return Err(bad(n));
            }
        }
        v += f.vertical;
        h += f.horizontal;
        let m = f.vertical * f.arm_x - f.horizontal * f.arm_y;
        if m >= 0.0 {
            mr += m;
        } else {
            mo -= m;
        }
    }
    Ok(WallStability {
        vertical: v,
        horizontal: h,
        resisting_moment: mr,
        overturning_moment: mo,
        overturning: overturning_safety_factor(mr, mo)?,
        sliding: sliding_safety_factor(v, base_friction, adhesion, b, passive, h)?,
        eccentricity: eccentricity(b, mr, mo, v)?,
        q_max: base_pressure_max(v, b, eccentricity(b, mr, mo, v)?)?,
        q_min: base_pressure_min(v, b, eccentricity(b, mr, mo, v)?)?,
    })
}
