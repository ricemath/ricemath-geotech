//! A test of the repository: the workflow files of `.github/workflows/` exist, pin each action by a
//! full commit id, call no other repository, use no old macOS runner and name the Cargo packages.

use std::fs;

const FILES: [&str; 6] = [
    "ci.yml",
    "release-ci.yml",
    "wheels.yml",
    "platform-tests.yml",
    "platform-wheels.yml",
    "c-release.yml",
];

fn read(name: &str) -> String {
    let path = format!("{}/.github/workflows/{name}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing workflow file {path}"))
}

fn manifest(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("manifest")
}

#[test]
fn all_workflow_files_exist() {
    for f in FILES {
        assert!(!read(f).trim().is_empty(), "{f} is empty");
    }
}

#[test]
fn actions_have_full_commit_ids() {
    for f in FILES.into_iter().chain(["release.yml"]) {
        for line in read(f).lines() {
            let t = line.trim_start().trim_start_matches("- ");
            let Some(rest) = t.strip_prefix("uses:") else {
                continue;
            };
            let target = rest.split('#').next().unwrap().trim();
            if target.starts_with("./") {
                continue;
            }
            let id = target.rsplit('@').next().unwrap();
            assert!(
                target.contains('@') && id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{f}: action without a full commit id: {line}"
            );
        }
    }
}

#[test]
fn no_other_repository_and_no_old_macos() {
    for f in FILES.into_iter().chain(["release.yml"]) {
        let text = read(f);
        assert!(
            !text.contains("uses: ricemath/"),
            "{f} calls another repository"
        );
        assert!(!text.contains("macos-13"), "{f} uses macos-13");
        assert!(!text.contains("macos-14"), "{f} uses macos-14");
    }
}

fn package_name(manifest_text: &str) -> String {
    let line = manifest_text
        .lines()
        .find(|l| l.starts_with("name = "))
        .expect("package name");
    line.trim_start_matches("name = ")
        .trim_matches('"')
        .to_string()
}

#[test]
fn package_names_match_cargo_files() {
    let root = package_name(&manifest("Cargo.toml"));
    let capi = package_name(&manifest("capi/Cargo.toml"));
    let wasm = package_name(&manifest("wasm/Cargo.toml"));
    let py = package_name(&manifest("python/pyproject.toml"));
    let rc = read("release-ci.yml");
    assert!(rc.contains(&format!("crate-name: {root}")));
    assert!(rc.contains(&format!("c-library-package: {capi}")));
    assert!(rc.contains(&format!("wasm-package: {wasm}")));
    let w = read("wheels.yml");
    assert!(w.contains(&format!("c-library-package: {capi}")));
    assert!(w.contains(&format!("python-package: {py}")));
    assert!(w.contains(&format!("library-stem: {}", capi.replace('-', "_"))));
    assert!(w.contains("package-kind: ctypes") && w.contains("c-library-dir: capi"));
    assert!(!w.contains("publish"), "wheels.yml must not publish");
    let c = read("c-release.yml");
    assert!(c.contains(&format!("LIB_CAPI_PACKAGE: {capi}")));
    assert!(c.contains(&format!("LIB_CAPI_FILE: {}", capi.replace('-', "_"))));
    assert!(c.contains(&format!("LIB_HEADER: {}.h", root.replace('-', "_"))));
    assert!(!c.contains("roots"), "c-release.yml names another library");
}
