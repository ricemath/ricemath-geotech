//! Bearing capacity of shallow foundations by the methods of Terzaghi, Meyerhof and Brinch Hansen, a general
//! form for other methods, the groundwater correction and the effective footing.
//!
//! Source: UFC 3-220-20 (16 January 2025), printed pages 287 to 296 (Eq. 5-15 to 5-21, Tables 5-2 and 5-4 to
//! 5-8, Figure 5-5). SI units; angles in radians. The factors of one method are never used with another.
//!
//! Every function is written one time as a formula over a small forward-mode differentiation type, so the
//! plain value, the `_u` form and the exact partial derivatives of the `_propagate` form share one code path.

use crate::error::Error;
use crate::exact::ratio;
use crate::numeric_slope;
use crate::settings::{Settings, UfcTable52};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, Warning, WarningKind};
use core::f64::consts::{FRAC_PI_2, PI};
use core::ops::{Add, Div, Mul, Neg, Sub};

// ---------------------------------------------------------------------------------------------------------
// Forward-mode differentiation: a value and its exact partial derivatives.

#[derive(Clone, Copy)]
struct D<const K: usize> {
    v: f64,
    g: [f64; K],
}

impl<const K: usize> D<K> {
    fn c(v: f64) -> Self {
        Self { v, g: [0.0; K] }
    }
    fn var(v: f64, i: usize) -> Self {
        let mut g = [0.0; K];
        if let Some(derivative) = g.get_mut(i) {
            *derivative = 1.0;
        }
        Self { v, g }
    }
    /// Chain rule: the new value `f` and the derivative `df` of the function at `self`.
    fn map(self, f: f64, df: f64) -> Self {
        let mut g = self.g;
        for x in &mut g {
            *x *= df;
        }
        Self { v: f, g }
    }
}

impl<const K: usize> Add for D<K> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let mut g = self.g;
        for (x, y) in g.iter_mut().zip(o.g) {
            *x += y;
        }
        Self { v: self.v + o.v, g }
    }
}
impl<const K: usize> Sub for D<K> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        let mut g = self.g;
        for (x, y) in g.iter_mut().zip(o.g) {
            *x -= y;
        }
        Self { v: self.v - o.v, g }
    }
}
impl<const K: usize> Neg for D<K> {
    type Output = Self;
    fn neg(self) -> Self {
        self.map(-self.v, -1.0)
    }
}
impl<const K: usize> Mul for D<K> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let mut g = [0.0; K];
        for ((out, left), right) in g.iter_mut().zip(self.g).zip(o.g) {
            *out = left * o.v + self.v * right;
        }
        Self { v: self.v * o.v, g }
    }
}
impl<const K: usize> Div for D<K> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        let mut g = [0.0; K];
        for ((out, left), right) in g.iter_mut().zip(self.g).zip(o.g) {
            *out = (left - q * right) / o.v;
        }
        Self { v: q, g }
    }
}

fn k<const K: usize>(x: f64) -> D<K> {
    D::c(x)
}
fn exp<const K: usize>(x: D<K>) -> D<K> {
    let e = libm::exp(x.v);
    x.map(e, e)
}
fn sin<const K: usize>(x: D<K>) -> D<K> {
    x.map(libm::sin(x.v), libm::cos(x.v))
}
fn cos<const K: usize>(x: D<K>) -> D<K> {
    x.map(libm::cos(x.v), -libm::sin(x.v))
}
fn tan<const K: usize>(x: D<K>) -> D<K> {
    let t = libm::tan(x.v);
    x.map(t, 1.0 + t * t)
}
fn atan<const K: usize>(x: D<K>) -> D<K> {
    x.map(libm::atan(x.v), 1.0 / (1.0 + x.v * x.v))
}
/// Square root. At 0 the derivative is infinite and the caller gets `NotFinite` when it needs it.
fn sqrt<const K: usize>(x: D<K>) -> D<K> {
    let s = libm::sqrt(x.v);
    let d = if x.v > 0.0 { 0.5 / s } else { f64::INFINITY };
    x.map(s, d)
}
fn powi<const K: usize>(x: D<K>, n: u32) -> D<K> {
    let mut r = k(1.0);
    for _ in 0..n {
        r = r * x;
    }
    r
}
/// (exp(x) - 1)/x with the value 1 at 0 (a series for small x, so that the value and the derivative stay exact).
fn expm1_over_x<const K: usize>(x: D<K>) -> D<K> {
    let t = x.v;
    let (f, df) = if t.abs() < 1.0 / 1000.0 {
        // Series; the truncation error is below 1e-18.
        (
            1.0 + t * (0.5 + t * (1.0 / 6.0 + t * (1.0 / 24.0 + t * (1.0 / 120.0 + t / 720.0)))),
            0.5 + t * (1.0 / 3.0 + t * (1.0 / 8.0 + t * (1.0 / 30.0 + t / 144.0))),
        )
    } else {
        let m = libm::expm1(t);
        (m / t, (libm::exp(t) * t - m) / (t * t))
    };
    x.map(f, df)
}
/// The larger of a and a constant floor.
fn at_least_d<const K: usize>(a: D<K>, floor: f64) -> D<K> {
    if a.v < floor { k(floor) } else { a }
}

// ---------------------------------------------------------------------------------------------------------
// Checks

fn bad(argument: &'static str) -> Error {
    Error::OutOfRange { argument }
}
fn nonneg(x: f64, name: &'static str) -> Result<(), Error> {
    if x.is_finite() && x >= 0.0 {
        Ok(())
    } else {
        Err(bad(name))
    }
}
fn positive(x: f64, name: &'static str) -> Result<(), Error> {
    if x.is_finite() && x > 0.0 {
        Ok(())
    } else {
        Err(bad(name))
    }
}
fn angle(x: f64, name: &'static str) -> Result<(), Error> {
    if x.is_finite() && (0.0..FRAC_PI_2).contains(&x) {
        Ok(())
    } else {
        Err(bad(name))
    }
}
fn finite_d<const K: usize>(x: D<K>, name: &'static str) -> Result<D<K>, Error> {
    if x.v.is_finite() && x.g.iter().all(|g| g.is_finite()) {
        Ok(x)
    } else {
        Err(Error::NotFinite { argument: name })
    }
}

// ---------------------------------------------------------------------------------------------------------
// Result

/// The answer of a bearing capacity function: `q_ult` = c Nc Pc + q Nq Pq + 0.5 g B Ng Pg.
///
/// ```
/// use ricemath_geotech::bearing::general_bearing_capacity;
/// let r = general_bearing_capacity(0.0, 18.0, 18.0, 2.0, 30.0, 18.0, 15.0, 1.0, 1.0, 1.0).unwrap();
/// assert_eq!(r.q_ult, r.term_c + r.term_q + r.term_g);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bearing {
    /// Ultimate bearing capacity, Pa.
    pub q_ult: f64,
    /// Cohesion term c Nc Pc, Pa.
    pub term_c: f64,
    /// Surcharge term q Nq Pq, Pa.
    pub term_q: f64,
    /// Width term 0.5 g B Ng Pg, Pa.
    pub term_g: f64,
    /// Bearing capacity factor Nc.
    pub nc: f64,
    /// Bearing capacity factor Nq.
    pub nq: f64,
    /// Bearing capacity factor Ng.
    pub ng: f64,
    /// Product of the shape, depth, inclination, base and ground factors of the c term.
    pub pc: f64,
    /// The same for the q term.
    pub pq: f64,
    /// The same for the width term.
    pub pg: f64,
}

struct Out<const K: usize> {
    q: D<K>,
    tc: D<K>,
    tq: D<K>,
    tg: D<K>,
    n: [D<K>; 3],
    p: [D<K>; 3],
}

