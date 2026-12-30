//! Axial capacity of piles: side resistance by the alpha and beta methods, tip resistance, group capacity.
//!
//! Units are SI: lengths in m, areas in m^2, stresses in Pa, forces in N, angles in rad. The empirical
//! factors (`alpha`, `beta`, `Nc`, `Nq`, the group efficiency) are arguments with no default. The formulas
//! are the definitions printed in UFC 3-220-20 (16 January 2025), chapter 6: Eq. 6-6 and 6-7 (beta method),
//! Eq. 6-8 (alpha method), Eq. 6-9 (transition zone), Eq. 6-37 (group). The forms `_u` and `_propagate` give
//! exact derivatives. No function of this module uses a setting, so there are no `_with` forms.

use crate::error::Error;
use crate::slope::{ANGLE, ANY, D, POS, bad, forms, nonneg, positive, propagate, value_of, within};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use core::f64::consts::FRAC_PI_2;

fn eval_alpha_side(x: &[D<4>; 4]) -> Result<D<4>, Error> {
    // alpha, cu, p, l
    nonneg(x[0].v, "alpha")?;
    nonneg(x[1].v, "cu")?;
    positive(x[2].v, "p")?;
    positive(x[3].v, "l")?;
    Ok(x[0] * x[1] * x[2] * x[3])
}

forms! {
    /// Side resistance of a pile segment in undrained clay by the alpha method: `Q = alpha cu p L`
    /// (UFC 3-220-20 Eq. 6-8, `fs = alpha su`, times the shaft area `p L`).
    ///
    /// Units: `alpha` dimensionless; `cu` in Pa; `p` (perimeter) in m; `l` (segment length) in m; result in N.
    /// Range: `alpha >= 0`, `cu >= 0`, `p > 0`, `l > 0`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::pile::pile_alpha_side;
    /// assert_eq!(pile_alpha_side(0.5, 50e3, 1.2, 10.0).unwrap(), 300e3);
    /// ```
    pub fn pile_alpha_side(alpha: f64, cu: f64, p: f64, l: f64) -> Result<f64, Error> {
        value_of(&[alpha, cu, p, l], eval_alpha_side)
    },
    pile_alpha_side_u, pile_alpha_side_propagate, eval_alpha_side, 4,
    [alpha: POS, cu: POS, p: POS, l: POS]
}

fn eval_beta(x: &[D<2>; 2]) -> Result<D<2>, Error> {
    // k, delta
    nonneg(x[0].v, "k")?;
    within(x[1].v, 0.0, FRAC_PI_2, "delta")?;
    if x[1].v >= FRAC_PI_2 {
        return Err(bad("delta"));
    }
    Ok(x[0] * (x[1].sin() / x[1].cos()))
}

forms! {
    /// The coefficient of the beta method: `beta = K tan(delta)` (UFC 3-220-20 Eq. 6-6).
    ///
    /// Units: `k` dimensionless; `delta` (interface friction angle) in rad.
    /// Range: `k >= 0`, `0 <= delta < pi/2`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::pile::pile_beta;
    /// let b = pile_beta(1.0, 0.5).unwrap();
    /// assert!((b - 0.5_f64.tan()).abs() < 1e-15);
    /// ```
    pub fn pile_beta(k: f64, delta: f64) -> Result<f64, Error> {
        value_of(&[k, delta], eval_beta)
    },
    pile_beta_u, pile_beta_propagate, eval_beta, 2,
    [k: POS, delta: ANGLE]
}

fn eval_beta_side(x: &[D<4>; 4]) -> Result<D<4>, Error> {
    // beta, sigma_v_eff, p, l
    nonneg(x[0].v, "beta")?;
    nonneg(x[1].v, "sigma_v_eff")?;
    positive(x[2].v, "p")?;
    positive(x[3].v, "l")?;
    Ok(x[0] * x[1] * x[2] * x[3])
}

