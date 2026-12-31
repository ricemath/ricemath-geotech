//! The block calls and the settings text calls on the host.
use ricemath_geotech_wasm::*;

#[test]
fn block_round_trip() {
    let p = rm_wasm_alloc(24);
    assert!(!p.is_null());
    assert_eq!(rm_wasm_block_len(p), 24);
    assert_eq!(rm_wasm_alloc_check(p, 24), RM_GEOTECH_OK);
    assert_eq!(rm_wasm_free(p, 24), RM_GEOTECH_OK);
    assert_eq!(rm_wasm_block_len(p), -1);
}

#[test]
fn wrong_length_gives_an_error_and_keeps_the_block() {
    let p = rm_wasm_alloc(16);
    assert_eq!(rm_wasm_alloc_check(p, 17), RM_WASM_ERR_BAD_LENGTH);
    assert_eq!(rm_wasm_free(p, 15), RM_WASM_ERR_BAD_LENGTH);
    assert_eq!(rm_wasm_block_len(p), 16);
    assert_eq!(rm_wasm_free(p, 16), RM_GEOTECH_OK);
}

#[test]
fn unknown_block_and_double_free_give_an_error() {
    let mut x = 0u8;
    assert_eq!(rm_wasm_free(&raw mut x, 1), RM_WASM_ERR_UNKNOWN_BLOCK);
    let p = rm_wasm_alloc(8);
    assert_eq!(rm_wasm_free(p, 8), RM_GEOTECH_OK);
    assert_eq!(rm_wasm_free(p, 8), RM_WASM_ERR_UNKNOWN_BLOCK);
    assert_eq!(
        rm_wasm_alloc_check(core::ptr::null(), 1),
        RM_WASM_ERR_UNKNOWN_BLOCK
    );
}

#[test]
fn zero_length_block_works() {
    let p = rm_wasm_alloc(0);
    assert!(!p.is_null());
    assert_eq!(rm_wasm_free(p, 0), RM_GEOTECH_OK);
}

#[test]
fn settings_block_from_the_allocator_takes_the_default() {
    let n = rm_geotech_settings_size();
    let sp = rm_wasm_alloc(n);
    // SAFETY: the block is live, aligned to 8 and has the size of the settings record.
    let mut d = unsafe { core::mem::zeroed::<rm_geotech_detail>() };
    assert_eq!(
        // SAFETY: sp is a live aligned allocation of settings_size bytes and d is writable.
        unsafe { rm_geotech_settings_default(sp.cast(), &raw mut d) },
        RM_GEOTECH_OK
    );
    assert_eq!(
        // SAFETY: the previous call initialized sp and d remains writable.
        unsafe { rm_geotech_settings_validate(sp.cast(), &raw mut d) },
        RM_GEOTECH_OK
    );
    assert_eq!(rm_wasm_free(sp, n), RM_GEOTECH_OK);
}
