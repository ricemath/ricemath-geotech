//! C interface of `ricemath-geotech`: status codes, the settings record and the config text.
//!
//! Each export is `rm_geotech_<name>` and gives an `i32` status (0 is success). `unsafe` is only at the C
//! boundary and each use has a `// SAFETY:` comment. No allocation, no thread-local state and no panic
//! through the boundary. After an error the outputs are unchanged.
//! `tools/gen_capi.py` writes `capi/include/ricemath_geotech.h` from this file.

use core::ffi::{c_char, c_void};
use core::fmt::Write;
use core::mem::{align_of, size_of};
use core::panic::AssertUnwindSafe;
use core::slice;
use ricemath_geotech::Error;
use ricemath_geotech::config::{ConfigError, ConfigErrorKind};
use ricemath_geotech::settings::Settings;
use ricemath_geotech::uncertain::{Budget, Measured, Uncertain, UncertainError, WarningKind};
use std::panic::catch_unwind;

/// Ok status or metadata selector.
pub const RM_GEOTECH_OK: i32 = 0;
/// Err null pointer status or metadata selector.
pub const RM_GEOTECH_ERR_NULL_POINTER: i32 = 1;
/// Err internal status or metadata selector.
pub const RM_GEOTECH_ERR_INTERNAL: i32 = 2;
/// Err out of range status or metadata selector.
pub const RM_GEOTECH_ERR_OUT_OF_RANGE: i32 = 3;
/// Err not finite status or metadata selector.
pub const RM_GEOTECH_ERR_NOT_FINITE: i32 = 4;
/// Err bad std dev status or metadata selector.
pub const RM_GEOTECH_ERR_BAD_STD_DEV: i32 = 5;
/// Err bad correlation status or metadata selector.
pub const RM_GEOTECH_ERR_BAD_CORRELATION: i32 = 6;
/// Err unavailable status or metadata selector.
pub const RM_GEOTECH_ERR_UNAVAILABLE: i32 = 7;
/// Err bad utf8 status or metadata selector.
pub const RM_GEOTECH_ERR_BAD_UTF8: i32 = 8;
/// Err misaligned status or metadata selector.
pub const RM_GEOTECH_ERR_MISALIGNED: i32 = 9;
/// Err buffer too small status or metadata selector.
pub const RM_GEOTECH_ERR_BUFFER_TOO_SMALL: i32 = 10;
/// Err bad index status or metadata selector.
pub const RM_GEOTECH_ERR_BAD_INDEX: i32 = 11;
/// Err length status or metadata selector.
pub const RM_GEOTECH_ERR_LENGTH: i32 = 12;
/// Err cfg unknown key status or metadata selector.
pub const RM_GEOTECH_ERR_CFG_UNKNOWN_KEY: i32 = 32;
/// Err cfg unknown set status or metadata selector.
pub const RM_GEOTECH_ERR_CFG_UNKNOWN_SET: i32 = 33;
/// Err cfg bad number status or metadata selector.
pub const RM_GEOTECH_ERR_CFG_BAD_NUMBER: i32 = 34;
/// Err cfg out of range status or metadata selector.
pub const RM_GEOTECH_ERR_CFG_OUT_OF_RANGE: i32 = 35;
/// Err cfg negative std dev status or metadata selector.
pub const RM_GEOTECH_ERR_CFG_NEGATIVE_STD_DEV: i32 = 36;
/// Err cfg bad syntax status or metadata selector.
pub const RM_GEOTECH_ERR_CFG_BAD_SYNTAX: i32 = 37;
/// Err cfg too deep status or metadata selector.
pub const RM_GEOTECH_ERR_CFG_TOO_DEEP: i32 = 38;
/// Err cfg duplicate key status or metadata selector.
pub const RM_GEOTECH_ERR_CFG_DUPLICATE_KEY: i32 = 39;
/// Err cfg duplicate section status or metadata selector.
pub const RM_GEOTECH_ERR_CFG_DUPLICATE_SECTION: i32 = 40;
/// Err cfg not supported status or metadata selector.
pub const RM_GEOTECH_ERR_CFG_NOT_SUPPORTED: i32 = 41;
/// Warn none status or metadata selector.
pub const RM_GEOTECH_WARN_NONE: i32 = 0;
/// Warn near limit status or metadata selector.
pub const RM_GEOTECH_WARN_NEAR_LIMIT: i32 = 1;
/// Warn outside calibration status or metadata selector.
pub const RM_GEOTECH_WARN_OUTSIDE_CALIBRATION: i32 = 2;
/// Info key status or metadata selector.
pub const RM_GEOTECH_INFO_KEY: i32 = 0;
/// Info unit status or metadata selector.
pub const RM_GEOTECH_INFO_UNIT: i32 = 1;
/// Info citation status or metadata selector.
pub const RM_GEOTECH_INFO_CITATION: i32 = 2;
/// Info locator status or metadata selector.
pub const RM_GEOTECH_INFO_LOCATOR: i32 = 3;
/// Info text status or metadata selector.
pub const RM_GEOTECH_INFO_TEXT: i32 = 4;

