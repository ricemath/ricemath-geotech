//! Exact integer conversions for the fixed-seed regression generators.

/// Convert an integer no larger than 2^53 by composing its exact 32-bit halves.
pub(crate) fn exact_u53(value: u64) -> f64 {
    let [a, b, c, d, e, f, g, h] = value.to_le_bytes();
    f64::from(u32::from_le_bytes([e, f, g, h])) * 4_294_967_296.0
        + f64::from(u32::from_le_bytes([a, b, c, d]))
}
