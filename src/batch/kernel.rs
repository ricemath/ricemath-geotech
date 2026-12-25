//! Scalar kernels of the batch calls.
//!
//! A kernel handles one chunk of at most `CHUNK` elements. Each element is the plain function, so the
//! bits of a result are the bits of the scalar function by construction.

use crate::Error;

/// The most elements that one kernel call handles.
pub(crate) const CHUNK: usize = 64;

/// The name of the kernel in use.
pub(crate) const NAME: &str = "scalar";

/// The first element error of a chunk: the index in the chunk and the error.
pub(crate) type First = Option<(usize, Error)>;

fn store(slot: &mut f64, result: Result<f64, Error>, i: usize, first: &mut First) {
    match result {
        Ok(v) => *slot = v,
        Err(e) => {
            *slot = f64::NAN;
            if first.is_none() {
                *first = Some((i, e));
            }
        }
    }
}

/// One input slice.
pub(crate) fn chunk1(a: &[f64], out: &mut [f64], f: impl Fn(f64) -> Result<f64, Error>) -> First {
    let mut first = None;
    for (i, (slot, &x)) in out.iter_mut().zip(a).enumerate() {
        store(slot, f(x), i, &mut first);
    }
    first
}

/// Two input slices.
pub(crate) fn chunk2(
    a: &[f64],
    b: &[f64],
    out: &mut [f64],
    f: impl Fn(f64, f64) -> Result<f64, Error>,
) -> First {
    let mut first = None;
    for (i, (slot, (&x, &y))) in out.iter_mut().zip(a.iter().zip(b)).enumerate() {
        store(slot, f(x, y), i, &mut first);
    }
    first
}

/// Three input slices.
pub(crate) fn chunk3(
    a: &[f64],
    b: &[f64],
    c: &[f64],
    out: &mut [f64],
    f: impl Fn(f64, f64, f64) -> Result<f64, Error>,
) -> First {
    let mut first = None;
    for (i, (slot, ((&x, &y), &z))) in out.iter_mut().zip(a.iter().zip(b).zip(c)).enumerate() {
        store(slot, f(x, y, z), i, &mut first);
    }
    first
}
