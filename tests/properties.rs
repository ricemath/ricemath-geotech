//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_geotech::bearing::gross_factor_of_safety;
use ricemath_geotech::liquefaction::{liquefaction_safety, magnitude_scaling_factor};
use ricemath_geotech::pile::pile_total_capacity;
use ricemath_geotech::settlement::{
    degree_of_consolidation, point_load_stress, time_factor_from_degree,
};
use ricemath_geotech::slope::{Slice, fellenius_slices};
use ricemath_geotech::soil::{
    effective_vertical_stress, porosity_from_void_ratio, unit_weight_dry, unit_weight_saturated,
    void_ratio_from_porosity,
};
use ricemath_geotech::wall::{rankine_ka, rankine_kp};

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// A few operations of `f64` give the rounding of at most 8 units in the last place.
const ULPS: f64 = 8.0 * f64::EPSILON;

#[test]
fn soil_porosity_and_void_ratio_are_inverse_functions() {
    law(13, [(0.05, 0.95)], |[n]| {
        let e = void_ratio_from_porosity(n).unwrap();
        close("porosity", porosity_from_void_ratio(e).unwrap(), n, ULPS);
    });
}

#[test]
fn soil_saturated_weight_is_above_the_dry_weight() {
    law(17, [(2.4, 2.9), (0.3, 1.5)], |[gs, e]| {
        let dry = unit_weight_dry(gs, e).unwrap();
        let saturated = unit_weight_saturated(gs, e).unwrap();
        assert!(saturated > dry, "Gs {gs}, e {e}: {saturated} <= {dry}");
    });
}

#[test]
fn soil_effective_stress_adds_the_pore_pressure_back() {
    law(19, [(1.0e4, 1.0e6), (0.0, 1.0e4)], |[total, pore]| {
        let effective = effective_vertical_stress(total, pore).unwrap();
        close("total", effective + pore, total, ULPS);
    });
}

#[test]
fn bearing_safety_factor_has_no_unit() {
    law(
        23,
        [(1.0e5, 1.0e7), (1.0e4, 1.0e6), (1.0e-3, 1.0e3)],
        |[ult, q, k]| {
            let factor = gross_factor_of_safety(ult, q).unwrap();
            close(
                "scale",
                gross_factor_of_safety(ult * k, q * k).unwrap(),
                factor,
                ULPS,
            );
            close("value", factor * q, ult, ULPS);
        },
    );
}

#[test]
fn wall_active_and_passive_coefficients_are_reciprocal_for_a_level_fill() {
    law(29, [(0.1, 1.4)], |[phi]| {
        let product = rankine_ka(phi, 0.0).unwrap() * rankine_kp(phi, 0.0).unwrap();
        close("Ka Kp", product, 1.0, 64.0 * f64::EPSILON);
    });
}

#[test]
fn settlement_stress_is_linear_in_the_load_and_falls_with_depth() {
    law(
        31,
        [(1.0e3, 1.0e6), (0.1, 5.0), (0.5, 10.0), (1.01, 3.0)],
        |[p, r, z, k]| {
            let stress = point_load_stress(p, r, z).unwrap();
            close(
                "scale",
                point_load_stress(p * k, r, z).unwrap(),
                stress * k,
                ULPS,
            );
            // Under the load (r = 0) the stress is 3 P / (2 pi z^2), so it falls with the depth.
            let under = point_load_stress(p, 0.0, z).unwrap();
            assert!(
                point_load_stress(p, 0.0, z * k).unwrap() < under,
                "depth {z} {k}"
            );
        },
    );
}

#[test]
fn settlement_time_factor_and_degree_are_inverse_functions() {
    // The documented accuracy of `degree_of_consolidation` is 1e-11; the inverse uses Newton's method.
    law(37, [(0.02, 0.98)], |[u]| {
        let tv = time_factor_from_degree(u).unwrap();
        close("degree", degree_of_consolidation(tv).unwrap(), u, 1e-9);
    });
}

#[test]
fn slope_factor_does_not_change_when_all_forces_have_the_same_scale() {
    law(
        41,
        [
            (1.0e4, 1.0e5),
            (0.2, 0.9),
            (0.05, 0.6),
            (0.1, 1.0),
            (1.0e3, 1.0e4),
            (0.2, 0.8),
        ],
        |[w, a, b, u, c, k]| {
            let slices = |scale: f64| {
                [
                    Slice {
                        weight: w * scale,
                        width: 1.5,
                        alpha: a,
                        u: u * w * 0.1 * scale,
                        c: c * scale,
                        phi: b,
                    },
                    Slice {
                        weight: w * 1.3 * scale,
                        width: 1.5,
                        alpha: b,
                        u: u * w * 0.1 * scale,
                        c: c * scale,
                        phi: b,
                    },
                ]
            };
            let one = fellenius_slices(&slices(1.0)).unwrap();
            close(
                "scale",
                fellenius_slices(&slices(1.0 + k)).unwrap(),
                one,
                64.0 * f64::EPSILON,
            );
        },
    );
}

#[test]
fn pile_capacity_grows_with_the_tip_and_does_not_depend_on_the_order() {
    law(
        43,
        [
            (1.0e4, 1.0e6),
            (1.0e4, 1.0e6),
            (1.0e4, 1.0e6),
            (1.0e4, 1.0e6),
            (1.0, 1.0e5),
        ],
        |[a, b, c, tip, more]| {
            let total = pile_total_capacity(&[a, b, c], tip).unwrap();
            close(
                "order",
                pile_total_capacity(&[c, a, b], tip).unwrap(),
                total,
                ULPS,
            );
            assert!(pile_total_capacity(&[a, b, c], tip + more).unwrap() > total);
        },
    );
}

#[test]
fn liquefaction_scaling_factor_falls_with_the_magnitude_and_safety_with_the_demand() {
    // The exponents of the named sets are negative, so the factor falls when the magnitude grows.
    law(
        47,
        [
            (5.0, 7.4),
            (0.05, 0.6),
            (-3.3, -1.0),
            (0.1, 0.5),
            (0.1, 1.5),
            (1.01, 4.0),
        ],
        |[m, dm, n, crr, csr, k]| {
            let low = magnitude_scaling_factor(m, n).unwrap();
            assert!(
                magnitude_scaling_factor(m + dm, n).unwrap() < low,
                "M {m} n {n}"
            );
            let safety = liquefaction_safety(crr, low, csr).unwrap();
            close(
                "demand",
                liquefaction_safety(crr, low, csr * k).unwrap(),
                safety / k,
                ULPS,
            );
        },
    );
}