forms! {
    /// Side resistance of a pile segment by the beta method: `Q = beta sigma_v' p L`
    /// (UFC 3-220-20 Eq. 6-7, `fs = beta sigma_z'`, times the shaft area `p L`).
    ///
    /// `sigma_v_eff` is the average effective vertical stress over the segment. For layers, call the
    /// function for each segment and add the results with [`pile_total_capacity`].
    ///
    /// Units: `beta` dimensionless; `sigma_v_eff` in Pa; `p`, `l` in m; result in N.
    /// Range: `beta >= 0`, `sigma_v_eff >= 0`, `p > 0`, `l > 0`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::pile::pile_beta_side;
    /// assert_eq!(pile_beta_side(0.3, 100e3, 1.0, 5.0).unwrap(), 150e3);
    /// ```
    pub fn pile_beta_side(beta: f64, sigma_v_eff: f64, p: f64, l: f64) -> Result<f64, Error> {
        value_of(&[beta, sigma_v_eff, p, l], eval_beta_side)
    },
    pile_beta_side_u, pile_beta_side_propagate, eval_beta_side, 4,
    [beta: POS, sigma_v_eff: POS, p: POS, l: POS]
}

fn eval_tip(x: &[D<5>; 5]) -> Result<D<5>, Error> {
    // area, c, nc, sigma_v_eff, nq
    positive(x[0].v, "area")?;
    nonneg(x[1].v, "c")?;
    nonneg(x[2].v, "nc")?;
    nonneg(x[3].v, "sigma_v_eff")?;
    nonneg(x[4].v, "nq")?;
    Ok(x[0] * (x[1] * x[2] + x[3] * x[4]))
}

forms! {
    /// Tip resistance: `Q = A (c Nc + sigma_v' Nq)`. For undrained conditions use `nq = 0` (only the `Nc`
    /// term, UFC 3-220-20 Eq. 6-27); for drained conditions use `c = 0` or `nc = 0` (only the `Nq` term,
    /// section 6-5.4.3). The factors are arguments: this function reads no table.
    ///
    /// Units: `area` in m^2; `c`, `sigma_v_eff` in Pa; `nc`, `nq` dimensionless; result in N.
    /// Range: `area > 0`, the others `>= 0`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::pile::pile_tip;
    /// assert_eq!(pile_tip(0.1, 50e3, 9.0, 0.0, 0.0).unwrap(), 45e3);
    /// ```
    pub fn pile_tip(area: f64, c: f64, nc: f64, sigma_v_eff: f64, nq: f64) -> Result<f64, Error> {
        value_of(&[area, c, nc, sigma_v_eff, nq], eval_tip)
    },
    pile_tip_u, pile_tip_propagate, eval_tip, 5,
    [area: POS, c: POS, nc: POS, sigma_v_eff: POS, nq: POS]
}

/// The nominal capacity of a pile: the sum of the resistances of the segments (side) and of the tip.
///
/// The form with a standard deviation is [`pile_total_capacity_u`] (the derivative of each term is 1).
///
/// Units: N. Range: each value finite and `>= 0`.
///
/// # Errors
/// `OutOfRange` for a value that is negative or not finite.
///
/// ```
/// use ricemath_geotech::pile::pile_total_capacity;
/// assert_eq!(pile_total_capacity(&[100.0, 50.0], 25.0).unwrap(), 175.0);
/// ```
pub fn pile_total_capacity(side: &[f64], tip: f64) -> Result<f64, Error> {
    nonneg(tip, "tip")?;
    let mut sum = tip;
    for s in side {
        nonneg(*s, "side")?;
        sum += *s;
    }
    if sum.is_finite() {
        Ok(sum)
    } else {
        Err(Error::NotFinite { argument: "result" })
    }
}

