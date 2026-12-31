//! Each line of `spec/config_cases.tsv` through the C calls gives the result of the Rust calls.
use core::ffi::c_void;
use ricemath_geotech::settings::Settings;
use ricemath_geotech_capi::*;

fn rows() -> Result<Vec<Vec<String>>, std::io::Error> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../spec/config_cases.tsv"
    ))?;
    Ok(text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect())
}

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\t", "\t")
}

fn code(kind: &str) -> Result<i32, String> {
    Ok(match kind {
        "UnknownKey" => RM_GEOTECH_ERR_CFG_UNKNOWN_KEY,
        "UnknownSet" => RM_GEOTECH_ERR_CFG_UNKNOWN_SET,
        "BadNumber" => RM_GEOTECH_ERR_CFG_BAD_NUMBER,
        "OutOfRange" => RM_GEOTECH_ERR_CFG_OUT_OF_RANGE,
        "NegativeStdDev" => RM_GEOTECH_ERR_CFG_NEGATIVE_STD_DEV,
        "BadSyntax" => RM_GEOTECH_ERR_CFG_BAD_SYNTAX,
        "TooDeep" => RM_GEOTECH_ERR_CFG_TOO_DEEP,
        "DuplicateKey" => RM_GEOTECH_ERR_CFG_DUPLICATE_KEY,
        "DuplicateSection" => RM_GEOTECH_ERR_CFG_DUPLICATE_SECTION,
        "NotSupported" => RM_GEOTECH_ERR_CFG_NOT_SUPPORTED,
        other => return Err(format!("unknown kind {other}")),
    })
}

fn block() -> Settings {
    Settings::DEFAULT
}

fn blank() -> rm_geotech_detail {
    config_error_status(&ricemath_geotech::config::ConfigError {
        kind: ricemath_geotech::config::ConfigErrorKind::BadSyntax,
        line: 0,
        start: 0,
        end: 0,
    })
    .1
}