/// Combine the N values and the factors with the three inputs of the general form.
fn assemble<const K: usize>(
    c: D<K>,
    q: D<K>,
    gamma: D<K>,
    b: D<K>,
    n: [D<K>; 3],
    p: [D<K>; 3],
) -> Result<Out<K>, Error> {
    let tc = c * n[0] * p[0];
    let tq = q * n[1] * p[1];
    let tg = k::<K>(0.5) * gamma * b * n[2] * p[2];
    let total = tc + tq + tg;
    Ok(Out {
        q: finite_d(total, "q_ult")?,
        tc: finite_d(tc, "q_ult")?,
        tq: finite_d(tq, "q_ult")?,
        tg: finite_d(tg, "q_ult")?,
        n,
        p,
    })
}

fn plain(o: &Out<0>) -> Bearing {
    Bearing {
        q_ult: o.q.v,
        term_c: o.tc.v,
        term_q: o.tq.v,
        term_g: o.tg.v,
        nc: o.n[0].v,
        nq: o.n[1].v,
        ng: o.n[2].v,
        pc: o.p[0].v,
        pq: o.p[1].v,
        pg: o.p[2].v,
    }
}

fn consts<const IN: usize>(x: &[f64; IN]) -> [D<0>; IN] {
    x.map(D::c)
}

/// The common `_propagate`: `N` inputs with correlation, and `K - N` further variables (settings, independent).
fn run<const N: usize, const K: usize>(
    values: &[f64; K],
    std_devs: &[f64; K],
    correlation: Option<&[[f64; N]; N]>,
    names: &[&'static str; K],
    limits: &[(f64, f64); N],
    eval: fn(&[D<K>; K]) -> Result<Out<K>, Error>,
) -> Result<Propagated<f64, N>, UncertainError> {
    for (sd, name) in std_devs.iter().zip(names) {
        if !(sd.is_finite() && *sd >= 0.0) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let mut x = [D::<K>::c(0.0); K];
    for (i, (out, &value)) in x.iter_mut().zip(values).enumerate() {
        *out = D::var(value, i);
    }
    let out = eval(&x)?;
    let g = out.q.g;
    let mut var = variance(&g, std_devs, correlation);
    for (&gradient, &sd) in g.iter().zip(std_devs).skip(N) {
        var += (gradient * sd) * (gradient * sd);
    }
    let std_dev = libm::sqrt(var.max(0.0));
    if !std_dev.is_finite() {
        return Err(Error::NotFinite { argument: "result" }.into());
    }
    let mut warning = None;
    for (((&value, &sd), &(lo, hi)), &name) in
        values.iter().zip(std_devs).zip(limits).zip(names)
    {
        if value - 2.0 * sd < lo || value + 2.0 * sd > hi {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
            break;
        }
    }
    let mut gradient = [0.0; N];
    for (out, &derivative) in gradient.iter_mut().zip(&g) {
        *out = derivative;
    }
    Ok(Propagated {
        output: Uncertain {
            value: out.q.v,
            std_dev,
            warning,
        },
        gradient,
    })
}

/// Symmetric, unit diagonal, positive semidefinite (Cholesky with a tolerance).
fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let fail = |reason| UncertainError::BadCorrelation { reason };
    let tol = 1.0 / 1e9; // exact-ok: tolerance of a matrix test
    for (i, row) in r.iter().enumerate() {
        let diagonal = row.get(i).ok_or_else(|| fail("has a diagonal other than 1"))?;
        if (diagonal - 1.0).abs().partial_cmp(&tol).is_none_or(core::cmp::Ordering::is_gt) {
            return Err(fail("has a diagonal other than 1"));
        }
        for (&entry, other) in row.iter().zip(r).take(i) {
            let transpose = other.get(i).ok_or_else(|| fail("is not symmetric"))?;
            if (entry - transpose).abs().partial_cmp(&tol).is_none_or(core::cmp::Ordering::is_gt) {
                return Err(fail("is not symmetric"));
            }
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for (j, row) in r.iter().enumerate() {
        let (prior, rest) = l.split_at_mut(j);
        let (diagonal, following) = rest.split_first_mut().ok_or_else(|| fail("is not positive semidefinite"))?;
        let mut d = *row.get(j).ok_or_else(|| fail("has a diagonal other than 1"))?;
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
                if v.abs().partial_cmp(&tol).is_none_or(core::cmp::Ordering::is_gt) {
                    return Err(fail("is not positive semidefinite"));
                }
            }
        } else {
            let p = libm::sqrt(d);
            *diagonal.get_mut(j).ok_or_else(|| fail("is not positive semidefinite"))? = p;
            for (source, lower) in r.iter().skip(j + 1).zip(following) {
                let mut v = *source.get(j).ok_or_else(|| fail("is not symmetric"))?;
                for (&a, &b) in lower.iter().zip(diagonal.iter()).take(j) {
                    v -= a * b;
                }
                *lower.get_mut(j).ok_or_else(|| fail("is not positive semidefinite"))? = v / p;
            }
        }
    }
    Ok(())
}

/// Sum in the original row-major order, including zero correlations.
fn variance<const N: usize>(
    gradient: &[f64],
    std_devs: &[f64],
    correlation: Option<&[[f64; N]; N]>,
) -> f64 {
    let matrix = correlation.copied().unwrap_or_else(|| {
        core::array::from_fn(|i| core::array::from_fn(|j| f64::from(i == j)))
    });
    let mut var = 0.0;
    for ((&gi, &si), row) in gradient.iter().zip(std_devs).zip(matrix) {
        for ((&gj, &sj), r) in gradient.iter().zip(std_devs).zip(row) {
            var += gi * gj * si * sj * r;
        }
    }
    var
}

const POS: (f64, f64) = (0.0, f64::INFINITY);
const FRICTION: (f64, f64) = (0.0, FRAC_PI_2);

fn uncertain_of<const N: usize>(p: Propagated<f64, N>) -> Uncertain<f64> {
    p.output
}

// ---------------------------------------------------------------------------------------------------------
// Bearing capacity factors shared by Meyerhof and Hansen: Nq = Kp exp(pi tan phi), Kp = tan^2(pi/4 + phi/2).

/// Returns (Kp, Nq, Nc). Nc = (Nq - 1) cot(phi) is written without the cancellation at phi = 0:
/// Nc = 2 cos(phi) exp(x)/(1 - sin(phi)) + pi (exp(x) - 1)/x with x = pi tan(phi); Nc(0) = pi + 2.
fn n_meyerhof_hansen<const K: usize>(phi: D<K>) -> (D<K>, D<K>, D<K>) {
    let s = sin(phi);
    let one = k::<K>(1.0);
    let kp = (one + s) / (one - s);
    let x = k::<K>(PI) * tan(phi);
    let ex = exp(x);
    let nq = kp * ex;
    let nc = k::<K>(2.0) * cos(phi) * ex / (one - s) + k::<K>(PI) * expm1_over_x(x);
    (kp, nq, nc)
}

// ---------------------------------------------------------------------------------------------------------
// Terzaghi

/// The shape of the footing for the Terzaghi shape factors of Table 5-5.
///
/// ```
/// use ricemath_geotech::bearing::TerzaghiShape;
/// assert_ne!(TerzaghiShape::Continuous, TerzaghiShape::Square);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerzaghiShape {
    /// Strip: sc = sq = sg = 1.
    Continuous,
    /// Square: sc = 1.3, sq = 1, sg = 0.8.
    Square,
    /// Circle: sc = 1.3, sq = 1, sg = 0.6.
    Circular,
}