/// The same as [`pile_total_capacity`] with a standard deviation for each segment and for the tip.
///
/// The terms are independent and the derivative of each is 1, so the variances add. The value is the plain
/// result bit for bit.
///
/// # Errors
/// As the plain call.
///
/// ```
/// use ricemath_geotech::{pile::pile_total_capacity_u, uncertain::Measured};
/// let side = [Measured::new(100.0, 3.0).unwrap(), Measured::new(50.0, 0.0).unwrap()];
/// let r = pile_total_capacity_u(&side, Measured::new(25.0, 4.0).unwrap()).unwrap();
/// assert_eq!((r.value, r.std_dev), (175.0, 5.0));
/// ```
pub fn pile_total_capacity_u(
    side: &[Measured<f64>],
    tip: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    nonneg(tip.value(), "tip")?;
    let mut sum = tip.value();
    let mut std_dev = tip.std_dev();
    for s in side {
        nonneg(s.value(), "side")?;
        sum += s.value();
        std_dev = libm::hypot(std_dev, s.std_dev());
    }
    if sum.is_finite() && std_dev.is_finite() {
        Ok(Uncertain {
            value: sum,
            std_dev,
            warning: None,
        })
    } else {
        Err(Error::NotFinite { argument: "result" }.into())
    }
}

fn eval_allowable(x: &[D<2>; 2]) -> Result<D<2>, Error> {
    // q_ult, fs
    nonneg(x[0].v, "q_ult")?;
    positive(x[1].v, "fs")?;
    Ok(x[0] / x[1])
}

forms! {
    /// The allowable load: `Q_all = Q_ult / FS`. The factor of safety is an argument (UFC 3-220-20 Table 6-12
    /// lists values by method of verification).
    ///
    /// Units: N, and `fs` dimensionless. Range: `q_ult >= 0`, `fs > 0`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::pile::pile_allowable_load;
    /// assert_eq!(pile_allowable_load(900e3, 3.0).unwrap(), 300e3);
    /// ```
    pub fn pile_allowable_load(q_ult: f64, fs: f64) -> Result<f64, Error> {
        value_of(&[q_ult, fs], eval_allowable)
    },
    pile_allowable_load_u, pile_allowable_load_propagate, eval_allowable, 2,
    [q_ult: POS, fs: POS]
}

fn eval_alpha_transition(x: &[D<4>; 4]) -> Result<D<4>, Error> {
    // su, pa, coefficient, exponent
    positive(x[0].v, "su")?;
    positive(x[1].v, "pa")?;
    positive(x[2].v, "coefficient")?;
    if !x[3].v.is_finite() {
        return Err(bad("exponent"));
    }
    Ok((x[0] / x[1]).pow(x[3]) * x[2])
}

forms! {
    /// The form of Eq. 6-9 of UFC 3-220-20 (after Tomlinson 1994) for `alpha` in the transition zone of a
    /// stiff clay under soft clay, along 10 pile widths from the top of the stiff clay:
    /// `alpha = a (su/Pa)^n`. The manual prints `a = 0.28` and `n = -0.44` (printed page 416; the exponent
    /// was read on the page image). Both are arguments: the numbers are not stored in the function.
    /// `pa` is the atmospheric pressure in the unit of `su`. The equation has no printed range; the manual
    /// applies it to stiff clay (`su/Pa` of 0.71 or more, Table 6-16).
    ///
    /// Units: `su`, `pa` in Pa; `coefficient`, `exponent` and the result dimensionless.
    /// Range: `su > 0`, `pa > 0`, `coefficient > 0`, `exponent` finite.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::pile::pile_alpha_transition;
    /// let a = pile_alpha_transition(101325.0, 101325.0, 0.28, -0.44).unwrap();
    /// assert!((a - 0.28).abs() < 1e-15);
    /// ```
    pub fn pile_alpha_transition(su: f64, pa: f64, coefficient: f64, exponent: f64) -> Result<f64, Error> {
        value_of(&[su, pa, coefficient, exponent], eval_alpha_transition)
    },
    pile_alpha_transition_u, pile_alpha_transition_propagate, eval_alpha_transition, 4,
    [su: POS, pa: POS, coefficient: POS, exponent: ANY]
}