#[test]
fn c_calls_give_the_cases_of_the_rust_calls() -> Result<(), Box<dyn core::error::Error>> {
    let cases = rows()?;
    assert!(cases.len() >= 41);
    for c in &cases {
        let (id, form, text, expect) = (&c[0], &c[1], unescape(&c[2]), &c[3]);
        let mut s = block();
        let sp = (&raw mut s).cast::<c_void>();
        let mut d = blank();
        let mut n = 0usize;
        // SAFETY: `s` is a valid aligned settings block and the text outlives the call.
        // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
        let status = {
            if form == "yaml" {
                // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
                unsafe {
                    rm_geotech_settings_apply_yaml(
                        sp,
                        text.as_ptr().cast(),
                        text.len(),
                        &raw mut n,
                        &raw mut d,
                    )
                }
            } else {
                // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
                unsafe {
                    rm_geotech_settings_apply_env_text(
                        sp,
                        text.as_ptr().cast(),
                        text.len(),
                        &raw mut n,
                        &raw mut d,
                    )
                }
            }
        };
        let words: Vec<&str> = expect.split(' ').collect();
        if words[0] == "ok" {
            assert_eq!(status, RM_GEOTECH_OK, "{id}");
            assert_eq!(n, words[1].parse::<usize>()?, "{id}");
        } else {
            assert_eq!(status, code(words[1])?, "{id}");
            assert_eq!(d.kind, status, "{id}");
            assert_eq!(d.line, words[2].parse::<u32>()?, "{id}");
            assert!(
                d.start <= d.end && (d.end as usize) <= text.len(),
                "{id} span"
            );
            assert_eq!(n, 0, "{id}: output unchanged");
        }
        for check in c
            .get(4)
            .map_or("", String::as_str)
            .split(';')
            .filter(|x| !x.is_empty())
        {
            let (key, vs) = check.split_once('=').ok_or("no =")?;
            let (v, sd) = vs.split_once(' ').ok_or("no space")?;
            let mut m = rm_geotech_measured {
                value: -1.0,
                std_dev: -1.0,
            };
            // SAFETY: valid block, key text and output.
            // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
            let st = unsafe {
                rm_geotech_settings_get(
                    sp,
                    key.as_ptr().cast(),
                    key.len(),
                    &raw mut m,
                    core::ptr::null_mut(),
                )
            };
            assert_eq!(st, RM_GEOTECH_OK, "{id} {key}");
            assert_eq!(m.value, v.parse::<f64>()?, "{id} {key}");
            assert_eq!(m.std_dev, sd.parse::<f64>()?, "{id} {key} sd");
        }
    }
    Ok(())
}
#[test]
fn each_null_pointer_gives_its_status() {
    let mut s = block();
    let sp = (&raw mut s).cast::<c_void>();
    let key = "constants.speed_of_light";
    let kp = key.as_ptr().cast();
    let null = core::ptr::null_mut::<rm_geotech_detail>();
    let mut m = rm_geotech_measured {
        value: 0.0,
        std_dev: 0.0,
    };
    let mut d = blank();
    let mut need = 0usize;
    let mut fp = 0u64;
    let np = RM_GEOTECH_ERR_NULL_POINTER;
    // SAFETY: each call gets a null pointer on purpose; the others are valid.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    {
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_default(core::ptr::null_mut(), &raw mut d) },
            np
        );
        assert_eq!(d.kind, np);
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_get(core::ptr::null(), kp, key.len(), &raw mut m, null) },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_get(sp, core::ptr::null(), 1, &raw mut m, null) },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_get(sp, kp, key.len(), core::ptr::null_mut(), null) },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_set(core::ptr::null_mut(), kp, key.len(), 1.0, 0.0, null)
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_set(sp, core::ptr::null(), 1, 1.0, 0.0, null) },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_set_fraction(core::ptr::null_mut(), kp, key.len(), 1, 2, null)
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_set_fraction(sp, core::ptr::null(), 1, 1, 2, null) },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_set_named(core::ptr::null_mut(), kp, key.len(), kp, 1, null)
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_set_named(sp, kp, key.len(), core::ptr::null(), 1, null) },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_apply_yaml(
                    core::ptr::null_mut(),
                    kp,
                    1,
                    core::ptr::null_mut(),
                    null,
                )
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_apply_yaml(
                    sp,
                    core::ptr::null(),
                    1,
                    core::ptr::null_mut(),
                    null,
                )
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_apply_env_text(
                    core::ptr::null_mut(),
                    kp,
                    1,
                    core::ptr::null_mut(),
                    null,
                )
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_apply_env_text(
                    sp,
                    core::ptr::null(),
                    1,
                    core::ptr::null_mut(),
                    null,
                )
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_apply_env_var(
                    core::ptr::null_mut(),
                    kp,
                    1,
                    kp,
                    1,
                    core::ptr::null_mut(),
                    null,
                )
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_apply_env_var(
                    sp,
                    core::ptr::null(),
                    1,
                    kp,
                    1,
                    core::ptr::null_mut(),
                    null,
                )
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_apply_env_var(
                    sp,
                    kp,
                    1,
                    core::ptr::null(),
                    1,
                    core::ptr::null_mut(),
                    null,
                )
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_yaml(
                    core::ptr::null(),
                    core::ptr::null_mut(),
                    0,
                    &raw mut need,
                    null,
                )
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_yaml(sp, core::ptr::null_mut(), 0, core::ptr::null_mut(), null)
            },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_fingerprint(core::ptr::null(), &raw mut fp, null) },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_fingerprint(sp, core::ptr::null_mut(), null) },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_validate(core::ptr::null(), null) },
            np
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_info(
                    0,
                    0,
                    core::ptr::null_mut(),
                    0,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    null,
                )
            },
            np
        );
    }
    assert_eq!(s, Settings::DEFAULT);
}