/// Interpolate ln Ng of the table at phi (rad). Between 0 and 2 degrees Ng is linear from 0.
/// Outside 0 to 50 degrees the last segment is extended (the `_u` form warns).
fn ng_terzaghi<const K: usize>(phi: D<K>, table: &UfcTable52) -> D<K> {
    let deg = phi * k::<K>(180.0 / PI);
    let nodes = &UfcTable52::DEGREES;
    let [first, second, ..] = *nodes;
    let [first_g, second_g, ..] = table.ng_terzaghi;
    let mut bounds = (first, second, first_g.value(), second_g.value());
    for (degrees, coefficients) in nodes.windows(2).zip(table.ng_terzaghi.windows(2)).skip(1) {
        let ([start, end], [g0, g1]) = (degrees, coefficients) else { continue };
        if deg.v >= f64::from(*start) {
            bounds = (*start, *end, g0.value(), g1.value());
        } else {
            break;
        }
    }
    let (d0, d1, g0, g1) = bounds;
    let (d0, d1) = (f64::from(d0), f64::from(d1));
    let t = (deg - k::<K>(d0)) / k::<K>(d1 - d0);
    if g0 <= 0.0 {
        return k::<K>(g1) * t;
    }
    exp(k::<K>(libm::log(g0)) + t * k::<K>(libm::log(g1) - libm::log(g0)))
}

const TERZAGHI_IN: usize = 6;

/// Inputs: c, q, gamma, b, phi and the local shear fraction (last).
fn eval_terzaghi<const K: usize>(
    x: &[D<K>; TERZAGHI_IN],
    shape: TerzaghiShape,
    local: bool,
    table: &UfcTable52,
) -> Result<Out<K>, Error> {
    nonneg(x[0].v, "c")?;
    nonneg(x[1].v, "q")?;
    nonneg(x[2].v, "gamma")?;
    positive(x[3].v, "b")?;
    angle(x[4].v, "phi")?;
    if !(x[5].v.is_finite() && x[5].v > 0.0 && x[5].v <= 1.0) {
        return Err(bad("local_shear_fraction"));
    }
    let (c, phi) = if local {
        (x[5] * x[0], atan(x[5] * tan(x[4])))
    } else {
        (x[0], x[4])
    };
    let one = k::<K>(1.0);
    // Nq = exp(2 (3 pi/4 - phi/2) tan phi)/(2 cos^2(pi/4 + phi/2)); 2 cos^2(pi/4 + phi/2) = 1 - sin(phi).
    let w = k::<K>(3.0 * FRAC_PI_2) - phi; // exact-ok: 2 (3 pi/4 - phi/2) = 3 pi/2 - phi
    let a = w * tan(phi);
    let den = one - sin(phi);
    let nq = exp(a) / den;
    // Nc = (Nq - 1) cot(phi) = (w (exp(a) - 1)/a + cos(phi))/(1 - sin(phi)); Nc(0) = 3 pi/2 + 1.
    let nc = (w * expm1_over_x(a) + cos(phi)) / den;
    let ng = ng_terzaghi(phi, table);
    let (sc, sg) = match shape {
        TerzaghiShape::Continuous => (1.0, 1.0),
        TerzaghiShape::Square => (ratio(13, 10), ratio(4, 5)),
        TerzaghiShape::Circular => (ratio(13, 10), ratio(3, 5)),
    };
    assemble(c, x[1], x[2], x[3], [nc, nq, ng], [k(sc), one, k(sg)])
}

fn terzaghi_run(
    s: &Settings,
    t: &UfcTable52,
    v: [f64; 5],
    shape: TerzaghiShape,
    local: bool,
) -> Result<Out<0>, Error> {
    let x = consts(&[v[0], v[1], v[2], v[3], v[4], s.local_shear_fraction.value()]);
    eval_terzaghi::<0>(&x, shape, local, t)
}

/// Terzaghi (1943) bearing capacity with the default settings and the printed Table 5-2.
///
/// `c` (Pa), `q` surcharge at the base (Pa), `gamma` unit weight for the width term (N/m^3), `b` width (m),
/// `phi` friction angle (rad, 0 up to, not including, pi/2). `local_shear` applies c and tan(phi) times the
/// setting `local_shear_fraction`. Ng is interpolated in ln Ng from Table 5-2 (set `ufc_table_5_2`).
///
/// # Errors
/// `OutOfRange` for an argument outside its range, `NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_geotech::bearing::{terzaghi_bearing_capacity, TerzaghiShape};
/// let r = terzaghi_bearing_capacity(0.0, 18.0e3, 18.0e3, 2.0, 30f64.to_radians(), TerzaghiShape::Continuous, false).unwrap();
/// assert!((r.nq - 22.4557416185).abs() < 1e-9);
/// ```
pub fn terzaghi_bearing_capacity(
    c: f64,
    q: f64,
    gamma: f64,
    b: f64,
    phi: f64,
    shape: TerzaghiShape,
    local_shear: bool,
) -> Result<Bearing, Error> {
    terzaghi_bearing_capacity_with(&Settings::DEFAULT, c, q, gamma, b, phi, shape, local_shear)
}

/// The same with the settings of the caller (`local_shear_fraction`).
///
/// # Errors
/// As the plain call.
pub fn terzaghi_bearing_capacity_with(
    settings: &Settings,
    c: f64,
    q: f64,
    gamma: f64,
    b: f64,
    phi: f64,
    shape: TerzaghiShape,
    local_shear: bool,
) -> Result<Bearing, Error> {
    let t = UfcTable52::UFC_TABLE_5_2;
    Ok(plain(&terzaghi_run(
        settings,
        &t,
        [c, q, gamma, b, phi],
        shape,
        local_shear,
    )?))
}

/// The same with a set of Table 5-2 of the caller.
///
/// # Errors
/// As the plain call.
#[expect(
    clippy::too_many_arguments,
    reason = "The established public signature requires these independent inputs and must remain compatible."
)]
pub fn terzaghi_bearing_capacity_table(
    settings: &Settings,
    table: &UfcTable52,
    c: f64,
    q: f64,
    gamma: f64,
    b: f64,
    phi: f64,
    shape: TerzaghiShape,
    local_shear: bool,
) -> Result<Bearing, Error> {
    Ok(plain(&terzaghi_run(
        settings,
        table,
        [c, q, gamma, b, phi],
        shape,
        local_shear,
    )?))
}