fn eval_block(x: &[D<5>; 5]) -> Result<D<5>, Error> {
    // b, l, z, side_shear, base_resistance
    positive(x[0].v, "b")?;
    positive(x[1].v, "l")?;
    positive(x[2].v, "z")?;
    nonneg(x[3].v, "side_shear")?;
    nonneg(x[4].v, "base_resistance")?;
    Ok((x[0] + x[1]) * x[2] * x[3] * 2.0 + x[0] * x[1] * x[4])
}

forms! {
    /// Resistance to block failure of a pile group (the `Rr,gblock` of UFC 3-220-20 Eq. 6-37):
    /// shear along the four sides of the block plus the base resistance of the block:
    /// `R = 2 (B + L) Z tau + B L q_b`. The block is the plan area `B x L` of the group (to the outside of
    /// the outer piles) and the depth `Z` of the pile tips. `side_shear` is the average unit shear
    /// resistance on the sides (for undrained clay, the average `su`); `base_resistance` is the unit base
    /// resistance of the block (for undrained clay, `Nc su`). The manual gives no further formula.
    ///
    /// Units: lengths in m, stresses in Pa, result in N. Range: `b, l, z > 0`, the stresses `>= 0`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::pile::pile_block_capacity;
    /// let r = pile_block_capacity(3.0, 3.0, 10.0, 50e3, 450e3).unwrap();
    /// assert_eq!(r, 2.0 * 6.0 * 10.0 * 50e3 + 9.0 * 450e3);
    /// ```
    pub fn pile_block_capacity(b: f64, l: f64, z: f64, side_shear: f64, base_resistance: f64) -> Result<f64, Error> {
        value_of(&[b, l, z, side_shear, base_resistance], eval_block)
    },
    pile_block_capacity_u, pile_block_capacity_propagate, eval_block, 5,
    [b: POS, l: POS, z: POS, side_shear: POS, base_resistance: POS]
}

fn eval_group(x: &[D<4>; 4]) -> Result<D<4>, Error> {
    // n, single, efficiency, block
    if !(x[0].v.is_finite() && x[0].v >= 1.0) {
        return Err(bad("n"));
    }
    nonneg(x[1].v, "single")?;
    if !(x[2].v.is_finite() && x[2].v > 0.0 && x[2].v <= 1.0) {
        return Err(bad("efficiency"));
    }
    nonneg(x[3].v, "block")?;
    let sum = x[0] * x[1] * x[2];
    // the smaller branch gives the value and the derivative; a tie takes the first
    Ok(if sum.v <= x[3].v { sum } else { x[3] })
}

forms! {
    /// Capacity of a pile group: `R_g = min(n eta R, R_block)` (UFC 3-220-20 Eq. 6-37).
    ///
    /// `efficiency` is an argument (Table 6-26 lists values by soil, cap condition and `s/b`, and the
    /// manual says to interpolate for intermediate spacings). No formula that gives it from the spacing is
    /// printed, so none is built. At a tie of the two terms the derivative is that of the first.
    ///
    /// Units: `single`, `block` in N; `n`, `efficiency` dimensionless. Range: `n >= 1`, `single >= 0`,
    /// `0 < efficiency <= 1`, `block >= 0`.
    ///
    /// # Errors
    /// `OutOfRange` for an argument outside the range.
    ///
    /// ```
    /// use ricemath_geotech::pile::pile_group_capacity;
    /// assert_eq!(pile_group_capacity(9.0, 300e3, 0.8, 3000e3).unwrap(), 2160e3);
    /// assert_eq!(pile_group_capacity(9.0, 300e3, 0.8, 2000e3).unwrap(), 2000e3);
    /// ```
    pub fn pile_group_capacity(n: f64, single: f64, efficiency: f64, block: f64) -> Result<f64, Error> {
        value_of(&[n, single, efficiency, block], eval_group)
    },
    pile_group_capacity_u, pile_group_capacity_propagate, eval_group, 4,
    [n: (1.0, f64::INFINITY), single: POS, efficiency: (0.0, 1.0), block: POS]
}
