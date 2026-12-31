//! A test of the repository: the workflow files of `.github/workflows/` exist, pin each action by a
//! full commit id, call no other repository, use no old macOS runner and name the Cargo packages.

use std::fs;

const FILES: [&str; 10] = [
    "ci.yml",
    "release-ci.yml",
    "wheels.yml",
    "platform-tests.yml",
    "platform-wheels.yml",
    "c-release.yml",
    "npm.yml",
    "cpan.yml",
    "nuget.yml",
    "maven.yml",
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
    assert!(
        w.contains("tags: ['py-v*']"),
        "wheels.yml must start on py-v tags"
    );
    assert!(
        !w.contains("tags: ['v*']"),
        "wheels.yml must not start on v tags"
    );
    assert_eq!(
        w.matches("id-token: write").count(),
        1,
        "one id-token in wheels.yml"
    );
    assert!(w.contains("environment: pypi") && w.contains("needs: wheels"));
    assert!(w.contains("if: startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(
        w.contains("pattern: wheels-*")
            && w.contains("pypa/gh-action-pypi-publish@ed0c53931b1dc9bd32cbe73a98c7f6766f8a527e")
    );
    let c = read("c-release.yml");
    assert!(c.contains(&format!("LIB_CAPI_PACKAGE: {capi}")));
    assert!(c.contains(&format!("LIB_CAPI_FILE: {}", capi.replace('-', "_"))));
    assert!(c.contains(&format!("LIB_HEADER: {}.h", root.replace('-', "_"))));
    assert!(!c.contains("roots"), "c-release.yml names another library");
}

#[test]
fn github_gate_uses_shared_image_and_fetches_tracked_locks() {
    let ci = read("ci.yml");
    assert!(ci.contains("permissions:\n  contents: read"));
    assert!(ci.contains("runs-on: ubuntu-24.04"));
    assert!(ci.contains("ghcr.io/ricemath/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed"));
    let setup = manifest(".github/workflows/gate-setup.sh");
    let setup_step = ci
        .find("bash .github/workflows/gate-setup.sh")
        .expect("setup step");
    let gate_step = ci.find("run: tools/gate.sh").expect("gate step");
    assert!(setup_step < gate_step, "setup must run before the gate");
    assert!(setup.contains("git ls-files '*Cargo.lock'"));
    assert!(setup.contains("cargo fetch --locked --manifest-path \"$folder/Cargo.toml\""));
}

#[test]
fn nuget_workflow_builds_and_publishes_nothing() {
    let capi = package_name(&manifest("capi/Cargo.toml"));
    let n = read("nuget.yml");
    assert!(n.contains(&format!("LIB_CAPI_PACKAGE: {capi}")));
    assert!(n.contains(&format!("LIB_CAPI_FILE: {}", capi.replace('-', "_"))));
    assert!(n.contains("bash csharp/pack.sh target/csharp/native"));
    assert!(n.contains("permissions:\n  contents: read"));
    assert!(!n.contains("id-token") && !n.contains("nuget push") && !n.contains("NUGET_API_KEY"));
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(n.contains(&format!("rid: {rid}")), "nuget.yml lacks {rid}");
    }
}