/// The same as [`terzaghi_bearing_capacity_table`] with a standard deviation for each of the five inputs
/// `inputs = [c, q, gamma, b, phi]`.
///
/// The ten results are in the order of the fields of [`Bearing`]: `q_ult`, `term_c`, `term_q`, `term_g`,
/// `nc`, `nq`, `ng`, `pc`, `pq`, `pg`. Each value is the plain result bit for bit. The inputs are independent;
/// the first-order slopes are central differences (`numeric_slope`), and a corner of the table gives
/// `Unavailable` instead of a wrong number. The standard deviations of `local_shear_fraction` and of the nodes
/// of the table are not part of this form (use [`terzaghi_bearing_capacity_u`] for the printed table). A
/// friction angle outside the range of the table gives the warning `outside_calibration` for `phi`.
///
/// # Errors
/// As the plain call; `Unavailable` when a result has no single finite slope.
///
/// ```
/// use ricemath_geotech::bearing::{terzaghi_bearing_capacity_table_u, TerzaghiShape};
/// use ricemath_geotech::settings::{Settings, UfcTable52};
/// use ricemath_geotech::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = terzaghi_bearing_capacity_table_u(
///     &Settings::DEFAULT, &UfcTable52::UFC_TABLE_5_2,
///     [m(0.0, 0.0), m(18.0e3, 1.0e3), m(18.0e3, 0.0), m(2.0, 0.1), m(0.5, 0.0)],
///     TerzaghiShape::Continuous, false,
/// ).unwrap();
/// assert!(r[0].std_dev > 0.0);
/// ```
pub fn terzaghi_bearing_capacity_table_u(
    settings: &Settings,
    table: &UfcTable52,
    inputs: [Measured<f64>; 5],
    shape: TerzaghiShape,
    local_shear: bool,
) -> Result<[Uncertain<f64>; 10], UncertainError> {
    let a = inputs;
    let x = a.map(|m| m.value());
    let u = a.map(|m| m.std_dev());
    let plain_value = terzaghi_bearing_capacity_table(
        settings,
        table,
        x[0],
        x[1],
        x[2],
        x[3],
        x[4],
        shape,
        local_shear,
    )?;
    let fields = |r: &Bearing| {
        [
            r.q_ult, r.term_c, r.term_q, r.term_g, r.nc, r.nq, r.ng, r.pc, r.pq, r.pg,
        ]
    };
    let f = |v: &[f64; 5]| {
        terzaghi_run(settings, table, *v, shape, local_shear)
            .ok()
            .map(|o| fields(&plain(&o)))
    };
    let names = ["c", "q", "gamma", "b", "phi"];
    let (s, mut warning) = numeric_slope::std_devs(f, &names, &x, &u)?;
    if x[4] < table.valid_min_phi || x[4] > table.valid_max_phi {
        warning = Some(Warning {
            kind: WarningKind::OutsideCalibration,
            input: "phi",
        });
    }
    let mut i = 0;
    Ok(fields(&plain_value).map(|value| {
        let std_dev = s.get(i).copied().unwrap_or(0.0);
        i += 1;
        Uncertain {
            value,
            std_dev,
            warning,
        }
    }))
}

/// The low-level form for `q_ult`: correlated inputs and the gradient (c, q, gamma, b, phi). The standard
/// deviation of `local_shear_fraction` and of the coefficients of the table are part of the result only
/// through `local_shear_fraction` (the table has no standard deviation). A friction angle above 50 degrees
/// gives the warning `outside_calibration` for `phi`.
///
/// # Errors
/// As the plain call, `BadStdDev` and `BadCorrelation`.
pub fn terzaghi_bearing_capacity_propagate(
    settings: &Settings,
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
    shape: TerzaghiShape,
    local_shear: bool,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let v = [
        values[0],
        values[1],
        values[2],
        values[3],
        values[4],
        settings.local_shear_fraction.value(),
    ];
    let sd = [
        std_devs[0],
        std_devs[1],
        std_devs[2],
        std_devs[3],
        std_devs[4],
        settings.local_shear_fraction.std_dev(),
    ];
    let names = ["c", "q", "gamma", "b", "phi", "local_shear_fraction"];
    let limits = [POS, POS, POS, (f64::MIN_POSITIVE, f64::INFINITY), FRICTION];
    // The seam rule of spec/uncertainty.md is not applied here: see the expansion note.
    let eval = match (shape, local_shear) {
        (TerzaghiShape::Continuous, false) => |x: &[D<6>; 6]| {
            eval_terzaghi(
                x,
                TerzaghiShape::Continuous,
                false,
                &UfcTable52::UFC_TABLE_5_2,
            )
        },
        (TerzaghiShape::Continuous, true) => |x: &[D<6>; 6]| {
            eval_terzaghi(
                x,
                TerzaghiShape::Continuous,
                true,
                &UfcTable52::UFC_TABLE_5_2,
            )
        },
        (TerzaghiShape::Square, false) => |x: &[D<6>; 6]| {
            eval_terzaghi(x, TerzaghiShape::Square, false, &UfcTable52::UFC_TABLE_5_2)
        },
        (TerzaghiShape::Square, true) => |x: &[D<6>; 6]| {
            eval_terzaghi(x, TerzaghiShape::Square, true, &UfcTable52::UFC_TABLE_5_2)
        },
        (TerzaghiShape::Circular, false) => |x: &[D<6>; 6]| {
            eval_terzaghi(
                x,
                TerzaghiShape::Circular,
                false,
                &UfcTable52::UFC_TABLE_5_2,
            )
        },
        (TerzaghiShape::Circular, true) => |x: &[D<6>; 6]| {
            eval_terzaghi(x, TerzaghiShape::Circular, true, &UfcTable52::UFC_TABLE_5_2)
        },
    };
    let mut p = run::<5, 6>(&v, &sd, correlation, &names, &limits, eval)?;
    if p.output.warning.is_none() {
        let t = UfcTable52::UFC_TABLE_5_2;
        if values[4] < t.valid_min_phi || values[4] > t.valid_max_phi {
            p.output.warning = Some(Warning {
                kind: WarningKind::OutsideCalibration,
                input: "phi",
            });
        }
    }
    Ok(p)
}

/// The same with a standard deviation for each input and for `local_shear_fraction`; the result is `q_ult`.
///
/// # Errors
/// As the `_propagate` form.
pub fn terzaghi_bearing_capacity_u(
    settings: &Settings,
    c: Measured<f64>,
    q: Measured<f64>,
    gamma: Measured<f64>,
    b: Measured<f64>,
    phi: Measured<f64>,
    shape: TerzaghiShape,
    local_shear: bool,
) -> Result<Uncertain<f64>, UncertainError> {
    let v = [c.value(), q.value(), gamma.value(), b.value(), phi.value()];
    let s = [
        c.std_dev(),
        q.std_dev(),
        gamma.std_dev(),
        b.std_dev(),
        phi.std_dev(),
    ];
    Ok(uncertain_of(terzaghi_bearing_capacity_propagate(
        settings,
        &v,
        &s,
        None,
        shape,
        local_shear,
    )?))
}

// ---------------------------------------------------------------------------------------------------------
// Meyerhof

const MEYERHOF_IN: usize = 8;

/// Inputs: c, q, gamma, b, l, df, phi, theta (load inclination, rad).
fn eval_meyerhof<const K: usize>(x: &[D<K>; MEYERHOF_IN]) -> Result<Out<K>, Error> {
    nonneg(x[0].v, "c")?;
    nonneg(x[1].v, "q")?;
    nonneg(x[2].v, "gamma")?;
    positive(x[3].v, "b")?;
    if x[4].v.is_nan() || x[4].v < x[3].v {
        return Err(bad("l"));
    }
    nonneg(x[5].v, "df")?;
    angle(x[6].v, "phi")?;
    angle(x[7].v, "theta")?;
    let (b, l, df, phi, theta) = (x[3], x[4], x[5], x[6], x[7]);
    if phi.v > 0.0 && theta.v > phi.v {
        return Err(bad("theta"));
    }
    let one = k::<K>(1.0);
    let (nc, nq, ng, mut sc, mut sq, dc, dq, ig);
    let kk = df / b;
    let br = if l.v.is_infinite() { k(0.0) } else { b / l };
    let inclined = theta.v > 0.0;
    let ic = powi(one - k::<K>(2.0 / PI) * theta, 2); // exact-ok: 2/pi is the angle scale of Table 5-6
    if phi.v == 0.0 {
        // Table 5-6, undrained column: Nc = pi + 2 (5.14), Nq = 1, Ng = 0.
        let (_, _, ncv) = n_meyerhof_hansen(phi);
        nc = ncv;
        nq = one;
        ng = k::<K>(0.0);
        sc = one + k::<K>(ratio(1, 5)) * br;
        sq = one;
        dc = one + k::<K>(ratio(1, 5)) * kk;
        dq = one;
        ig = one;
    } else {
        let (kp, nqv, ncv) = n_meyerhof_hansen(phi);
        nc = ncv;
        nq = nqv;
        ng = (nq - one) * tan(k::<K>(ratio(7, 5)) * phi);
        let r = sqrt(kp);
        sc = one + k::<K>(ratio(1, 5)) * br * kp;
        sq = one + k::<K>(ratio(1, 10)) * br * kp;
        dc = one + k::<K>(ratio(1, 5)) * kk * r;
        dq = one + k::<K>(ratio(1, 10)) * kk * r;
        ig = powi(one - theta / phi, 2);
    }
    let sg = sq;
    if inclined {
        // Table 5-6, note A: no shape factors together with an inclined load.
        sc = one;
        sq = one;
    }
    let sg = if inclined { one } else { sg };
    let (pc, pq, pg) = if inclined {
        (sc * dc * ic, sq * dq * ic, sg * dq * ig)
    } else {
        (sc * dc, sq * dq, sg * dq)
    };
    assemble(x[0], x[1], x[2], b, [nc, nq, ng], [pc, pq, pg])
}

