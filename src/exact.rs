//! Exact numbers: a fraction of two integers is rounded to `f64` one time only (see `spec/exact.md`).

#![expect(
    clippy::indexing_slicing,
    reason = "numeric code: the indices are bounded by the loop limits and the checked lengths"
)]
/// The largest size of a numerator or a denominator: 2^53. An integer of this size is exact in `f64`.
const LIMIT: i64 = 1 << 53;

/// The `f64` nearest to `num/den`, or `None` when `den` is below 1 or when `num` or `den` is above 2^53 in size.
///
/// The two conversions are exact and the one division is correctly rounded.
///
/// ```
/// use ricemath_geotech::exact::fraction;
/// assert_eq!(fraction(1, 2), Some(0.5));
/// assert_eq!(fraction(1, 0), None);
/// assert_eq!(fraction(i64::MIN, 1), None);
/// ```
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)] // both parts are at most 2^53 in size: the conversions are exact
pub const fn fraction(num: i64, den: i64) -> Option<f64> {
    if den < 1 || den > LIMIT || num > LIMIT || num < -LIMIT {
        None
    } else {
        Some(num as f64 / den as f64)
    }
}

/// The same value as [`fraction`] for a `const` item. A fraction that `fraction` refuses stops the build.
// the first functions of the library use it in `const` items
#[expect(
    clippy::panic,
    reason = "a refused fraction in a `const` item stops the build: the call sites are fixed numbers"
)]
pub(crate) const fn ratio(num: i64, den: i64) -> f64 {
    match fraction(num, den) {
        Some(v) => v,
        None => panic!("exact::ratio: the fraction is refused"),
    }
}

/// A fraction `p/q` of the config text: an optional sign, digits, `/`, digits; no space, no point, no exponent.
/// `None` when the text has another form, or `fraction` refuses it.
pub(crate) fn parse_fraction(s: &str) -> Option<f64> {
    let (p, q) = s.split_once('/')?;
    let (neg, digits) = match p.as_bytes().first()? {
        b'-' => (true, &p[1..]),
        b'+' => (false, &p[1..]),
        _ => (false, p),
    };
    let num = digits_of(digits)?;
    let den = digits_of(q)?;
    fraction(if neg { -num } else { num }, den)
}

fn digits_of(s: &str) -> Option<i64> {
    if s.is_empty() {
        return None;
    }
    let mut v: i64 = 0;
    for b in s.bytes() {
        if !b.is_ascii_digit() {
            return None;
        }
        v = v.checked_mul(10)?.checked_add(i64::from(b - b'0'))?;
        if v > LIMIT {
            return None;
        }
    }
    Some(v)
}

/// The smallest `q` of at most 100000 for which a fraction `p/q` gives exactly `v`, when `v` is a number that
/// the written text should show as a fraction (section 4 rule 5 of `spec/exact.md`).
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::float_cmp,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]
// q is at most 100000 and |v| is at most 1e9, so p is below 2^53; the comparisons test exact values
pub(crate) fn text_fraction(v: f64) -> Option<(i64, i64)> {
    if !v.is_finite() || v == libm::trunc(v) || sig_digits(v) <= 15 || libm::fabs(v) > 1e9 {
        return None;
    }
    for q in 2..=100_000_i64 {
        let p = libm::round(v * q as f64) as i64;
        if fraction(p, q) == Some(v) {
            return Some((p, q));
        }
    }
    None
}

/// The number of significant digits of the shortest decimal text of `v`.
fn sig_digits(v: f64) -> usize {
    use core::fmt::Write;
    struct Buf([u8; 40], usize);
    impl Write for Buf {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let b = s.as_bytes();
            let end = self.1 + b.len();
            self.0
                .get_mut(self.1..end)
                .ok_or(core::fmt::Error)?
                .copy_from_slice(b);
            self.1 = end;
            Ok(())
        }
    }
    let mut buf = Buf([0; 40], 0);
    if write!(buf, "{v:e}").is_err() {
        return 0;
    }
    buf.0[..buf.1]
        .iter()
        .take_while(|&&b| b != b'e')
        .filter(|b| b.is_ascii_digit())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const THIRD: f64 = ratio(1, 3);

    #[test]
    fn ratio_in_a_const_has_the_bits_of_fraction() {
        assert_eq!(THIRD.to_bits(), fraction(1, 3).unwrap().to_bits());
    }

    #[test]
    fn limits() {
        assert_eq!(fraction(i64::MIN, 1), None);
        assert_eq!(fraction(1, -1), None);
        assert_eq!(fraction(LIMIT, 1), Some(9_007_199_254_740_992.0));
        assert_eq!(fraction(LIMIT + 1, 1), None);
        assert_eq!(parse_fraction("-1/3"), fraction(-1, 3));
        assert_eq!(parse_fraction("1/0"), None);
        assert_eq!(parse_fraction("1 / 3"), None);
        assert_eq!(parse_fraction("1.5/2"), None);
        assert_eq!(parse_fraction("/3"), None);
        assert_eq!(parse_fraction("1/"), None);
    }

    #[test]
    fn text_fraction_finds_the_smallest_q() {
        assert_eq!(text_fraction(1.0 / 3.0), Some((1, 3)));
        assert_eq!(text_fraction(743.0 / 336.0), Some((743, 336)));
        assert_eq!(text_fraction(0.1), None);
        assert_eq!(text_fraction(6.91), None);
    }
}
