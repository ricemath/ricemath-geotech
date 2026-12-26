//! WebAssembly build of `ricemath-geotech`.
//!
//! The file has the named exports `rm_geotech_*` of the C library (`capi/`): the plain, `_with`, `_u` and
//! `_budget` calls, the batch calls and the settings calls. A pointer is an `i32` offset in the memory of
//! the module. The config text goes in as bytes and the written text comes out in a buffer of the caller.
//! The caller gets memory with `rm_wasm_alloc` and gives it back with `rm_wasm_free`. A length that does
//! not match the block gives an error status and never a trap.
//! `unsafe` is only at this boundary and each use has a `// SAFETY:` comment.
#![expect(
    clippy::std_instead_of_core,
    reason = "kept to keep the result bits and the C boundary as they are"
)]
// `rm_wasm_free` only frees a pointer that the registry holds, so a wrong pointer is a status.
#![expect(
    clippy::not_unsafe_ptr_arg_deref,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]

// Link the C library: its exports are the exports of this module.
pub use ricemath_geotech_capi::*;

use std::collections::BTreeMap;
use std::sync::Mutex;

/// Status of `rm_wasm_free` for a pointer that is not a block of this module.
pub const RM_WASM_ERR_UNKNOWN_BLOCK: i32 = 64;
/// Status of `rm_wasm_free` and of `rm_wasm_alloc_check` for a length that is not the length of the block.
pub const RM_WASM_ERR_BAD_LENGTH: i32 = 65;

/// Blocks that the caller holds: address to length. A block is 8-byte aligned.
static BLOCKS: Mutex<BTreeMap<usize, usize>> = Mutex::new(BTreeMap::new());

fn layout(len: usize) -> Option<std::alloc::Layout> {
    std::alloc::Layout::from_size_align(len.max(1), 8).ok()
}

fn blocks() -> std::sync::MutexGuard<'static, BTreeMap<usize, usize>> {
    BLOCKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Give a block of `len` bytes (zeroed, 8-byte aligned). The result is 0 when `len` is too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_alloc(len: usize) -> *mut u8 {
    let Some(l) = layout(len) else {
        return std::ptr::null_mut();
    };
    // SAFETY: the layout has a non-zero size.
    let p = unsafe { std::alloc::alloc_zeroed(l) };
    if !p.is_null() {
        blocks().insert(p as usize, len);
    }
    p
}

/// The length of a block of `rm_wasm_alloc`, or -1 when the pointer is not a block.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_block_len(ptr: *const u8) -> i32 {
    blocks()
        .get(&(ptr as usize))
        .map_or(-1, |&n| i32::try_from(n).unwrap_or(-1))
}

/// Give a block back. A pointer that is not a block gives `RM_WASM_ERR_UNKNOWN_BLOCK`; a length that
/// differs from the length of the block gives `RM_WASM_ERR_BAD_LENGTH`. The block stays in both cases.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_free(ptr: *mut u8, len: usize) -> i32 {
    let mut map = blocks();
    match map.get(&(ptr as usize)) {
        None => RM_WASM_ERR_UNKNOWN_BLOCK,
        Some(&n) if n != len => RM_WASM_ERR_BAD_LENGTH,
        Some(_) => {
            map.remove(&(ptr as usize));
            if let Some(l) = layout(len) {
                // SAFETY: the pointer came from `alloc_zeroed` with this layout and is removed from the map.
                unsafe { std::alloc::dealloc(ptr, l) };
            }
            RM_GEOTECH_OK
        }
    }
}

/// Check that `ptr` is a block with at least `len` bytes: `RM_GEOTECH_OK`, else an error status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_alloc_check(ptr: *const u8, len: usize) -> i32 {
    match blocks().get(&(ptr as usize)) {
        None => RM_WASM_ERR_UNKNOWN_BLOCK,
        Some(&n) if n < len => RM_WASM_ERR_BAD_LENGTH,
        Some(_) => RM_GEOTECH_OK,
    }
}