/// A measured number.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_measured {
    /// Value.
    pub value: f64,
    /// Standard deviation in the same units as value.
    pub std_dev: f64,
}

/// An uncertain result. `warning_input` is a text with a final zero byte.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_uncertain {
    /// Value.
    pub value: f64,
    /// Standard deviation in the same units as value.
    pub std_dev: f64,
    /// Warning status code.
    pub warning_kind: i32,
    /// Zero-terminated name of the input that raised the warning.
    pub warning_input: [c_char; 32],
}

/// The budget of an estimate.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_budget {
    /// Value.
    pub value: f64,
    /// From inputs.
    pub from_inputs: f64,
    /// From settings.
    pub from_settings: f64,
    /// Scatter.
    pub scatter: f64,
    /// Total.
    pub total: f64,
    /// Warning status code.
    pub warning_kind: i32,
    /// Zero-terminated name of the input that raised the warning.
    pub warning_input: [c_char; 32],
}

/// The detail of an error. `argument` and `reason` are texts with a final zero byte.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_geotech_detail {
    /// Status code identifying the error.
    pub kind: i32,
    /// Zero-terminated name of the rejected argument.
    pub argument: [c_char; 32],
    /// Zero-terminated explanation of an unavailable result.
    pub reason: [c_char; 48],
    /// One-based source line, or zero when no text was parsed.
    pub line: u32,
    /// Start byte offset of the rejected text.
    pub start: u32,
    /// End byte offset of the rejected text.
    pub end: u32,
}

fn text_into<const N: usize>(out: &mut [c_char; N], s: &str) {
    *out = [0; N];
    for (slot, b) in out.iter_mut().take(N - 1).zip(s.bytes()) {
        *slot = c_char::from_ne_bytes([b]);
    }
}

fn warning_parts(w: Option<ricemath_geotech::uncertain::Warning>) -> (i32, [c_char; 32]) {
    let mut text = [0; 32];
    match w {
        None => (RM_GEOTECH_WARN_NONE, text),
        Some(w) => {
            text_into(&mut text, w.input);
            let kind = match w.kind {
                WarningKind::NearLimit => RM_GEOTECH_WARN_NEAR_LIMIT,
                _ => RM_GEOTECH_WARN_OUTSIDE_CALIBRATION,
            };
            (kind, text)
        }
    }
}

/// The C form of an uncertain result.
#[must_use]
pub fn uncertain_to_c(u: &Uncertain<f64>) -> rm_geotech_uncertain {
    let (warning_kind, warning_input) = warning_parts(u.warning);
    rm_geotech_uncertain {
        value: u.value,
        std_dev: u.std_dev,
        warning_kind,
        warning_input,
    }
}

/// The C form of a budget.
#[must_use]
pub fn budget_to_c(b: &Budget<f64>) -> rm_geotech_budget {
    let (warning_kind, warning_input) = warning_parts(b.warning);
    rm_geotech_budget {
        value: b.value,
        from_inputs: b.from_inputs,
        from_settings: b.from_settings,
        scatter: b.scatter,
        total: b.total,
        warning_kind,
        warning_input,
    }
}

fn blank_detail(kind: i32) -> rm_geotech_detail {
    rm_geotech_detail {
        kind,
        argument: [0; 32],
        reason: [0; 48],
        line: 0,
        start: 0,
        end: 0,
    }
}

/// The status and the detail of an [`Error`].
#[must_use]
pub fn error_status(e: &Error) -> (i32, rm_geotech_detail) {
    let (code, arg) = match e {
        Error::OutOfRange { argument } => (RM_GEOTECH_ERR_OUT_OF_RANGE, *argument),
        Error::NotFinite { argument } => (RM_GEOTECH_ERR_NOT_FINITE, *argument),
        _ => (RM_GEOTECH_ERR_INTERNAL, ""),
    };
    let mut d = blank_detail(code);
    text_into(&mut d.argument, arg);
    (code, d)
}