/// Meyerhof (1963) bearing capacity (Table 5-6).
///
/// `c`, `q` (Pa), `gamma` (N/m^3), `b` width and `l` length (m, `l >= b`), `df` depth (m), `phi` friction angle
/// (rad), `theta` load inclination atan(H/V) (rad, at most `phi` when `phi > 0`). phi = 0 is the undrained
/// column; phi > 0 uses the column "phi' > 10 degrees" of the table (the table prints no column for 0 to 10
/// degrees). With `theta > 0` the shape factors are 1 (note A of the table).
///
/// # Errors
/// `OutOfRange` for an argument outside its range, `NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_geotech::bearing::meyerhof_bearing_capacity;
/// let r = meyerhof_bearing_capacity(0.0, 18.0e3, 18.0e3, 2.0, 2.0, 0.0, 30f64.to_radians(), 0.0).unwrap();
/// assert!((r.ng - 15.668040821).abs() < 1e-8);
/// ```
pub fn meyerhof_bearing_capacity(
    c: f64,
    q: f64,
    gamma: f64,
    b: f64,
    l: f64,
    df: f64,
    phi: f64,
    theta: f64,
) -> Result<Bearing, Error> {
    let x = consts(&[c, q, gamma, b, l, df, phi, theta]);
    Ok(plain(&eval_meyerhof::<0>(&x)?))
}

/// The low-level form for `q_ult`: correlated inputs and the gradient (c, q, gamma, b, l, df, phi, theta).
///
/// # Errors
/// As the plain call, `BadStdDev` and `BadCorrelation`.
pub fn meyerhof_bearing_capacity_propagate(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
) -> Result<Propagated<f64, 8>, UncertainError> {
    let names = ["c", "q", "gamma", "b", "l", "df", "phi", "theta"];
    let limits = [
        POS,
        POS,
        POS,
        (f64::MIN_POSITIVE, f64::INFINITY),
        (f64::MIN_POSITIVE, f64::INFINITY),
        POS,
        FRICTION,
        FRICTION,
    ];
    run::<8, 8>(
        values,
        std_devs,
        correlation,
        &names,
        &limits,
        eval_meyerhof::<8>,
    )
}

/// The same with a standard deviation for each input; the result is `q_ult`.
///
/// # Errors
/// As the `_propagate` form.
pub fn meyerhof_bearing_capacity_u(
    c: Measured<f64>,
    q: Measured<f64>,
    gamma: Measured<f64>,
    b: Measured<f64>,
    l: Measured<f64>,
    df: Measured<f64>,
    phi: Measured<f64>,
    theta: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let a = [c, q, gamma, b, l, df, phi, theta];
    let v = a.map(|m| m.value());
    let s = a.map(|m| m.std_dev());
    Ok(uncertain_of(meyerhof_bearing_capacity_propagate(
        &v, &s, None,
    )?))
}

// ---------------------------------------------------------------------------------------------------------
// Brinch Hansen

const HANSEN_IN: usize = 12;

/// Inputs: c, q, gamma, b, l, df, phi, v, h, ca, eta (base tilt), beta (ground slope).
/// The horizontal load H acts along the dimension `b`; for H along `l` give the two dimensions swapped.
fn validate_hansen<const K: usize>(x: &[D<K>; HANSEN_IN]) -> Result<(), Error> {
    nonneg(x[0].v, "c")?;
    nonneg(x[1].v, "q")?;
    nonneg(x[2].v, "gamma")?;
    positive(x[3].v, "b")?;
    if x[4].v.is_nan() || x[4].v <= 0.0 {
        return Err(bad("l"));
    }
    nonneg(x[5].v, "df")?;
    angle(x[6].v, "phi")?;
    positive(x[7].v, "v")?;
    nonneg(x[8].v, "h")?;
    nonneg(x[9].v, "ca")?;
    angle(x[10].v, "eta")?;
    angle(x[11].v, "beta")
}

fn eval_hansen<const K: usize>(x: &[D<K>; HANSEN_IN]) -> Result<Out<K>, Error> {
    validate_hansen(x)?;
    let (b, l, df, phi, v, h, ca, eta, beta) =
        (x[3], x[4], x[5], x[6], x[7], x[8], x[9], x[10], x[11]);
    let one = k::<K>(1.0);
    // A strip has `l` infinite: B/L is 0 and the loads and the area are for one metre of length.
    let strip = l.v.is_infinite();
    let area = if strip { b } else { b * l };
    let br = if strip { k(0.0) } else { b / l };
    // k = Df/B for Df/B < 1, atan(Df/B) in radians otherwise (printed form; the two meet with a step at 1).
    let ratio_db = df / b;
    let kk = if ratio_db.v < 1.0 {
        ratio_db
    } else {
        atan(ratio_db)
    };
    let half = k::<K>(ratio(1, 2));
    if phi.v == 0.0 {
        // Table 5-7: Nc = pi + 2, Nq = 1; the lumped factor of the c term is additive (Eq. 5-21).
        let nc = k::<K>(PI + 2.0);
        let ic = if h.v > 0.0 {
            if (area.v * ca.v).partial_cmp(&h.v).is_none_or(core::cmp::Ordering::is_lt) {
                return Err(bad("h"));
            }
            half - half * sqrt(one - h / (area * ca))
        } else {
            k::<K>(0.0)
        };
        let fifth = k::<K>(ratio(1, 5));
        let sc = if h.v > 0.0 {
            fifth * ic * br
        } else {
            fifth * br
        };
        let dc = k::<K>(ratio(2, 5)) * kk;
        let scale = k::<K>(FRAC_PI_2 + 1.0);
        let psi = one + sc + dc - ic - eta / scale - beta / scale;
        return assemble(x[0], x[1], x[2], b, [nc, one, k(0.0)], [psi, one, one]);
    }
    let (_, nq, nc) = n_meyerhof_hansen(phi);
    let tanp = tan(phi);
    let sinp = sin(phi);
    let ng = k::<K>(ratio(3, 2)) * (nq - one) * tanp;
    // Inclined load (Table 5-8), H along b.
    let den = v + area * ca / tanp;
    let hr = h / den;
    let base_q = one - half * hr;
    let base_g = one - (k::<K>(ratio(7, 10)) - eta / k::<K>(ratio(5, 2) * PI)) * hr;
    if !(base_q.v > 0.0 && base_g.v >= 0.0) {
        return Err(bad("h"));
    }
    let iq = powi(base_q, 5);
    let ig = powi(base_g, 5);
    let ic = (iq * nq - one) / (nq - one);
    // Shape.
    let sc = one + br * (nq / nc) * cos(phi) * ic;
    let sq = one + sinp * br * iq;
    let sg = at_least_d(one - k::<K>(ratio(2, 5)) * br * ig, ratio(3, 5));
    // Depth.
    let t = one - sinp;
    let t2 = t * t;
    let dc = one + kk * t2 * (nq / nc);
    let dq = one + k::<K>(2.0) * kk * tanp * t2;
    // Base and ground.
    let bq = exp(-(k::<K>(2.0) * eta * tanp));
    let bg = exp(-(k::<K>(ratio(27, 10)) * eta * tanp));
    let gq = powi(one - half * tan(beta), 5);
    if gq.v <= 0.0 {
        return Err(bad("beta"));
    }
    assemble(
        x[0],
        x[1],
        x[2],
        b,
        [nc, nq, ng],
        [sc * dc * ic, sq * dq * iq * bq * gq, sg * ig * bg * gq],
    )
}

