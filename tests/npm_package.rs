//! Repository checks for the npm archive and its publishing workflow.
use std::{fs, path::Path};

fn repository_file(folder: &str, name: &str) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(folder).is_dir() {
        eprintln!("npm repository check skipped: {folder} is not in this package");
        return None;
    }
    Some(fs::read_to_string(root.join(folder).join(name)).expect("required npm repository file"))
}

#[test]
fn npm_package_can_ship_and_load_its_module() {
    let Some(package) = repository_file("wasm", "js/package.json") else {
        return;
    };
    assert!(!package.contains("\"private\""));
    assert!(package.contains("\"publishConfig\""));
    assert!(package.contains("\"NOTICE\""));
    let core = repository_file("wasm", "js/core.mjs").expect("wrapper folder");
    assert!(core.contains("export async function load("));
}

#[test]
fn npm_manual_workflow_only_dry_runs() {
    let Some(workflow) = repository_file(".github", "workflows/npm.yml") else {
        return;
    };
    assert!(workflow.contains("tags: ['npm-v*']"));
    assert!(workflow.contains(
        "if: github.event_name == 'workflow_dispatch'\n        run: npm publish --dry-run --access public"
    ));
    let (_, publish) = workflow.split_once("\n  publish:\n").expect("publish job");
    assert!(publish.starts_with(
        "    needs: build\n    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"
    ));
    assert!(
        publish.contains("if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')")
    );
    assert!(publish.contains("environment: npm"));
    assert!(publish.contains("id-token: write"));
    assert!(publish.contains("npm publish --provenance --access public"));
    assert_eq!(workflow.matches("npm publish").count(), 2);
    assert_eq!(workflow.matches("id-token: write").count(), 1);
    assert!(!workflow.contains("secrets."));
}
