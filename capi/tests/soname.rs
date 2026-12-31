//! The shared library names itself: its SONAME is the short name, and a program linked with the full
//! path of the file needs the short name only (Linux, read with `readelf -d`).
#![cfg(target_os = "linux")]
#![expect(
    clippy::expect_used,
    reason = "The helper must stop the SONAME regression immediately when a required build or inspection tool fails."
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_geotech_capi.so";

fn target_dir() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .parent()
        .expect("target dir")
        .to_path_buf()
}

fn library_candidates(root: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    for profile in ["debug", "release"] {
        candidates.push(root.join(profile).join(SHORT));
    }
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let dir = entry.path();
            if dir.is_dir() {
                for profile in ["debug", "release"] {
                    candidates.push(dir.join(profile).join(SHORT));
                }
            }
        }
    }
    candidates
}

fn shared_library() -> Option<PathBuf> {
    let root = target_dir();
    let candidates = library_candidates(&root);
    if let Some(path) = candidates.iter().find(|path| path.is_file()) {
        return Some(path.clone());
    }

    let target_dir_name = root
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    let is_musl = cfg!(target_env = "musl");
    let is_cross = target_dir_name.contains('-');
    if is_musl || is_cross {
        use std::io::Write as _;
        writeln!(
            std::io::stdout().lock(),
            "shared C library unavailable for musl or cross-target test; skipping SONAME check"
        )
        .expect("write skip notice");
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
    let path = library_candidates(&root)
        .into_iter()
        .find(|path| path.is_file());
    assert!(path.is_some(), "missing shared library {SHORT}");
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