/// Brinch Hansen (1970) bearing capacity (Tables 5-7 and 5-8, Eq. 5-15 to 5-21).
///
/// `c`, `q` (Pa), `gamma` (N/m^3), `b` and `l` (m; `l` = infinity is a strip, with the loads for one metre of length), `df` depth (m), `phi` (rad; 0 is the undrained branch with
/// the additive factor of Eq. 5-21), `v` vertical and `h` horizontal load (N), `ca` base adhesion (Pa),
/// `eta` base tilt and `beta` ground slope (rad). The horizontal load acts along `b`; to check the other
/// direction give `b` and `l` swapped. Pass `df = 0` for no depth factor. The c factors of Table 5-8 come from the
/// correspondence formula; base and ground factors for the c term are not provided (1).
///
/// # Errors
/// `OutOfRange` for an argument outside its range, `NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_geotech::bearing::hansen_bearing_capacity;
/// let r = hansen_bearing_capacity(0.0, 18.0e3, 18.0e3, 2.0, f64::INFINITY, 0.0, 30f64.to_radians(), 1.0, 0.0, 0.0, 0.0, 0.0).unwrap();
/// assert!((r.q_ult - 602.47685006e3).abs() < 1e-4);
/// ```
#[expect(
    clippy::too_many_arguments,
    reason = "The established public signature requires these independent inputs and must remain compatible."
)]
pub fn hansen_bearing_capacity(
    c: f64,
    q: f64,
    gamma: f64,
    b: f64,
    l: f64,
    df: f64,
    phi: f64,
    v: f64,
    h: f64,
    ca: f64,
    eta: f64,
    beta: f64,
) -> Result<Bearing, Error> {
    let x = consts(&[c, q, gamma, b, l, df, phi, v, h, ca, eta, beta]);
    Ok(plain(&eval_hansen::<0>(&x)?))
}

/// The low-level form for `q_ult`: correlated inputs and the gradient (c, q, gamma, b, l, df, phi, v, h, ca, eta, beta).
///
/// # Errors
/// As the plain call, `BadStdDev` and `BadCorrelation`.
pub fn hansen_bearing_capacity_propagate(
    values: &[f64; 12],
    std_devs: &[f64; 12],
    correlation: Option<&[[f64; 12]; 12]>,
) -> Result<Propagated<f64, 12>, UncertainError> {
    let names = [
        "c", "q", "gamma", "b", "l", "df", "phi", "v", "h", "ca", "eta", "beta",
    ];
    let pos = (f64::MIN_POSITIVE, f64::INFINITY);
    let limits = [
        POS, POS, POS, pos, pos, POS, FRICTION, pos, POS, POS, FRICTION, FRICTION,
    ];
    run::<12, 12>(
        values,
        std_devs,
        correlation,
        &names,
        &limits,
        eval_hansen::<12>,
    )
}

/// The same with a standard deviation for each input; the result is `q_ult`.
///
/// # Errors
/// As the `_propagate` form.
#[expect(
    clippy::too_many_arguments,
    reason = "The established public signature requires these independent inputs and must remain compatible."
)]
pub fn hansen_bearing_capacity_u(
    c: Measured<f64>,
    q: Measured<f64>,
    gamma: Measured<f64>,
    b: Measured<f64>,
    l: Measured<f64>,
    df: Measured<f64>,
    phi: Measured<f64>,
    v: Measured<f64>,
    h: Measured<f64>,
    ca: Measured<f64>,
    eta: Measured<f64>,
    beta: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let a = [c, q, gamma, b, l, df, phi, v, h, ca, eta, beta];
    let vv = a.map(|m| m.value());
    let s = a.map(|m| m.std_dev());
    Ok(uncertain_of(hansen_bearing_capacity_propagate(
        &vv, &s, None,
    )?))
}

// ---------------------------------------------------------------------------------------------------------
// General form

const GENERAL_IN: usize = 10;

/// Inputs: c, q, gamma, b, nc, nq, ng, pc, pq, pg.
fn eval_general<const K: usize>(x: &[D<K>; GENERAL_IN]) -> Result<Out<K>, Error> {
    let names = ["c", "q", "gamma", "b", "nc", "nq", "ng", "pc", "pq", "pg"];
    for (i, (value, n)) in x.iter().zip(names).enumerate() {
        if i == 3 {
            positive(value.v, n)?;
        } else {
            nonneg(value.v, n)?;
        }
    }
    assemble(
        x[0],
        x[1],
        x[2],
        x[3],
        [x[4], x[5], x[6]],
        [x[7], x[8], x[9]],
    )
}

/// General form `q_ult` = c Nc Pc + q Nq Pq + 0.5 g B Ng Pg for a method that is not in the library: the caller
/// gives the three N values and the three products P of the factors. All arguments are at least 0 and `b` is
/// above 0.
///
/// # Errors
/// `OutOfRange` for an argument outside its range, `NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_geotech::bearing::general_bearing_capacity;
/// let r = general_bearing_capacity(10.0e3, 20.0e3, 18.0e3, 2.0, 30.0, 18.0, 15.0, 1.0, 1.0, 1.0).unwrap();
/// assert_eq!(r.term_c, 300.0e3);
/// ```
#[expect(
    clippy::too_many_arguments,
    reason = "The established public signature requires these independent inputs and must remain compatible."
)]
pub fn general_bearing_capacity(
    c: f64,
    q: f64,
    gamma: f64,
    b: f64,
    nc: f64,
    nq: f64,
    ng: f64,
    pc: f64,
    pq: f64,
    pg: f64,
) -> Result<Bearing, Error> {
    let x = consts(&[c, q, gamma, b, nc, nq, ng, pc, pq, pg]);
    Ok(plain(&eval_general::<0>(&x)?))
}

/// The low-level form for `q_ult`: correlated inputs and the gradient (c, q, gamma, b, nc, nq, ng, pc, pq, pg).
///
/// # Errors
/// As the plain call, `BadStdDev` and `BadCorrelation`.
pub fn general_bearing_capacity_propagate(
    values: &[f64; 10],
    std_devs: &[f64; 10],
    correlation: Option<&[[f64; 10]; 10]>,
) -> Result<Propagated<f64, 10>, UncertainError> {
    let names = ["c", "q", "gamma", "b", "nc", "nq", "ng", "pc", "pq", "pg"];
    let limits = [
        POS,
        POS,
        POS,
        (f64::MIN_POSITIVE, f64::INFINITY),
        POS,
        POS,
        POS,
        POS,
        POS,
        POS,
    ];
    run::<10, 10>(
        values,
        std_devs,
        correlation,
        &names,
        &limits,
        eval_general::<10>,
    )
}