/// The status and the detail of an [`UncertainError`].
#[must_use]
pub fn uncertain_error_status(e: &UncertainError) -> (i32, rm_geotech_detail) {
    match e {
        UncertainError::Plain(p) => error_status(p),
        UncertainError::BadStdDev { input } => {
            let mut d = blank_detail(RM_GEOTECH_ERR_BAD_STD_DEV);
            text_into(&mut d.argument, input);
            (d.kind, d)
        }
        UncertainError::BadCorrelation { reason } => {
            let mut d = blank_detail(RM_GEOTECH_ERR_BAD_CORRELATION);
            text_into(&mut d.reason, reason);
            (d.kind, d)
        }
        UncertainError::Unavailable(u) => {
            let mut d = blank_detail(RM_GEOTECH_ERR_UNAVAILABLE);
            text_into(&mut d.reason, u.reason);
            (d.kind, d)
        }
        _ => (
            RM_GEOTECH_ERR_INTERNAL,
            blank_detail(RM_GEOTECH_ERR_INTERNAL),
        ),
    }
}

/// The status and the detail of a [`ConfigError`].
#[must_use]
pub fn config_error_status(e: &ConfigError) -> (i32, rm_geotech_detail) {
    let code = match e.kind {
        ConfigErrorKind::UnknownKey => RM_GEOTECH_ERR_CFG_UNKNOWN_KEY,
        ConfigErrorKind::UnknownSet => RM_GEOTECH_ERR_CFG_UNKNOWN_SET,
        ConfigErrorKind::BadNumber => RM_GEOTECH_ERR_CFG_BAD_NUMBER,
        ConfigErrorKind::OutOfRange => RM_GEOTECH_ERR_CFG_OUT_OF_RANGE,
        ConfigErrorKind::NegativeStdDev => RM_GEOTECH_ERR_CFG_NEGATIVE_STD_DEV,
        ConfigErrorKind::BadSyntax => RM_GEOTECH_ERR_CFG_BAD_SYNTAX,
        ConfigErrorKind::TooDeep => RM_GEOTECH_ERR_CFG_TOO_DEEP,
        ConfigErrorKind::DuplicateKey => RM_GEOTECH_ERR_CFG_DUPLICATE_KEY,
        ConfigErrorKind::DuplicateSection => RM_GEOTECH_ERR_CFG_DUPLICATE_SECTION,
        ConfigErrorKind::NotSupported => RM_GEOTECH_ERR_CFG_NOT_SUPPORTED,
        _ => RM_GEOTECH_ERR_INTERNAL,
    };
    let mut d = blank_detail(code);
    d.line = e.line;
    d.start = e.start;
    d.end = e.end;
    (code, d)
}

/// Write the detail (when the pointer is not null) and give the status.
unsafe fn finish(status: i32, d: rm_geotech_detail, detail: *mut rm_geotech_detail) -> i32 {
    if !detail.is_null() {
        // SAFETY: the caller gives a null pointer or a pointer to a writable detail struct.
        unsafe { detail.write(d) };
    }
    status
}

unsafe fn fail(status: i32, detail: *mut rm_geotech_detail) -> i32 {
    // SAFETY: same contract as `finish`.
    unsafe { finish(status, blank_detail(status), detail) }
}

/// Run the body; a panic becomes the internal error.
unsafe fn guard(detail: *mut rm_geotech_detail, f: impl FnOnce() -> i32) -> i32 {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(s) => s,
        // SAFETY: same contract as `finish`.
        Err(_) => unsafe { fail(RM_GEOTECH_ERR_INTERNAL, detail) },
    }
}

unsafe fn text<'a>(p: *const c_char, len: usize) -> Result<&'a str, i32> {
    if p.is_null() {
        return Err(RM_GEOTECH_ERR_NULL_POINTER);
    }
    // SAFETY: the caller gives `len` readable bytes at `p`.
    let bytes = unsafe { slice::from_raw_parts(p.cast::<u8>(), len) };
    core::str::from_utf8(bytes).map_err(|_| RM_GEOTECH_ERR_BAD_UTF8)
}