#[test]
fn yaml_fingerprint_info_and_errors() -> Result<(), Box<dyn core::error::Error>> {
    let mut s = block();
    let sp = (&raw mut s).cast::<c_void>();
    let null = core::ptr::null_mut::<rm_geotech_detail>();
    assert!(rm_geotech_settings_size() >= size_of::<Settings>());
    assert_eq!(rm_geotech_settings_align(), align_of::<Settings>());
    let mut need = 0usize;
    // SAFETY: valid block and outputs; the buffer has `need` bytes after the first call.
    // SAFETY: inputs are live test values or deliberate null pointers; outputs are writable local buffers.
    {
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_yaml(sp, core::ptr::null_mut(), 0, &raw mut need, null) },
            RM_GEOTECH_ERR_BUFFER_TOO_SMALL
        );
        let mut buf = vec![0x55u8; need];
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_yaml(sp, buf.as_mut_ptr().cast(), need - 1, &raw mut need, null)
            },
            RM_GEOTECH_ERR_BUFFER_TOO_SMALL
        );
        assert!(buf.iter().all(|b| *b == 0x55));
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_yaml(sp, buf.as_mut_ptr().cast(), need, &raw mut need, null)
            },
            RM_GEOTECH_OK
        );
        let want = Settings::DEFAULT.yaml().to_string();
        assert_eq!(&buf[..need - 1], want.as_bytes());
        assert_eq!(buf[need - 1], 0);
        let mut fp = 0u64;
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_fingerprint(sp, &raw mut fp, null) },
            RM_GEOTECH_OK
        );
        assert_eq!(fp, Settings::DEFAULT.fingerprint());
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_validate(sp, null) },
            RM_GEOTECH_OK
        );
        let key = "constants.speed_of_light";
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_set(sp, key.as_ptr().cast(), key.len(), 3e8, -1.0, null) },
            RM_GEOTECH_ERR_CFG_NEGATIVE_STD_DEV
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe { rm_geotech_settings_set(sp, key.as_ptr().cast(), key.len(), 3e8, 0.0, null) },
            RM_GEOTECH_OK
        );
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_set_fraction(
                    sp,
                    key.as_ptr().cast(),
                    key.len(),
                    600_000_000,
                    2,
                    null,
                )
            },
            RM_GEOTECH_OK
        );
        assert_eq!(s.get(key).ok_or("no key")?.value(), 3e8);
        let (set, field) = ("codata2022", "constants");
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_set_named(
                    sp,
                    field.as_ptr().cast(),
                    field.len(),
                    set.as_ptr().cast(),
                    set.len(),
                    null,
                )
            },
            RM_GEOTECH_OK
        );
        assert_eq!(s, Settings::DEFAULT);
        let mut used = 9i32;
        let (n, v) = ("HOME", "x");
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_apply_env_var(
                    sp,
                    n.as_ptr().cast(),
                    n.len(),
                    v.as_ptr().cast(),
                    1,
                    &raw mut used,
                    null,
                )
            },
            RM_GEOTECH_OK
        );
        assert_eq!(used, 0);
        let count = rm_geotech_settings_info_count();
        assert_eq!(count, Settings::info().len());
        let mut sz = 0usize;
        let mut ex = 0i32;
        let mut b = [core::ffi::c_char::default(); 256];
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_info(
                    0,
                    RM_GEOTECH_INFO_KEY,
                    b.as_mut_ptr(),
                    256,
                    &raw mut sz,
                    &raw mut ex,
                    null,
                )
            },
            RM_GEOTECH_OK
        );
        assert_eq!(sz, Settings::info()[0].key.len() + 1);
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_info(
                    count,
                    0,
                    b.as_mut_ptr(),
                    256,
                    &raw mut sz,
                    &raw mut ex,
                    null,
                )
            },
            RM_GEOTECH_ERR_BAD_INDEX
        );
        let bad = [0xffu8];
        assert_eq!(
            // SAFETY: the call uses live local buffers or a deliberate null input tested by the export.
            unsafe {
                rm_geotech_settings_apply_yaml(
                    sp,
                    bad.as_ptr().cast(),
                    1,
                    core::ptr::null_mut(),
                    null,
                )
            },
            RM_GEOTECH_ERR_BAD_UTF8
        );
    }
    Ok(())
}