/// The same with a standard deviation for each input; the result is `q_ult`.
///
/// # Errors
/// As the `_propagate` form.
#[expect(
    clippy::too_many_arguments,
    reason = "The established public signature requires these independent inputs and must remain compatible."
)]
pub fn general_bearing_capacity_u(
    c: Measured<f64>,
    q: Measured<f64>,
    gamma: Measured<f64>,
    b: Measured<f64>,
    nc: Measured<f64>,
    nq: Measured<f64>,
    ng: Measured<f64>,
    pc: Measured<f64>,
    pq: Measured<f64>,
    pg: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let a = [c, q, gamma, b, nc, nq, ng, pc, pq, pg];
    let v = a.map(|m| m.value());
    let s = a.map(|m| m.std_dev());
    Ok(uncertain_of(general_bearing_capacity_propagate(
        &v, &s, None,
    )?))
}

// ---------------------------------------------------------------------------------------------------------
// Groundwater (derived from hydrostatic pressure)

/// The surcharge and the unit weight for the width term after the groundwater correction.
///
/// ```
/// use ricemath_geotech::bearing::groundwater_bearing_correction;
/// let r = groundwater_bearing_correction(18.0e3, 20.0e3, 1.0, 2.0, 10.0).unwrap();
/// assert_eq!(r.weight, 18.0e3);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundwaterCorrection {
    /// Surcharge at the base, Pa.
    pub surcharge: f64,
    /// Unit weight for the width term, N/m^3.
    pub weight: f64,
}

/// Inputs: gamma, `gamma_sat`, df, b, dw, and the unit weight of water (last).
fn eval_groundwater<const K: usize>(x: &[D<K>; 6]) -> Result<[D<K>; 2], Error> {
    positive(x[0].v, "gamma")?;
    positive(x[5].v, "unit_weight_water")?;
    if !(x[1].v.is_finite() && x[1].v > x[5].v) {
        return Err(bad("gamma_sat"));
    }
    nonneg(x[2].v, "df")?;
    positive(x[3].v, "b")?;
    nonneg(x[4].v, "dw")?;
    let (gamma, gsat, df, b, dw, gw) = (x[0], x[1], x[2], x[3], x[4], x[5]);
    let buoyant = gsat - gw;
    let out = if dw.v <= df.v {
        [gamma * dw + buoyant * (df - dw), buoyant]
    } else if dw.v < df.v + b.v {
        [gamma * df, buoyant + (dw - df) / b * (gamma - buoyant)]
    } else {
        [gamma * df, gamma]
    };
    Ok([finite_d(out[0], "surcharge")?, finite_d(out[1], "weight")?])
}

/// Groundwater correction for a drained analysis with the default unit weight of water.
///
/// `gamma` unit weight above the water, `gamma_sat` saturated unit weight (N/m^3), `df` depth of the base,
/// `b` width, `dw` depth of the water table below the ground (m). Water above the base: the surcharge uses
/// the buoyant weight below the water and the width term the buoyant weight. Water between the base and `b`
/// below it: the width term uses g' + (dw - Df)/B (g - g'). Deeper: no change.
///
/// # Errors
/// `OutOfRange` for an argument outside its range (`gamma_sat` must be above the unit weight of water).
pub fn groundwater_bearing_correction(
    gamma: f64,
    gamma_sat: f64,
    df: f64,
    b: f64,
    dw: f64,
) -> Result<GroundwaterCorrection, Error> {
    groundwater_bearing_correction_with(&Settings::DEFAULT, gamma, gamma_sat, df, b, dw)
}

/// The same with the settings of the caller (`unit_weight_water`).
///
/// # Errors
/// As the plain call.
pub fn groundwater_bearing_correction_with(
    settings: &Settings,
    gamma: f64,
    gamma_sat: f64,
    df: f64,
    b: f64,
    dw: f64,
) -> Result<GroundwaterCorrection, Error> {
    let x = consts(&[
        gamma,
        gamma_sat,
        df,
        b,
        dw,
        settings.unit_weight_water.value(),
    ]);
    let r = eval_groundwater::<0>(&x)?;
    Ok(GroundwaterCorrection {
        surcharge: r[0].v,
        weight: r[1].v,
    })
}

/// Both outputs of the groundwater correction with their standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundwaterPropagated {
    /// The surcharge with the gradient over (gamma, `gamma_sat`, df, b, dw).
    pub surcharge: Propagated<f64, 5>,
    /// The unit weight for the width term with its gradient.
    pub weight: Propagated<f64, 5>,
}

/// The low-level form: correlated inputs, the gradient of each output, and the standard deviation of
/// `unit_weight_water`.
///
/// # Errors
/// As the plain call, `BadStdDev` and `BadCorrelation`.
pub fn groundwater_bearing_correction_propagate(
    settings: &Settings,
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<GroundwaterPropagated, UncertainError> {
    let v = [
        values[0],
        values[1],
        values[2],
        values[3],
        values[4],
        settings.unit_weight_water.value(),
    ];
    let sd = [
        std_devs[0],
        std_devs[1],
        std_devs[2],
        std_devs[3],
        std_devs[4],
        settings.unit_weight_water.std_dev(),
    ];
    let names = ["gamma", "gamma_sat", "df", "b", "dw", "unit_weight_water"];
    let limits = [
        (f64::MIN_POSITIVE, f64::INFINITY),
        (f64::MIN_POSITIVE, f64::INFINITY),
        POS,
        (f64::MIN_POSITIVE, f64::INFINITY),
        POS,
    ];
    let one = |i: usize| -> Result<Propagated<f64, 5>, UncertainError> {
        let eval: fn(&[D<6>; 6]) -> Result<Out<6>, Error> = if i == 0 {
            |x| gw_out(x, 0)
        } else {
            |x| gw_out(x, 1)
        };
        run::<5, 6>(&v, &sd, correlation, &names, &limits, eval)
    };
    Ok(GroundwaterPropagated {
        surcharge: one(0)?,
        weight: one(1)?,
    })
}

fn gw_out(x: &[D<6>; 6], i: usize) -> Result<Out<6>, Error> {
    let r = eval_groundwater::<6>(x)?;
    let z = k::<6>(0.0);
    Ok(Out {
        q: if i == 0 { r[0] } else { r[1] },
        tc: z,
        tq: z,
        tg: z,
        n: [z; 3],
        p: [z; 3],
    })
}

/// The same with a standard deviation for each input and for the unit weight of water.
///
/// # Errors
/// As the `_propagate` form.
pub fn groundwater_bearing_correction_u(
    settings: &Settings,
    gamma: Measured<f64>,
    gamma_sat: Measured<f64>,
    df: Measured<f64>,
    b: Measured<f64>,
    dw: Measured<f64>,
) -> Result<(Uncertain<f64>, Uncertain<f64>), UncertainError> {
    let a = [gamma, gamma_sat, df, b, dw];
    let p = groundwater_bearing_correction_propagate(
        settings,
        &a.map(|m| m.value()),
        &a.map(|m| m.std_dev()),
        None,
    )?;
    Ok((p.surcharge.output, p.weight.output))
}

// ---------------------------------------------------------------------------------------------------------
// Effective footing and the factor of safety

/// The effective dimensions of an eccentrically loaded footing (Eq. 5-8, 5-9).
///
/// ```
/// use ricemath_geotech::bearing::effective_footing;
/// let f = effective_footing(2.0, 3.0, 0.2, 0.0).unwrap();
/// assert_eq!((f.b, f.l), (1.6, 3.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectiveFooting {
    /// Effective width B - 2 `e_b`, m.
    pub b: f64,
    /// Effective length L - 2 `e_l`, m.
    pub l: f64,
}