unsafe fn settings_ref<'a>(p: *const c_void) -> Result<&'a Settings, i32> {
    if p.is_null() {
        return Err(RM_GEOTECH_ERR_NULL_POINTER);
    }
    if (p as usize) % align_of::<Settings>() != 0 {
        return Err(RM_GEOTECH_ERR_MISALIGNED);
    }
    // SAFETY: the caller gives a block that `rm_geotech_settings_default` has filled; it is aligned (checked).
    Ok(unsafe { &*p.cast::<Settings>() })
}

unsafe fn settings_mut<'a>(p: *mut c_void) -> Result<&'a mut Settings, i32> {
    if p.is_null() {
        return Err(RM_GEOTECH_ERR_NULL_POINTER);
    }
    if (p as usize) % align_of::<Settings>() != 0 {
        return Err(RM_GEOTECH_ERR_MISALIGNED);
    }
    // SAFETY: the caller gives a block that `rm_geotech_settings_default` has filled, it is aligned (checked),
    // and the caller has no other access during the call.
    Ok(unsafe { &mut *p.cast::<Settings>() })
}

unsafe fn out_ptr<T>(p: *mut T) -> Result<*mut T, i32> {
    if p.is_null() {
        Err(RM_GEOTECH_ERR_NULL_POINTER)
    } else {
        Ok(p)
    }
}

/// Take the result of a step, or give its status.
macro_rules! tri {
    ($e:expr, $detail:expr) => {
        match $e {
            Ok(v) => v,
            Err(s) => return fail(s, $detail),
        }
    };
}

fn cfg_status(e: &ConfigError, detail: *mut rm_geotech_detail) -> i32 {
    let (s, d) = config_error_status(e);
    // SAFETY: `detail` is null or writable by the contract of every export.
    unsafe { finish(s, d, detail) }
}

/// The size in bytes of the settings block of the caller.
#[unsafe(no_mangle)]
pub extern "C" fn rm_geotech_settings_size() -> usize {
    size_of::<Settings>()
}

/// The alignment in bytes of the settings block of the caller.
#[unsafe(no_mangle)]
pub extern "C" fn rm_geotech_settings_align() -> usize {
    align_of::<Settings>()
}

