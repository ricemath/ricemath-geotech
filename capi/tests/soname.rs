//! The shared library names itself: its SONAME is the short name, and a program linked with the full
//! path of the file needs the short name only (Linux, read with `readelf -d`).
#![cfg(target_os = "linux")]
#![expect(
    clippy::expect_used,
    reason = "a failed build or tool is a failed test, with its message"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_geotech_capi.so";

fn target_dir() -> PathBuf {
    let dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_TARGET_TMPDIR"))
                .parent()
                .expect("target dir")
                .to_path_buf()
        });
    if dir.is_absolute() {
        dir
    } else {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(dir)
    }
}

fn shared_library() -> Option<PathBuf> {
    let root = target_dir();
    let target = std::env::var("TARGET").unwrap_or_else(|_| env!("TARGET").to_string());
    let candidates = [
        root.join("debug").join(SHORT),
        root.join("release").join(SHORT),
        root.join(&target).join("debug").join(SHORT),
        root.join(&target).join("release").join(SHORT),
    ];
    if let Some(path) = candidates.into_iter().find(|path| path.is_file()) {
        return Some(path);
    }

    let is_musl = cfg!(target_env = "musl");
    let is_cross = option_env!("HOST").is_some_and(|host| host != target);
    if is_musl || is_cross {
        println!("shared C library unavailable for musl or cross-target test; skipping SONAME check");
        return None;
    }

    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-geotech-capi",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("cargo build");
    assert!(status.success(), "cargo build of the C library failed");
    let candidates = [
        root.join("debug").join(SHORT),
        root.join("release").join(SHORT),
        root.join(&target).join("debug").join(SHORT),
        root.join(&target).join("release").join(SHORT),
    ];
    let path = candidates.into_iter().find(|path| path.is_file());
    assert!(path.is_some(), "missing shared library {}", SHORT);
    path
}

fn readelf_dynamic(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn soname(path: &Path) -> Option<String> {
    readelf_dynamic(path).lines().find_map(|line| {
        let rest = line.split("Library soname: [").nth(1)?;
        rest.split(']').next().map(str::to_string)
    })
}

fn needed(path: &Path) -> Vec<String> {
    readelf_dynamic(path)
        .lines()
        .filter_map(|line| {
            let rest = line.split("Shared library: [").nth(1)?;
            rest.split(']').next().map(str::to_string)
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let Some(lib) = shared_library() else { return };
    assert_eq!(soname(&lib).as_deref(), Some(SHORT));
}

#[test]
fn program_linked_with_full_path_needs_short_name_only() {
    let Some(lib) = shared_library() else { return };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let source = dir.join("soname_probe.c");
    let program = dir.join("soname_probe");
    fs::write(&source, "int main(void) { return 0; }\n").expect("write probe");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg("-o")
        .arg(&program)
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .status()
        .expect("cc");
    assert!(status.success(), "link with the full path failed");
    let names = needed(&program);
    assert!(names.iter().any(|n| n == SHORT), "NEEDED is {names:?}");
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {names:?}"
    );
}
