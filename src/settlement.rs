//! Stress increase under loads, consolidation and settlement.
//!
//! Units are SI: lengths in m, loads in N, pressures in Pa and times in s. Angles are in radians.
//! No function of this module uses a setting, so no function has a `_with` form. Each function has the plain
//! call, `_u` and `_propagate`. The derivatives are exact formulas. The plain call has no place for a warning:
//! use the `_u` form to see one.
//!
//! The elastic formulas follow from the Boussinesq point load on an elastic half space. The text of each
//! function gives its range. See `docs/expansion/stress-under-loads-and-settlement-rs.md` for the accuracy.

#![expect(clippy::indexing_slicing, reason = "numeric code: the indices are bounded by the loop limits and the checked lengths")]
#![expect(
    clippy::many_single_char_names,
    clippy::trivially_copy_pass_by_ref,
    clippy::neg_cmp_op_on_partial_ord,
    clippy::needless_range_loop,
    clippy::doc_markdown,
    clippy::too_many_arguments,
    clippy::similar_names,
    clippy::suboptimal_flops,
    clippy::cast_precision_loss,
    clippy::manual_midpoint,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]

use crate::error::Error;
use crate::exact::ratio;
use crate::soil::check_correlation;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};
use core::f64::consts::{LN_10, PI};

const NO_LIMIT: f64 = f64::INFINITY;
const POS: (f64, f64) = (0.0, NO_LIMIT);
const ANY: (f64, f64) = (f64::NEG_INFINITY, NO_LIMIT);

const TINY: f64 = 1.0 / 1e20; // exact-ok: stopping tolerance of a series
const EPS: f64 = 1.0 / 1e16; // exact-ok: tolerance of the Newton iteration

/// Number of intervals of the half circle for the integrals of `circular_load_stress_at`.
const RING_STEPS: usize = 2048;

/// A place where the formula changes: the seam is at `g = 0`.
struct Seam<const N: usize> {
    g: f64,
    g_grad: [f64; N],
    alt_grad: [f64; N],
    step: f64,
    input: &'static str,
}

struct Eval<const N: usize> {
    value: f64,
    grad: [f64; N],
    seam: Option<Seam<N>>,
}

type EvalFn<const N: usize> = fn(&[f64; N]) -> Result<Eval<N>, Error>;

fn out_of_range(argument: &'static str) -> Error {
    Error::OutOfRange { argument }
}

fn at_least(x: f64, lo: f64, argument: &'static str) -> Result<(), Error> {
    if x.is_finite() && x >= lo {
        Ok(())
    } else {
        Err(out_of_range(argument))
    }
}

fn above(x: f64, lo: f64, argument: &'static str) -> Result<(), Error> {
    if x.is_finite() && x > lo {
        Ok(())
    } else {
        Err(out_of_range(argument))
    }
}

fn finite(x: f64, argument: &'static str) -> Result<(), Error> {
    if x.is_finite() {
        Ok(())
    } else {
        Err(out_of_range(argument))
    }
}

fn eval_ok<const N: usize>(value: f64, grad: [f64; N]) -> Result<Eval<N>, Error> {
    if value.is_finite() {
        Ok(Eval {
            value,
            grad,
            seam: None,
        })
    } else {
        Err(Error::NotFinite { argument: "result" })
    }
}

fn variance<const N: usize>(
    grad: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
) -> f64 {
    let mut var = 0.0;
    for i in 0..N {
        for j in 0..N {
            let r = match correlation {
                Some(r) => r[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            var += grad[i] * grad[j] * std_devs[i] * std_devs[j] * r;
        }
    }
    var.max(0.0)
}

fn propagate<const N: usize>(
    values: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    names: &[&'static str; N],
    limits: &[(f64, f64); N],
    eval: EvalFn<N>,
) -> Result<Propagated<f64, N>, UncertainError> {
    for (sd, name) in std_devs.iter().zip(names) {
        if !(sd.is_finite() && *sd >= 0.0) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let e = eval(values)?;
    if !e.grad.iter().all(|g| g.is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "derivative is not finite",
        }));
    }
    let mut std_dev = libm::sqrt(variance(&e.grad, std_devs, correlation));
    let mut warning = None;
    if let Some(seam) = &e.seam {
        let sd_g = libm::sqrt(variance(&seam.g_grad, std_devs, correlation));
        if sd_g > 0.0 && seam.g.abs() <= 2.0 * sd_g {
            let alt = libm::sqrt(variance(&seam.alt_grad, std_devs, correlation));
            let larger = std_dev.max(alt);
            if seam.step <= larger * ratio(1, 100) {
                std_dev = larger;
                warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: seam.input,
                });
            } else {
                return Err(UncertainError::Unavailable(Unavailable {
                    reason: "the formula changes within two standard deviations",
                }));
            }
        }
    }
    if !std_dev.is_finite() {
        return Err(Error::NotFinite { argument: "result" }.into());
    }
    if warning.is_none() {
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
    }
    Ok(Propagated {
        output: Uncertain {
            value: e.value,
            std_dev,
            warning,
        },
        gradient: e.grad,
    })
}