/// Write the default settings into the block of the caller.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_default(
    settings: *mut c_void,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    if settings.is_null() {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { fail(RM_GEOTECH_ERR_NULL_POINTER, detail) }
                        };
                    }
                    if (settings as usize) % align_of::<Settings>() != 0 {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { fail(RM_GEOTECH_ERR_MISALIGNED, detail) }
                        };
                    }
                    settings.cast::<Settings>().write(Settings::DEFAULT);
                    RM_GEOTECH_OK
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Read a number by key (`name_sd` gives the standard deviation as the value).
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_get(
    settings: *const c_void,
    key: *const c_char,
    key_len: usize,
    out: *mut rm_geotech_measured,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_ref(settings) }
                        },
                        detail
                    );
                    let k = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { text(key, key_len) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_ptr(out) }
                        },
                        detail
                    );
                    match s.get(k) {
                        Some(m) => {
                            {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe {
                                    o.write(rm_geotech_measured {
                                        value: m.value(),
                                        std_dev: m.std_dev(),
                                    })
                                }
                            };
                            RM_GEOTECH_OK
                        }
                        None => cfg_status(
                            &ConfigError {
                                kind: ConfigErrorKind::UnknownKey,
                                line: 0,
                                start: 0,
                                end: abi_span(key_len),
                            },
                            detail,
                        ),
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Set a number (value and standard deviation) by key.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_set(
    settings: *mut c_void,
    key: *const c_char,
    key_len: usize,
    value: f64,
    std_dev: f64,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_mut(settings) }
                        },
                        detail
                    );
                    let k = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { text(key, key_len) }
                        },
                        detail
                    );
                    let Ok(m) = Measured::new(value, std_dev) else {
                        return cfg_status(
                            &ConfigError {
                                kind: ConfigErrorKind::NegativeStdDev,
                                line: 0,
                                start: 0,
                                end: 0,
                            },
                            detail,
                        );
                    };
                    match s.set(k, m) {
                        Ok(()) => RM_GEOTECH_OK,
                        Err(e) => cfg_status(&e, detail),
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Set an exact number by key from the fraction `num / den`.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_set_fraction(
    settings: *mut c_void,
    key: *const c_char,
    key_len: usize,
    num: i64,
    den: i64,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_mut(settings) }
                        },
                        detail
                    );
                    let k = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { text(key, key_len) }
                        },
                        detail
                    );
                    match s.set_fraction(k, num, den) {
                        Ok(()) => RM_GEOTECH_OK,
                        Err(e) => cfg_status(&e, detail),
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Set a field from a named set (for example `constants` from `codata2022`).
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_set_named(
    settings: *mut c_void,
    key: *const c_char,
    key_len: usize,
    set_key: *const c_char,
    set_key_len: usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_mut(settings) }
                        },
                        detail
                    );
                    let k = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { text(key, key_len) }
                        },
                        detail
                    );
                    let n = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { text(set_key, set_key_len) }
                        },
                        detail
                    );
                    match s.set_named(k, n) {
                        Ok(()) => RM_GEOTECH_OK,
                        Err(e) => cfg_status(&e, detail),
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Apply the section `geotech` of the text of a `.yml` file. `applied` (may be null) gets the line count.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_apply_yaml(
    settings: *mut c_void,
    text_in: *const c_char,
    text_len: usize,
    applied: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_mut(settings) }
                        },
                        detail
                    );
                    let t = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { text(text_in, text_len) }
                        },
                        detail
                    );
                    match s.apply_yaml(t) {
                        Ok(n) => {
                            if !applied.is_null() {
                                {
                                    // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                    unsafe { applied.write(n) }
                                };
                            }
                            RM_GEOTECH_OK
                        }
                        Err(e) => cfg_status(&e, detail),
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Apply the lines `RICEMATH_GEOTECH_*` of the text of a `.env` file. `applied` (may be null) gets the count.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_apply_env_text(
    settings: *mut c_void,
    text_in: *const c_char,
    text_len: usize,
    applied: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_mut(settings) }
                        },
                        detail
                    );
                    let t = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { text(text_in, text_len) }
                        },
                        detail
                    );
                    match s.apply_env_text(t) {
                        Ok(n) => {
                            if !applied.is_null() {
                                {
                                    // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                    unsafe { applied.write(n) }
                                };
                            }
                            RM_GEOTECH_OK
                        }
                        Err(e) => cfg_status(&e, detail),
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Apply one environment variable. `used` (may be null) gets 1, or 0 when the name is not for this library.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_apply_env_var(
    settings: *mut c_void,
    name: *const c_char,
    name_len: usize,
    value: *const c_char,
    value_len: usize,
    used: *mut i32,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_mut(settings) }
                        },
                        detail
                    );
                    let n = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { text(name, name_len) }
                        },
                        detail
                    );
                    let v = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { text(value, value_len) }
                        },
                        detail
                    );
                    match s.apply_env_var(n, v) {
                        Ok(u) => {
                            if !used.is_null() {
                                {
                                    // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                    unsafe { used.write(i32::from(u)) }
                                };
                            }
                            RM_GEOTECH_OK
                        }
                        Err(e) => cfg_status(&e, detail),
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

struct SliceWriter<'a> {
    buf: &'a mut [u8],
    pos: usize,
}

impl Write for SliceWriter<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.pos + s.len();
        if let Some(dst) = self.buf.get_mut(self.pos..end) {
            dst.copy_from_slice(s.as_bytes());
        }
        self.pos = end;
        Ok(())
    }
}

/// Write the text of the string `s` with a final zero byte into the buffer, or only count when it is too small.
unsafe fn give_text(
    s: &str,
    buf: *mut c_char,
    cap: usize,
    needed: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    let total = s.len() + 1;
    // SAFETY: `needed` is checked by the caller; `buf` has `cap` writable bytes when it is not null.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            unsafe { needed.write(total) }
        };
        if buf.is_null() || cap < total {
            return {
                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                unsafe { fail(RM_GEOTECH_ERR_BUFFER_TOO_SMALL, detail) }
            };
        }
        let dst = {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            unsafe { slice::from_raw_parts_mut(buf.cast::<u8>(), total) }
        };
        dst[..s.len()].copy_from_slice(s.as_bytes());
        dst[s.len()] = 0;
    }
    RM_GEOTECH_OK
}