/// Effective dimensions B' = B - 2 `e_b` and L' = L - 2 `e_l`.
///
/// `b`, `l` (m, above 0), `e_b`, `e_l` eccentricities (m, at least 0, with 2 e below the dimension).
///
/// # Errors
/// `OutOfRange` for an argument outside its range.
pub fn effective_footing(b: f64, l: f64, e_b: f64, e_l: f64) -> Result<EffectiveFooting, Error> {
    positive(b, "b")?;
    positive(l, "l")?;
    nonneg(e_b, "e_b")?;
    nonneg(e_l, "e_l")?;
    let r = EffectiveFooting {
        b: b - 2.0 * e_b,
        l: l - 2.0 * e_l,
    };
    if r.b > 0.0 && r.l > 0.0 {
        Ok(r)
    } else {
        Err(bad("e_b"))
    }
}

/// The same with a standard deviation for each input. The partial derivatives are 1 and -2.
///
/// # Errors
/// As the plain call, and `BadStdDev` for a negative or non-finite standard deviation.
pub fn effective_footing_u(
    b: Measured<f64>,
    l: Measured<f64>,
    e_b: Measured<f64>,
    e_l: Measured<f64>,
) -> Result<(Uncertain<f64>, Uncertain<f64>), UncertainError> {
    let f = effective_footing(b.value(), l.value(), e_b.value(), e_l.value())?;
    for (m, n) in [(b, "b"), (l, "l"), (e_b, "e_b"), (e_l, "e_l")] {
        if !(m.std_dev().is_finite() && m.std_dev() >= 0.0) {
            return Err(UncertainError::BadStdDev { input: n });
        }
    }
    let w = |a: Measured<f64>, e: Measured<f64>, v: f64| Uncertain {
        value: v,
        std_dev: libm::sqrt(a.std_dev() * a.std_dev() + 4.0 * e.std_dev() * e.std_dev()),
        warning: None,
    };
    Ok((w(b, e_b, f.b), w(l, e_l, f.l)))
}

/// The low-level form for the two outputs (B', L') with the inputs (b, l, `e_b`, `e_l)`: the gradient is exact and constant.
///
/// # Errors
/// As the plain call, `BadStdDev` and `BadCorrelation`.
pub fn effective_footing_propagate(
    values: &[f64; 4],
    std_devs: &[f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<[Propagated<f64, 4>; 2], UncertainError> {
    let f = effective_footing(values[0], values[1], values[2], values[3])?;
    for (sd, n) in std_devs.iter().zip(["b", "l", "e_b", "e_l"]) {
        if !(sd.is_finite() && *sd >= 0.0) {
            return Err(UncertainError::BadStdDev { input: n });
        }
    }
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let sd = |g: [f64; 4]| {
        let var = variance(&g, std_devs, correlation);
        libm::sqrt(var.max(0.0))
    };
    let gb = [1.0, 0.0, -2.0, 0.0];
    let gl = [0.0, 1.0, 0.0, -2.0];
    Ok([
        Propagated {
            output: Uncertain {
                value: f.b,
                std_dev: sd(gb),
                warning: None,
            },
            gradient: gb,
        },
        Propagated {
            output: Uncertain {
                value: f.l,
                std_dev: sd(gl),
                warning: None,
            },
            gradient: gl,
        },
    ])
}

/// Gross factor of safety `q_ult` / `q_applied` (derived from the definition).
///
/// # Errors
/// `OutOfRange` unless `q_ult` is at least 0 and `q_applied` is above 0.
///
/// ```
/// use ricemath_geotech::bearing::gross_factor_of_safety;
/// assert_eq!(gross_factor_of_safety(600.0, 200.0).unwrap(), 3.0);
/// ```
pub fn gross_factor_of_safety(q_ult: f64, q_applied: f64) -> Result<f64, Error> {
    let x = consts(&[q_ult, q_applied]);
    Ok(eval_gross::<0>(&x)?.v)
}

fn eval_gross<const K: usize>(x: &[D<K>; 2]) -> Result<D<K>, Error> {
    nonneg(x[0].v, "q_ult")?;
    positive(x[1].v, "q_applied")?;
    finite_d(x[0] / x[1], "factor")
}

/// Net factor of safety (`q_ult` - `q0)/(q_applied` - q0), with `q0` the overburden pressure at the base
/// (derived from the definition of the net pressure).
///
/// # Errors
/// `OutOfRange` unless `q_ult` and `q0` are at least 0 and `q_applied` is above `q0`.
///
/// ```
/// use ricemath_geotech::bearing::net_factor_of_safety;
/// assert_eq!(net_factor_of_safety(600.0, 200.0, 50.0).unwrap(), 550.0 / 150.0);
/// ```
pub fn net_factor_of_safety(q_ult: f64, q_applied: f64, q0: f64) -> Result<f64, Error> {
    let x = consts(&[q_ult, q_applied, q0]);
    Ok(eval_net::<0>(&x)?.v)
}

fn eval_net<const K: usize>(x: &[D<K>; 3]) -> Result<D<K>, Error> {
    nonneg(x[0].v, "q_ult")?;
    nonneg(x[2].v, "q0")?;
    if !(x[1].v.is_finite() && x[1].v > x[2].v) {
        return Err(bad("q_applied"));
    }
    finite_d((x[0] - x[2]) / (x[1] - x[2]), "factor")
}

/// The low-level form for the gross factor of safety (`q_ult`, `q_applied`).
///
/// # Errors
/// As the plain call, `BadStdDev` and `BadCorrelation`.
pub fn gross_factor_of_safety_propagate(
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let f: fn(&[D<2>; 2]) -> Result<Out<2>, Error> = |x| Ok(fs_out(eval_gross::<2>(x)?));
    run::<2, 2>(
        values,
        std_devs,
        correlation,
        &["q_ult", "q_applied"],
        &[POS, (f64::MIN_POSITIVE, f64::INFINITY)],
        f,
    )
}

/// The same with a standard deviation for each input.
///
/// # Errors
/// As the `_propagate` form.
pub fn gross_factor_of_safety_u(
    q_ult: Measured<f64>,
    q_applied: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let a = [q_ult, q_applied];
    Ok(uncertain_of(gross_factor_of_safety_propagate(
        &a.map(|m| m.value()),
        &a.map(|m| m.std_dev()),
        None,
    )?))
}

/// The low-level form for the net factor of safety (`q_ult`, `q_applied`, q0).
///
/// # Errors
/// As the plain call, `BadStdDev` and `BadCorrelation`.
pub fn net_factor_of_safety_propagate(
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    let f: fn(&[D<3>; 3]) -> Result<Out<3>, Error> = |x| Ok(fs_out(eval_net::<3>(x)?));
    run::<3, 3>(
        values,
        std_devs,
        correlation,
        &["q_ult", "q_applied", "q0"],
        &[POS, POS, POS],
        f,
    )
}

/// The same with a standard deviation for each input.
///
/// # Errors
/// As the `_propagate` form.
pub fn net_factor_of_safety_u(
    q_ult: Measured<f64>,
    q_applied: Measured<f64>,
    q0: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let a = [q_ult, q_applied, q0];
    Ok(uncertain_of(net_factor_of_safety_propagate(
        &a.map(|m| m.value()),
        &a.map(|m| m.std_dev()),
        None,
    )?))
}

fn fs_out<const K: usize>(q: D<K>) -> Out<K> {
    let z = k::<K>(0.0);
    Out {
        q,
        tc: z,
        tq: z,
        tg: z,
        n: [z; 3],
        p: [z; 3],
    }
}