/// The `_u` and `_propagate` forms of a function.
macro_rules! forms {
    ($u:ident, $prop:ident, $eval:ident, $n:literal, [$($a:ident : $lim:expr),+]) => {
        /// The same with a standard deviation for each input.
        ///
        /// # Errors
        /// As the plain call, and `BadStdDev` for a negative or non-finite standard deviation. `Unavailable`
        /// when a derivative is not finite, or when the formula changes within two standard deviations by a
        /// step that is larger than 1 % of the result.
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
// Boussinesq point and line loads

fn eval_point_load_stress(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let [p, r, z] = *v;
    finite(p, "load")?;
    at_least(r, 0.0, "r")?;
    above(z, 0.0, "z")?;
    let d = r * r + z * z;
    let k = 3.0 * z * z * z / (2.0 * PI * d * d * libm::sqrt(d));
    let d35 = d * d * d * libm::sqrt(d);
    eval_ok(
        p * k,
        [
            k,
            -15.0 * p * z * z * z * r / (2.0 * PI * d35),
            3.0 * p * z * z * (3.0 * r * r - 2.0 * z * z) / (2.0 * PI * d35),
        ],
    )
}

/// Vertical stress increase under a point load `P` on an elastic half space (Boussinesq):
/// `3 P z^3 / (2 pi (r^2 + z^2)^2.5)`, in Pa.
///
/// `load` in N, `r` (horizontal distance from the load, at least 0) and `z` (depth, above 0) in m.
///
/// # Errors
/// `OutOfRange` for a negative `r`, a `z` that is not above 0, or a load that is not finite.
///
/// ```
/// use ricemath_geotech::settlement::point_load_stress;
/// let s = point_load_stress(1000.0, 0.0, 1.0).unwrap();
/// assert!((s - 3000.0 / (2.0 * std::f64::consts::PI)).abs() < 1e-9);
/// ```
pub fn point_load_stress(load: f64, r: f64, z: f64) -> Result<f64, Error> {
    Ok(eval_point_load_stress(&[load, r, z])?.value)
}

forms! {point_load_stress_u, point_load_stress_propagate, eval_point_load_stress, 3,
[load: ANY, r: (0.0, NO_LIMIT), z: POS]}

fn eval_line_load_stress(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let [q, x, z] = *v;
    finite(q, "load")?;
    finite(x, "x")?;
    above(z, 0.0, "z")?;
    let d = x * x + z * z;
    let k = 2.0 * z * z * z / (PI * d * d);
    eval_ok(
        q * k,
        [
            k,
            -8.0 * q * z * z * z * x / (PI * d * d * d),
            2.0 * q * z * z * (3.0 * x * x - z * z) / (PI * d * d * d),
        ],
    )
}

/// Vertical stress increase under an infinite line load `q` (N/m): `2 q z^3 / (pi (x^2 + z^2)^2)`, in Pa.
///
/// `x` is the horizontal distance from the line, `z` the depth (above 0), both in m.
///
/// # Errors
/// `OutOfRange` for a `z` that is not above 0 or a value that is not finite.
///
/// ```
/// use ricemath_geotech::settlement::line_load_stress;
/// let s = line_load_stress(1000.0, 0.0, 2.0).unwrap();
/// assert!((s - 2000.0 / (std::f64::consts::PI * 2.0)).abs() < 1e-9);
/// ```
pub fn line_load_stress(load: f64, x: f64, z: f64) -> Result<f64, Error> {
    Ok(eval_line_load_stress(&[load, x, z])?.value)
}

forms! {line_load_stress_u, line_load_stress_propagate, eval_line_load_stress, 3,
[load: ANY, x: ANY, z: POS]}

fn eval_strip_load_stress(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    let [q, x, z, b] = *v;
    finite(q, "q")?;
    finite(x, "x")?;
    above(z, 0.0, "z")?;
    above(b, 0.0, "b")?;
    let h = b / 2.0;
    let (t1, t2) = (libm::atan2(x + h, z), libm::atan2(x - h, z));
    let (d1, d2) = ((x + h) * (x + h) + z * z, (x - h) * (x - h) + z * z);
    let (alpha, delta) = (t1 - t2, t2);
    let phase = alpha + 2.0 * delta;
    let phi = alpha + libm::sin(alpha) * libm::cos(phase);
    let phi_a = 1.0 + libm::cos(2.0 * alpha + 2.0 * delta);
    let phi_d = -2.0 * libm::sin(alpha) * libm::sin(phase);
    // d(phi) = phi_a (d t1 - d t2) + phi_d d t2
    let f1 = phi_a;
    let f2 = phi_d - phi_a;
    eval_ok(
        q * phi / PI,
        [
            phi / PI,
            q / PI * (f1 * z / d1 + f2 * z / d2),
            q / PI * (f1 * -(x + h) / d1 + f2 * -(x - h) / d2),
            q / PI * (f1 * 0.5 * z / d1 - f2 * 0.5 * z / d2),
        ],
    )
}

/// Vertical stress increase under an infinite strip load `q` (Pa) of width `b`:
/// `q/pi (alpha + sin(alpha) cos(alpha + 2 delta))`, in Pa.
///
/// `x` is the horizontal distance from the centre line of the strip, `z` the depth (above 0), `b` the width
/// (above 0). `alpha` is the angle that the strip subtends, `delta` the angle of the edge with the smaller
/// `x` (both from `atan2`, with no jump below the edge). Lengths in m.
///
/// # Errors
/// `OutOfRange` for `z` or `b` not above 0, or a value that is not finite.
///
/// ```
/// use ricemath_geotech::settlement::strip_load_stress;
/// // below the centre, at a depth of half the width: q/pi (alpha + sin alpha), alpha = pi/2
/// let s = strip_load_stress(100.0, 0.0, 0.5, 1.0).unwrap();
/// assert!((s - 100.0 / std::f64::consts::PI * (std::f64::consts::FRAC_PI_2 + 1.0)).abs() < 1e-9);
/// ```
pub fn strip_load_stress(q: f64, x: f64, z: f64, b: f64) -> Result<f64, Error> {
    Ok(eval_strip_load_stress(&[q, x, z, b])?.value)
}

forms! {strip_load_stress_u, strip_load_stress_propagate, eval_strip_load_stress, 4,
[q: ANY, x: ANY, z: POS, b: POS]}

// ---------------------------------------------------------------------------------------------------------
// Circular load

fn eval_circular_load_stress(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let [q, z, a] = *v;
    finite(q, "q")?;
    above(z, 0.0, "z")?;
    above(a, 0.0, "a")?;
    let t = a / z;
    let s = 1.0 + t * t;
    let w = 1.0 / (s * libm::sqrt(s));
    let d_a = 3.0 * q * t / (z * s * s * libm::sqrt(s));
    eval_ok(q * (1.0 - w), [1.0 - w, -a * d_a / z, d_a])
}

/// Vertical stress increase under the centre of a uniform circular load `q` of radius `a` at depth `z`:
/// `q (1 - (1 + (a/z)^2)^-1.5)`, in Pa.
///
/// # Errors
/// `OutOfRange` for `z` or `a` not above 0, or a value that is not finite.
///
/// ```
/// use ricemath_geotech::settlement::circular_load_stress;
/// let s = circular_load_stress(100.0, 1.0, 1.0).unwrap();
/// assert!((s - 64.6446609406726).abs() < 1e-9);
/// ```
pub fn circular_load_stress(q: f64, z: f64, a: f64) -> Result<f64, Error> {
    Ok(eval_circular_load_stress(&[q, z, a])?.value)
}

forms! {circular_load_stress_u, circular_load_stress_propagate, eval_circular_load_stress, 3,
[q: ANY, z: POS, a: POS]}

fn eval_circular_load_stress_at(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    let [q, z, r, a] = *v;
    finite(q, "q")?;
    above(z, 0.0, "z")?;
    at_least(r, 0.0, "r")?;
    above(a, 0.0, "a")?;
    // The point load integrated over the disc. Seen from the field point, the disc is bounded by the
    // circle psi -> (a cos psi, a sin psi); with the angle theta seen from the field point
    // d theta = a (a - r cos psi) / R^2 d psi, R^2 = a^2 + r^2 - 2 a r cos psi. Then
    //   sigma/q = 1/(2 pi) integral over psi of a (a - r cos psi) h(R^2) d psi,
    //   h(R^2) = (1 - (1 + R^2/z^2)^-1.5) / R^2   (smooth, h(0) = 1.5/z^2).
    // The integrand is periodic and analytic: the trapezoid rule on the half circle converges at a
    // geometric rate. The derivatives with respect to a and r are integrals of the point load kernel over
    // the circle (the disc grows by a ring; moving the field point moves the ring), and z follows from the
    // degree 0 homogeneity.
    let steps = RING_STEPS;
    let step = PI / steps as f64;
    let (mut f, mut ka, mut kr) = (0.0, 0.0, 0.0);
    for i in 0..=steps {
        let w = if i == 0 || i == steps { 0.5 } else { 1.0 };
        let psi = step * i as f64;
        let s = libm::sin(psi / 2.0);
        let c = libm::cos(psi);
        let r2 = (a - r) * (a - r) + 4.0 * a * r * s * s;
        let u = r2 / (z * z);
        let h = if r2 == 0.0 {
            1.5 / (z * z)
        } else {
            -libm::expm1(-1.5 * libm::log1p(u)) / r2
        };
        f += w * a * (a - r * c) * h;
        let dd = r2 + z * z;
        let kern = 3.0 * z * z * z / (2.0 * PI * dd * dd * libm::sqrt(dd));
        ka += w * kern * a;
        kr += w * kern * a * c;
    }
    let f = f * step / PI;
    let d_a = 2.0 * ka * step;
    let d_r = -2.0 * kr * step;
    let d_z = -(r * d_r + a * d_a) / z;
    eval_ok(q * f, [f, q * d_z, q * d_r, q * d_a])
}

/// Vertical stress increase at depth `z` under a point at horizontal distance `r` from the centre of a
/// uniform circular load `q` of radius `a`, in Pa. For `r = 0` it is `circular_load_stress`.
///
/// The point load is integrated over the disc. One integral over the angle remains. It is done with the
/// trapezoid rule on 2048 intervals of the half circle; the integrand is periodic and analytic, so the rule
/// converges at a geometric rate (the Gauss rule of a periodic function). The measured error is 1e-11 of `q`
/// or less for `z >= 0.02 a` (see the expansion note).
///
/// # Errors
/// `OutOfRange` for `z` or `a` not above 0, a negative `r`, or a value that is not finite.
///
/// ```
/// use ricemath_geotech::settlement::{circular_load_stress, circular_load_stress_at};
/// let c = circular_load_stress(100.0, 1.0, 1.0).unwrap();
/// let at = circular_load_stress_at(100.0, 1.0, 0.0, 1.0).unwrap();
/// assert!((c - at).abs() < 1e-9);
/// ```
pub fn circular_load_stress_at(q: f64, z: f64, r: f64, a: f64) -> Result<f64, Error> {
    Ok(eval_circular_load_stress_at(&[q, z, r, a])?.value)
}

forms! {circular_load_stress_at_u, circular_load_stress_at_propagate, eval_circular_load_stress_at, 4,
[q: ANY, z: POS, r: (0.0, NO_LIMIT), a: POS]}

// ---------------------------------------------------------------------------------------------------------
// Rectangular load

/// The influence value of the corner of a rectangle `b` by `l` at depth `z` (Newmark). `b`, `l` at least 0.
fn corner_i(b: f64, l: f64, z: f64) -> f64 {
    let (m, n) = (b / z, l / z);
    let v = m * m + n * n + 1.0;
    let mn = m * n;
    let sv = libm::sqrt(v);
    let first = 2.0 * mn * sv / (v + mn * mn) * (v + 1.0) / v;
    let second = libm::atan2(2.0 * mn * sv, v - mn * mn);
    (first + second) / (4.0 * PI)
}

/// The derivative of `corner_i` with respect to `b`: the integral of the point load kernel along the
/// edge of length `l` at the distance `b`.
fn corner_i_b(b: f64, l: f64, z: f64) -> f64 {
    let c2 = b * b + z * z;
    let d = c2 + l * l;
    z * z * z * l * (2.0 * l * l + 3.0 * c2) / (2.0 * PI * c2 * c2 * d * libm::sqrt(d))
}

fn sg(u: f64) -> f64 {
    if u > 0.0 {
        1.0
    } else if u < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// Signed corner: a rectangle with the corner at the field point; a negative side is subtracted.
/// Returns the value and the derivatives with respect to `u` and `v`.
fn signed_corner(u: f64, v: f64, z: f64) -> (f64, f64, f64) {
    let (au, av) = (u.abs(), v.abs());
    (
        sg(u) * sg(v) * corner_i(au, av, z),
        sg(v) * corner_i_b(au, av, z),
        sg(u) * corner_i_b(av, au, z),
    )
}

fn eval_rectangular_corner_stress(v: &[f64; 4]) -> Result<Eval<4>, Error> {
    let [q, b, l, z] = *v;
    finite(q, "q")?;
    above(b, 0.0, "b")?;
    above(l, 0.0, "l")?;
    above(z, 0.0, "z")?;
    let i = corner_i(b, l, z);
    let (ib, il) = (corner_i_b(b, l, z), corner_i_b(l, b, z));
    eval_ok(q * i, [i, q * ib, q * il, -q * (b * ib + l * il) / z])
}

/// Vertical stress increase at depth `z` under the corner of a uniform rectangular load `q` (Pa) of
/// sides `b` by `l` (Newmark's integral), in Pa.
///
/// With `m = b/z`, `n = l/z`, `V = m^2 + n^2 + 1`:
/// `I = (2 m n sqrt(V)/(V + m^2 n^2) (V + 1)/V + atan2(2 m n sqrt(V), V - m^2 n^2)) / (4 pi)`.
/// The result is `q I`, and `I` is below 0.25. The two-argument arctangent is needed: a plain arctangent is
/// wrong when `m^2 n^2 > V`.
///
/// # Errors
/// `OutOfRange` for `b`, `l` or `z` not above 0, or a value that is not finite.
///
/// ```
/// use ricemath_geotech::settlement::rectangular_corner_stress;
/// let s = rectangular_corner_stress(1.0, 1.0, 1.0, 1.0).unwrap();
/// assert!((s - 0.17522148257).abs() < 1e-10);
/// ```
pub fn rectangular_corner_stress(q: f64, b: f64, l: f64, z: f64) -> Result<f64, Error> {
    Ok(eval_rectangular_corner_stress(&[q, b, l, z])?.value)
}

forms! {rectangular_corner_stress_u, rectangular_corner_stress_propagate, eval_rectangular_corner_stress, 4,
[q: ANY, b: POS, l: POS, z: POS]}

fn eval_rectangular_load_stress(v: &[f64; 6]) -> Result<Eval<6>, Error> {
    let [q, b, l, x, y, z] = *v;
    finite(q, "q")?;
    above(b, 0.0, "b")?;
    above(l, 0.0, "l")?;
    finite(x, "x")?;
    finite(y, "y")?;
    above(z, 0.0, "z")?;
    let t1 = signed_corner(b - x, l - y, z);
    let t2 = signed_corner(x, l - y, z);
    let t3 = signed_corner(b - x, y, z);
    let t4 = signed_corner(x, y, z);
    let f = t1.0 + t2.0 + t3.0 + t4.0;
    let f_b = t1.1 + t3.1;
    let f_l = t1.2 + t2.2;
    let f_x = -t1.1 + t2.1 - t3.1 + t4.1;
    let f_y = -t1.2 - t2.2 + t3.2 + t4.2;
    let f_z = -(b * f_b + l * f_l + x * f_x + y * f_y) / z;
    eval_ok(q * f, [f, q * f_b, q * f_l, q * f_x, q * f_y, q * f_z])
}

/// Vertical stress increase at depth `z` under a point `(x, y)` of a uniform rectangular load `q` (Pa).
///
/// The rectangle covers `0 <= X <= b`, `0 <= Y <= l`; `(x, y)` is the horizontal position of the point in the
/// same frame (it can be outside the rectangle). The result is the sum of four corner rectangles with
/// signs. Lengths in m, result in Pa.
///
/// # Errors
/// `OutOfRange` for `b`, `l` or `z` not above 0, or a value that is not finite.
///
/// ```
/// use ricemath_geotech::settlement::{rectangular_corner_stress, rectangular_load_stress};
/// // under the centre: four corners of half size
/// let c = rectangular_load_stress(1.0, 2.0, 2.0, 1.0, 1.0, 1.0).unwrap();
/// let k = rectangular_corner_stress(1.0, 1.0, 1.0, 1.0).unwrap();
/// assert!((c - 4.0 * k).abs() < 1e-12);
/// ```
pub fn rectangular_load_stress(
    q: f64,
    b: f64,
    l: f64,
    x: f64,
    y: f64,
    z: f64,
) -> Result<f64, Error> {
    Ok(eval_rectangular_load_stress(&[q, b, l, x, y, z])?.value)
}

forms! {rectangular_load_stress_u, rectangular_load_stress_propagate, eval_rectangular_load_stress, 6,
[q: ANY, b: POS, l: POS, x: ANY, y: ANY, z: POS]}

// ---------------------------------------------------------------------------------------------------------
// Primary consolidation settlement

fn eval_primary_consolidation_settlement(v: &[f64; 7]) -> Result<Eval<7>, Error> {
    let [h, e0, cc, cr, s0, ds, pc] = *v;
    at_least(h, 0.0, "h")?;
    at_least(e0, 0.0, "e0")?;
    at_least(cc, 0.0, "cc")?;
    at_least(cr, 0.0, "cr")?;
    above(s0, 0.0, "sigma0")?;
    finite(ds, "d_sigma")?;
    above(pc, 0.0, "pc")?;
    if pc < s0 {
        return Err(out_of_range("pc"));
    }
    let sf = s0 + ds;
    above(sf, 0.0, "d_sigma")?;
    let k = h / (1.0 + e0);
    let (sum_a, sum_b) = (
        cr * libm::log10(sf / s0),
        cr * libm::log10(pc / s0) + cc * libm::log10(sf / pc),
    );
    let on_b = sf > pc;
    let sum = if on_b { sum_b } else { sum_a };
    let grad_with = |b: bool| -> [f64; 7] {
        let (l_a, l_b) = (libm::log10(sf / s0), libm::log10(pc / s0));
        let s = if b { sum_b } else { sum_a };
        if b {
            [
                s / (1.0 + e0),
                -s * h / ((1.0 + e0) * (1.0 + e0)),
                k * libm::log10(sf / pc),
                k * l_b,
                k * (-cr / s0 + cc / sf) / LN_10,
                k * cc / (LN_10 * sf),
                k * (cr - cc) / (LN_10 * pc),
            ]
        } else {
            [
                s / (1.0 + e0),
                -s * h / ((1.0 + e0) * (1.0 + e0)),
                0.0,
                k * l_a,
                k * cr * (1.0 / sf - 1.0 / s0) / LN_10,
                k * cr / (LN_10 * sf),
                0.0,
            ]
        }
    };
    let mut e = eval_ok(k * sum, grad_with(on_b))?;
    e.seam = Some(Seam {
        g: sf - pc,
        g_grad: [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, -1.0],
        alt_grad: grad_with(!on_b),
        step: 0.0,
        input: "d_sigma",
    });
    Ok(e)
}

/// Primary consolidation settlement of a layer of thickness `h` (m), in m.
///
/// With `sigma_f = sigma0 + d_sigma`: for `sigma_f <= pc`, `H/(1 + e0) Cr log10(sigma_f/sigma0)`; above `pc`,
/// `H/(1 + e0) (Cr log10(pc/sigma0) + Cc log10(sigma_f/pc))`. `e0` is the initial void ratio, `cc` and `cr`
/// are the compression and recompression indices, `sigma0` the initial effective stress, `d_sigma` the
/// stress increase and `pc` the preconsolidation pressure (all stresses in Pa).
///
/// # Errors
/// `OutOfRange` when `pc` is below `sigma0`, `sigma0 + d_sigma` is not above 0, `h`, `e0`, `cc` or `cr` is
/// negative, or a value is not finite. The `_u` form gives `near_limit` when `sigma_f` is within two
/// standard deviations of `pc` (the value is continuous there; the slope changes).
///
/// ```
/// use ricemath_geotech::settlement::primary_consolidation_settlement;
/// let s = primary_consolidation_settlement(4.0, 0.8, 0.3, 0.05, 100e3, 100e3, 150e3).unwrap();
/// assert!((s - 0.102858186523).abs() < 1e-10);
/// ```
pub fn primary_consolidation_settlement(
    h: f64,
    e0: f64,
    cc: f64,
    cr: f64,
    sigma0: f64,
    d_sigma: f64,
    pc: f64,
) -> Result<f64, Error> {
    Ok(eval_primary_consolidation_settlement(&[h, e0, cc, cr, sigma0, d_sigma, pc])?.value)
}

forms! {primary_consolidation_settlement_u, primary_consolidation_settlement_propagate,
eval_primary_consolidation_settlement, 7,
[h: (0.0, NO_LIMIT), e0: (0.0, NO_LIMIT), cc: (0.0, NO_LIMIT), cr: (0.0, NO_LIMIT), sigma0: POS,
 d_sigma: ANY, pc: POS]}

// ---------------------------------------------------------------------------------------------------------
// Time rate of consolidation

fn eval_consolidation_time_factor(v: &[f64; 3]) -> Result<Eval<3>, Error> {
    let [cv, t, h] = *v;
    at_least(cv, 0.0, "cv")?;
    at_least(t, 0.0, "t")?;
    above(h, 0.0, "h_dr")?;
    eval_ok(
        cv * t / (h * h),
        [t / (h * h), cv / (h * h), -2.0 * cv * t / (h * h * h)],
    )
}

/// Time factor `T = cv t / h_dr^2` (no unit).
///
/// `cv` is the coefficient of consolidation (m^2/s), `t` the time (s) and `h_dr` the longest drainage path
/// (m): the layer thickness when it drains on one side, half of it when it drains on two.
///
/// # Errors
/// `OutOfRange` for a negative `cv` or `t`, an `h_dr` not above 0, or a value that is not finite.
///
/// ```
/// use ricemath_geotech::settlement::consolidation_time_factor;
/// assert_eq!(consolidation_time_factor(2e-7, 1e7, 2.0).unwrap(), 0.5);
/// ```
pub fn consolidation_time_factor(cv: f64, t: f64, h_dr: f64) -> Result<f64, Error> {
    Ok(eval_consolidation_time_factor(&[cv, t, h_dr])?.value)
}

forms! {consolidation_time_factor_u, consolidation_time_factor_propagate, eval_consolidation_time_factor, 3,
[cv: (0.0, NO_LIMIT), t: (0.0, NO_LIMIT), h_dr: POS]}

/// Switch between the series of exponentials and the image form (T below this uses the image form).
const T_SWITCH: f64 = ratio(1, 5);

/// `U(T)` and `dU/dT` for `T > 0`.
fn degree_and_slope(t: f64) -> (f64, f64) {
    if t >= T_SWITCH {
        let (mut s, mut d) = (0.0, 0.0);
        for k in 0..200 {
            let m = (2.0 * f64::from(k) + 1.0) * PI / 2.0;
            let e = libm::exp(-m * m * t);
            s += 2.0 / (m * m) * e;
            d += 2.0 * e;
            if e < TINY {
                break;
            }
        }
        (1.0 - s, d)
    } else {
        // Poisson sum of the series: U = 2 sqrt(T) (1/sqrt(pi) + 2 sum (-1)^n ierfc(n/sqrt(T))).
        let sq = libm::sqrt(t);
        let isp = 1.0 / libm::sqrt(PI);
        let (mut s, mut d) = (isp, 0.5 * isp);
        let mut sign = -1.0;
        for n in 1..40 {
            let x = f64::from(n) / sq;
            let ex = libm::exp(-x * x);
            if ex < TINY {
                break;
            }
            s += 2.0 * sign * (ex * isp - x * libm::erfc(x));
            d += sign * ex * isp;
            sign = -sign;
        }
        (2.0 * sq * s, 2.0 * d / sq)
    }
}

fn eval_degree_of_consolidation(v: &[f64; 1]) -> Result<Eval<1>, Error> {
    let t = v[0];
    at_least(t, 0.0, "tv")?;
    if t == 0.0 {
        return eval_ok(0.0, [f64::INFINITY]);
    }
    let (u, du) = degree_and_slope(t);
    eval_ok(u, [du])
}

/// Average degree of consolidation `U` (0 to 1) of a layer for the time factor `tv`, from the Terzaghi
/// series `1 - sum 2/M^2 exp(-M^2 T)`, `M = (2 k + 1) pi / 2`.
///
/// For `T < 0.2` the same sum is used in its resummed form `2 sqrt(T/pi)` plus correction terms with the
/// function `ierfc`, because the series converges too slowly there. Both forms agree to the last digit.
///
/// # Errors
/// `OutOfRange` for a negative `tv`. The `_propagate` form gives `Unavailable` at `tv = 0` (the slope is
/// not finite).
///
/// ```
/// use ricemath_geotech::settlement::degree_of_consolidation;
/// assert!((degree_of_consolidation(0.197).unwrap() - 0.500338122825).abs() < 1e-11);
/// ```
pub fn degree_of_consolidation(tv: f64) -> Result<f64, Error> {
    Ok(eval_degree_of_consolidation(&[tv])?.value)
}

forms! {degree_of_consolidation_u, degree_of_consolidation_propagate, eval_degree_of_consolidation, 1,
[tv: (0.0, NO_LIMIT)]}

fn eval_time_factor_from_degree(v: &[f64; 1]) -> Result<Eval<1>, Error> {
    let u = v[0];
    if !(u.is_finite() && (0.0..1.0).contains(&u)) {
        return Err(out_of_range("u"));
    }
    if u == 0.0 {
        return eval_ok(0.0, [0.0]);
    }
    let mut t = if u < ratio(3, 5) {
        PI * u * u / 4.0
    } else {
        -libm::log((1.0 - u) * PI * PI / 8.0) / (PI * PI / 4.0)
    };
    let (mut lo, mut hi) = (0.0_f64, 1000.0_f64);
    for _ in 0..200 {
        let (value, d) = degree_and_slope(t);
        let f = value - u;
        if f > 0.0 {
            hi = t;
        } else {
            lo = t;
        }
        let next = t - f / d;
        let next = if next > lo && next < hi {
            next
        } else {
            0.5 * (lo + hi)
        };
        let done = (next - t).abs() <= EPS * next || hi - lo <= EPS * hi;
        t = next;
        if done {
            break;
        }
    }
    let (_, d) = degree_and_slope(t);
    eval_ok(t, [1.0 / d])
}

/// The time factor `T` for the average degree of consolidation `u` (0 up to, not including, 1): the inverse
/// of `degree_of_consolidation`, found by Newton's method with a bracket.
///
/// # Errors
/// `OutOfRange` for `u` outside 0 to 1 (1 excluded).
///
/// ```
/// use ricemath_geotech::settlement::time_factor_from_degree;
/// assert!((time_factor_from_degree(0.500338122825).unwrap() - 0.197).abs() < 1e-9);
/// ```
pub fn time_factor_from_degree(u: f64) -> Result<f64, Error> {
    Ok(eval_time_factor_from_degree(&[u])?.value)
}

forms! {time_factor_from_degree_u, time_factor_from_degree_propagate, eval_time_factor_from_degree, 1,
[u: (0.0, 1.0)]}

fn eval_degree_at_depth(v: &[f64; 2]) -> Result<Eval<2>, Error> {
    let [zh, t] = *v;
    if !(zh.is_finite() && (0.0..=2.0).contains(&zh)) {
        return Err(out_of_range("z_over_h"));
    }
    above(t, 0.0, "tv")?;
    let (mut s, mut dz, mut dt) = (0.0, 0.0, 0.0);
    for k in 0..400_000 {
        let m = (2.0 * f64::from(k) + 1.0) * PI / 2.0;
        let e = libm::exp(-m * m * t);
        let (sn, cs) = (libm::sin(m * zh), libm::cos(m * zh));
        s += 2.0 / m * sn * e;
        dz += 2.0 * cs * e;
        dt += 2.0 * m * sn * e;
        if e * m < TINY {
            break;
        }
    }
    eval_ok(1.0 - s, [-dz, dt])
}

/// Degree of consolidation `U_z` (0 to 1) at the depth ratio `z_over_h = z/H_dr` after the time factor `tv`
/// (`1 - sum 2/M sin(M z/H) exp(-M^2 T)`). `z` is measured from a drained face; `H_dr` is the longest
/// drainage path, so the range is 0 to 2 (2 is the other drained face of a layer that drains on both sides).
/// The sum stops when its terms are below 1e-20; the measured error is below 1e-12 for `tv >= 1e-6`.
///
/// # Errors
/// `OutOfRange` for `z_over_h` outside 0 to 2 or `tv` not above 0.
///
/// ```
/// use ricemath_geotech::settlement::degree_of_consolidation_at_depth;
/// let u = degree_of_consolidation_at_depth(1.0, 10.0).unwrap();
/// assert!(u > 0.999);
/// ```
pub fn degree_of_consolidation_at_depth(z_over_h: f64, tv: f64) -> Result<f64, Error> {
    Ok(eval_degree_at_depth(&[z_over_h, tv])?.value)
}

forms! {degree_of_consolidation_at_depth_u, degree_of_consolidation_at_depth_propagate, eval_degree_at_depth, 2,
[z_over_h: (0.0, 2.0), tv: POS]}

/// `(T of the seam, U at the seam from both forms)`.
fn hand_seam() -> f64 {
    ratio(9, 25) * PI / 4.0
}

fn hand_second(t: f64) -> (f64, f64) {
    let (a, b) = (ratio(1781, 1000), ratio(933, 1000));
    let p = libm::pow(10.0, (a - t) / b - 2.0);
    (1.0 - p, LN_10 * p / b)
}

fn eval_degree_hand(v: &[f64; 1]) -> Result<Eval<1>, Error> {
    let t = v[0];
    at_least(t, 0.0, "tv")?;
    let ts = hand_seam();
    let (first, second) = (
        (libm::sqrt(4.0 * t / PI), 1.0 / libm::sqrt(PI * t)),
        hand_second(t),
    );
    let (main, alt) = if t <= ts {
        (first, second)
    } else {
        (second, first)
    };
    let mut e = eval_ok(main.0, [main.1])?;
    let at_seam = (libm::sqrt(4.0 * ts / PI) - hand_second(ts).0).abs();
    e.seam = Some(Seam {
        g: t - ts,
        g_grad: [1.0],
        alt_grad: [alt.1],
        step: at_seam,
        input: "tv",
    });
    Ok(e)
}

/// Hand-calculation form of the degree of consolidation, for people who check a calculation:
/// `sqrt(4 T/pi)` for `U` below 0.6, and `T = 1.781 - 0.933 log10(100 - U%)` solved for `U` above.
///
/// The largest difference from `degree_of_consolidation` is measured in the expansion note. Use
/// `degree_of_consolidation` for a calculation.
///
/// # Errors
/// `OutOfRange` for a negative `tv`.
///
/// ```
/// use ricemath_geotech::settlement::degree_of_consolidation_hand;
/// assert!((degree_of_consolidation_hand(0.25).unwrap() - 0.5641895835).abs() < 1e-9);
/// ```
pub fn degree_of_consolidation_hand(tv: f64) -> Result<f64, Error> {
    Ok(eval_degree_hand(&[tv])?.value)
}

forms! {degree_of_consolidation_hand_u, degree_of_consolidation_hand_propagate, eval_degree_hand, 1,
[tv: (0.0, NO_LIMIT)]}

// ---------------------------------------------------------------------------------------------------------
// Immediate (elastic) settlement

fn eval_immediate_elastic_settlement(v: &[f64; 5]) -> Result<Eval<5>, Error> {
    let [q, b, es, nu, inf] = *v;
    finite(q, "q")?;
    above(b, 0.0, "b")?;
    above(es, 0.0, "es")?;
    if !(nu.is_finite() && (0.0..=0.5).contains(&nu)) {
        return Err(out_of_range("nu"));
    }
    at_least(inf, 0.0, "influence")?;
    let c = 1.0 - nu * nu;
    let value = q * b * c * inf / es;
    eval_ok(
        value,
        [
            b * c * inf / es,
            q * c * inf / es,
            -value / es,
            -2.0 * nu * q * b * inf / es,
            q * b * c / es,
        ],
    )
}

/// Immediate settlement of a footing of width `b` (m) on an elastic layer, in m: `q B (1 - nu^2) I / Es`.
///
/// `q` is the pressure (Pa), `es` the Young modulus of the soil (Pa), `nu` the Poisson ratio (0 to 0.5) and
/// `influence` the factor `I` (no unit), for example from `corner_influence_factor`.
///
/// # Errors
/// `OutOfRange` for `b` or `es` not above 0, `nu` outside 0 to 0.5, a negative `influence`, or a value that
/// is not finite.
///
/// ```
/// use ricemath_geotech::settlement::immediate_elastic_settlement;
/// let s = immediate_elastic_settlement(100e3, 2.0, 10e6, 0.3, 0.56).unwrap();
/// assert!((s - 100e3 * 2.0 * 0.91 * 0.56 / 10e6).abs() < 1e-12);
/// ```
pub fn immediate_elastic_settlement(
    q: f64,
    b: f64,
    es: f64,
    nu: f64,
    influence: f64,
) -> Result<f64, Error> {
    Ok(eval_immediate_elastic_settlement(&[q, b, es, nu, influence])?.value)
}

forms! {immediate_elastic_settlement_u, immediate_elastic_settlement_propagate,
eval_immediate_elastic_settlement, 5,
[q: ANY, b: POS, es: POS, nu: (0.0, 0.5), influence: (0.0, NO_LIMIT)]}

fn eval_corner_influence_factor(v: &[f64; 1]) -> Result<Eval<1>, Error> {
    let m = v[0];
    above(m, 0.0, "l_over_b")?;
    let s = libm::sqrt(1.0 + m * m);
    let value = (m * libm::log((1.0 + s) / m) + libm::log(m + s)) / PI;
    eval_ok(value, [libm::log((1.0 + s) / m) / PI])
}

/// Influence factor of the corner of a flexible rectangle `B` by `L` on a deep elastic layer (Steinbrenner's
/// integral for an infinite depth), with `m = l_over_b = L/B`:
/// `(m ln((1 + sqrt(1 + m^2))/m) + ln(m + sqrt(1 + m^2))) / pi`. No unit.
///
/// # Errors
/// `OutOfRange` for `l_over_b` not above 0.
///
/// ```
/// use ricemath_geotech::settlement::corner_influence_factor;
/// assert!((corner_influence_factor(1.0).unwrap() - 0.561099852339).abs() < 1e-11);
/// ```
pub fn corner_influence_factor(l_over_b: f64) -> Result<f64, Error> {
    Ok(eval_corner_influence_factor(&[l_over_b])?.value)
}

forms! {corner_influence_factor_u, corner_influence_factor_propagate, eval_corner_influence_factor, 1,
[l_over_b: POS]}

fn eval_centre_influence_factor(v: &[f64; 1]) -> Result<Eval<1>, Error> {
    let e = eval_corner_influence_factor(v)?;
    eval_ok(2.0 * e.value, [2.0 * e.grad[0]])
}

/// Influence factor at the centre of a flexible rectangle `B` by `L`: four corners of half size, so
/// twice `corner_influence_factor(l_over_b)` when the settlement uses the full width `B`. No unit.
///
/// # Errors
/// `OutOfRange` for `l_over_b` not above 0.
///
/// ```
/// use ricemath_geotech::settlement::{centre_influence_factor, corner_influence_factor};
/// let c = centre_influence_factor(2.0).unwrap();
/// assert_eq!(c, 2.0 * corner_influence_factor(2.0).unwrap());
/// ```
pub fn centre_influence_factor(l_over_b: f64) -> Result<f64, Error> {
    Ok(eval_centre_influence_factor(&[l_over_b])?.value)
}

forms! {centre_influence_factor_u, centre_influence_factor_propagate, eval_centre_influence_factor, 1,
[l_over_b: POS]}

// ---------------------------------------------------------------------------------------------------------
// Secondary compression

fn eval_secondary_compression_settlement(v: &[f64; 5]) -> Result<Eval<5>, Error> {
    let [ca, ep, h, t1, t2] = *v;
    at_least(ca, 0.0, "c_alpha")?;
    at_least(ep, 0.0, "e_p")?;
    at_least(h, 0.0, "h")?;
    above(t1, 0.0, "t1")?;
    if !(t2.is_finite() && t2 >= t1) {
        return Err(out_of_range("t2"));
    }
    let k = 1.0 + ep;
    let lg = libm::log10(t2 / t1);
    let value = ca * h * lg / k;
    eval_ok(
        value,
        [
            h * lg / k,
            -value / k,
            ca * lg / k,
            -ca * h / (k * LN_10 * t1),
            ca * h / (k * LN_10 * t2),
        ],
    )
}

/// Secondary compression settlement, in m: `Ca H/(1 + ep) log10(t2/t1)`.
///
/// `c_alpha` is the secondary compression index, `e_p` the void ratio at the end of primary consolidation,
/// `h` the layer thickness (m), `t1` the time at the end of primary consolidation and `t2 >= t1` the time
/// of the result (the same unit for both).
///
/// # Errors
/// `OutOfRange` for a negative `c_alpha`, `e_p` or `h`, `t1` not above 0, `t2` below `t1`, or a value that
/// is not finite.
///
/// ```
/// use ricemath_geotech::settlement::secondary_compression_settlement;
/// let s = secondary_compression_settlement(0.02, 1.0, 4.0, 1.0, 100.0).unwrap();
/// assert!((s - 0.02 * 4.0 / 2.0 * 2.0).abs() < 1e-12);
/// ```
pub fn secondary_compression_settlement(
    c_alpha: f64,
    e_p: f64,
    h: f64,
    t1: f64,
    t2: f64,
) -> Result<f64, Error> {
    Ok(eval_secondary_compression_settlement(&[c_alpha, e_p, h, t1, t2])?.value)
}

forms! {secondary_compression_settlement_u, secondary_compression_settlement_propagate,
eval_secondary_compression_settlement, 5,
[c_alpha: (0.0, NO_LIMIT), e_p: (0.0, NO_LIMIT), h: (0.0, NO_LIMIT), t1: POS, t2: POS]}