/// Write the settings as config text into a buffer. `needed` gets the size with the final zero byte.
/// When the buffer is null or too small the status is the buffer error and the buffer is unchanged.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_yaml(
    settings: *const c_void,
    buf: *mut c_char,
    cap: usize,
    needed: *mut usize,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_ref(settings) }
                        },
                        detail
                    );
                    let n = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_ptr(needed) }
                        },
                        detail
                    );
                    let mut counter = SliceWriter {
                        buf: &mut [],
                        pos: 0,
                    };
                    if write!(counter, "{}", s.yaml()).is_err() {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { fail(RM_GEOTECH_ERR_INTERNAL, detail) }
                        };
                    }
                    let total = counter.pos + 1;
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe { n.write(total) }
                    };
                    if buf.is_null() || cap < total {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { fail(RM_GEOTECH_ERR_BUFFER_TOO_SMALL, detail) }
                        };
                    }
                    let dst = {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe { slice::from_raw_parts_mut(buf.cast::<u8>(), total) }
                    };
                    let mut w = SliceWriter {
                        buf: &mut dst[..total - 1],
                        pos: 0,
                    };
                    let _ = write!(w, "{}", s.yaml());
                    dst[total - 1] = 0;
                    RM_GEOTECH_OK
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// The fingerprint (FNV-1a, 64 bit) of the config text of the settings.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_fingerprint(
    settings: *const c_void,
    out: *mut u64,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_ref(settings) }
                        },
                        detail
                    );
                    let o = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_ptr(out) }
                        },
                        detail
                    );
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe { o.write(s.fingerprint()) }
                    };
                    RM_GEOTECH_OK
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// Check that all settings are in their ranges.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_validate(
    settings: *const c_void,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let s = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { settings_ref(settings) }
                        },
                        detail
                    );
                    match s.validate() {
                        Ok(()) => RM_GEOTECH_OK,
                        Err(e) => cfg_status(&e, detail),
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

/// The number of entries of the settings description.
#[unsafe(no_mangle)]
pub extern "C" fn rm_geotech_settings_info_count() -> usize {
    Settings::info().len()
}

/// One text of the entry `index` of the settings description (`RM_GEOTECH_INFO_*`), with a final zero byte.
/// `needed` gets the size; `exact` (may be null) gets 1 when the default has no standard deviation.
#[unsafe(no_mangle)]
/// # Safety
/// Non-null input pointers must be aligned and readable for their stated lengths; settings
/// must be initialized. Non-null outputs must be aligned, writable and exclusive for the call.
pub unsafe extern "C" fn rm_geotech_settings_info(
    index: usize,
    field: i32,
    buf: *mut c_char,
    cap: usize,
    needed: *mut usize,
    exact: *mut i32,
    detail: *mut rm_geotech_detail,
) -> i32 {
    // SAFETY: the contract of this export is in the header.
    {
        {
            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
            {
                let call = || {
                    let n = tri!(
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { out_ptr(needed) }
                        },
                        detail
                    );
                    let Some(i) = Settings::info().get(index) else {
                        return {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { fail(RM_GEOTECH_ERR_BAD_INDEX, detail) }
                        };
                    };
                    let s = match field {
                        RM_GEOTECH_INFO_KEY => i.key,
                        RM_GEOTECH_INFO_UNIT => i.unit,
                        RM_GEOTECH_INFO_CITATION => i.citation,
                        RM_GEOTECH_INFO_LOCATOR => i.locator,
                        RM_GEOTECH_INFO_TEXT => i.text,
                        _ => {
                            return {
                                // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                                unsafe { fail(RM_GEOTECH_ERR_BAD_INDEX, detail) }
                            };
                        }
                    };
                    if !exact.is_null() {
                        {
                            // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                            unsafe { exact.write(i32::from(i.exact)) }
                        };
                    }
                    {
                        // SAFETY: the export contract requires valid, aligned buffers of the stated lengths and exclusive writable outputs.
                        unsafe { give_text(s, buf, cap, n, detail) }
                    }
                };
                // SAFETY: detail is null or a live writable detail record under the export contract.
                unsafe { guard(detail, call) }
            }
        }
    }
}

#[macro_use]
mod calls;
mod batch_calls;
mod calls_more;
pub mod uncertain_calls;
pub use batch_calls::*;
pub use calls::*;
pub use calls_more::*;
pub use uncertain_calls::*;

/// Keep the low 32 bits of a byte length in the fixed-width C error span.
fn abi_span(length: usize) -> u32 {
    let [a, b, c, d, ..] = length.to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}
