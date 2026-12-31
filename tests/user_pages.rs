//! Tests of the user page check: `tools/check_pages.py`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Given the repository, when the check runs, then it exits 0 and it counts the pages.
#[test]
fn check_passes_on_the_repository() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("user pages: ok"));
}

/// Given a page without the footer, when the check runs, then it fails and names the page.
#[test]
fn check_fails_on_a_page_without_the_footer() {
    let dir = std::env::temp_dir().join(format!("user_pages_{}", std::process::id()));
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::copy(
        root().join("tools/check_pages.py"),
        dir.join("tools/check_pages.py"),
    )
    .unwrap();
    fs::write(
        dir.join("README.md"),
        "# ricemath-geotech\n\n**Languages:** none\n\n## Release notes\n\nNone.\n",
    )
    .unwrap();
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(err.contains("README.md: missing: justanyone.com"), "{err}");
    fs::remove_dir_all(&dir).ok();
}

/// Given README.md, when it is read, then it has the four parts and no text about the work on the repository.
#[test]
fn readme_has_the_user_parts() {
    let text = fs::read_to_string(root().join("README.md")).unwrap();
    assert!(text.starts_with("# ricemath-geotech\n"));
    for part in [
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Release notes",
    ] {
        assert!(text.contains(part), "missing {part}");
    }
    for bad in ["in development", "PLAN.md", "factory-progress"] {
        assert!(!text.contains(bad), "found {bad}");
    }
}

/// Given the C page, when its prose and headings are read, then build details stay in technical notes before the footer.
#[test]
fn c_api_page_keeps_build_details_in_technical_notes() {
    let text = fs::read_to_string(root().join("docs/c-api.md")).unwrap();
    let mut in_code = false;
    let mut in_notes = false;
    let mut last_section = "";
    for line in text.lines().take_while(|line| *line != "---") {
        if line.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if let Some(heading) = lower.strip_prefix("## ") {
            assert!(
                !["status", "lint and tests", "lint", "tests", "test"].contains(&heading),
                "unexpected section: {line}"
            );
            last_section = line;
            in_notes = heading == "technical notes";
        }
        if line.starts_with('#') {
            assert!(
                !lower.contains("(owner steps)"),
                "unexpected heading: {line}"
            );
        }
        if !in_notes {
            for phrase in [
                "the gate",
                "gate.sh",
                "gate green",
                "owner step",
                "owner check",
                "the owner",
                "owner decision",
                "later task",
                "later row",
                "(d54)",
                "(d55)",
            ] {
                assert!(!lower.contains(phrase), "unexpected prose: {line}");
            }
        }
    }
    assert_eq!(last_section, "## Technical notes");
    let (_, footer) = text.split_once("\n---\n").expect("page footer");
    let (_, after_notice) = footer
        .split_once("at your option.")
        .expect("licence notice");
    let mut trailing = after_notice.trim();
    while let Some(comment) = trailing.strip_prefix("<!--") {
        let (_, rest) = comment.split_once("-->").expect("closed footer comment");
        trailing = rest.trim();
    }
    assert!(trailing.is_empty(), "unexpected text after the footer");
}

fn page() -> String {
    fs::read_to_string(root().join("docs/pages/functions.md")).expect("function page is readable")
}

/// Given the function page, when its sections are read, then readers have words and call guidance.
#[test]
fn function_page_explains_words_and_call_order() {
    let text = page();
    for heading in [
        "In plain words",
        "Words to know",
        "How the parts fit together",
    ] {
        assert!(
            text.contains(&format!("\n## {heading}\n")),
            "missing {heading}"
        );
    }
    for label in ["What you can do with it", "Who uses it", "Main topics"] {
        assert!(text.contains(&format!("**{label}:**")), "missing {label}");
    }
    for section in text.split("\n## ").skip(1).filter(|section| {
        section.starts_with("Module `")
            || section.starts_with("Slopes (")
            || section.starts_with("Piles (")
            || section.starts_with("Liquefaction (")
            || section.starts_with("Batch calls\n")
    }) {
        assert!(
            section.contains("**How it fits:**"),
            "missing guidance: {section}"
        );
    }
    let (_, glossary) = text.split_once("\n## Words to know\n").expect("glossary");
    let glossary = glossary.split("\n## ").next().expect("glossary body");
    assert!(glossary.contains("https://en.wikipedia.org/wiki/"));
    assert!(text.contains("<abbr title=\""));
}

/// Given page links, when local destinations are checked, then all call links resolve.
#[test]
fn function_page_local_links_resolve() {
    let text = page();
    let mut count = 0;
    for rest in text.split("](#").skip(1) {
        let (anchor, _) = rest.split_once(')').expect("closed local link");
        assert!(
            text.contains(&format!("<a id=\"{anchor}\"></a>")),
            "missing {anchor}"
        );
        count += 1;
    }
    assert!(count > 0, "page needs function links");
}

/// Given the page drawings, when their markup is read, then they are local, labelled and passive.
#[test]
fn function_page_has_accessible_local_drawings() {
    let text = page();
    let mut count = 0;
    for rest in text.split("![").skip(1) {
        let (alt, rest) = rest.split_once("](").expect("image alternative text");
        let (target, _) = rest.split_once(')').expect("image destination");
        assert_ne!(alt.trim(), "");
        assert!(
            target.starts_with("../images/")
                && std::path::Path::new(target)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
        );
        let svg = fs::read_to_string(root().join("docs/pages").join(target))
            .expect("linked SVG is readable");
        assert!(svg.len() <= 40 * 1024);
        for required in ["<title", "<desc", "illustration, not to scale"] {
            assert!(
                svg.to_ascii_lowercase().contains(required),
                "missing {required}"
            );
        }
        let lower = svg.to_ascii_lowercase();
        for forbidden in [
            "<script",
            "<foreignobject",
            "<!entity",
            "<!doctype",
            "href=",
            "url(",
            "@font-face",
        ] {
            assert!(!lower.contains(forbidden), "unexpected {forbidden}");
        }
        for attribute in svg
            .split_whitespace()
            .filter_map(|word| word.split_once('='))
        {
            assert!(!attribute.0.to_ascii_lowercase().starts_with("on"));
            if attribute.0 == "font-size" {
                let size = attribute
                    .1
                    .trim_start_matches('"')
                    .split('"')
                    .next()
                    .expect("quoted font size")
                    .parse::<u32>()
                    .expect("font size in px");
                assert!(size >= 12);
            }
        }
        count += 1;
    }
    assert!((1..=4).contains(&count), "expected one to four drawings");
}
