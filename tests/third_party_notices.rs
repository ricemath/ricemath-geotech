//! A test of the repository: NOTICE carries the licence text of the compiled-in crates, the libm
//! line points to that text, and the wheel workflow copies NOTICE next to the licence files.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("read file")
}

#[test]
fn notice_has_the_licence_text_of_libm() {
    let notice = read("NOTICE");
    let mark = "==== Licence texts of the code that compiled packages contain ====";
    let section = notice
        .split(mark)
        .nth(1)
        .expect("NOTICE has the section mark");
    assert!(section.contains("---- libm "), "the section names libm");
    assert!(section.contains("Permission is hereby granted, free of charge"));
    assert!(notice.contains("libm (MIT; its licence text is in the section below)"));
    assert!(!notice.contains("libm (MIT OR Apache-2.0)"));
}

#[test]
fn wheel_workflow_copies_notice_with_the_licence_files() {
    let workflow = read(".github/workflows/platform-wheels.yml");
    assert!(workflow.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
    assert!(!workflow.contains("cp LICENSE-MIT LICENSE-APACHE python/\n"));
}

#[test]
fn gate_checks_notice_is_current() {
    let gate = read("tools/gate.sh");
    assert!(gate.contains("python3 -I tools/third_party_notices.py --check"));
}
