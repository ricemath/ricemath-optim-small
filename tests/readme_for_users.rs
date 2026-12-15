//! Checks that README.md, the crates.io page, starts with text for Rust users only.

const README: &str = include_str!("../README.md");

/// Returns the byte position of a heading line, or `None` when it is absent.
fn heading(name: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.lines() {
        if line.trim_end() == name {
            return Some(offset);
        }
        offset += line.len() + 1;
    }
    None
}

#[test]
fn readme_starts_with_crate_name_languages_and_description() {
    // Given the README, when its start is read, then the name, the Languages line and a plain description come before Install.
    let mut lines = README.lines().filter(|line| !line.trim().is_empty());
    assert_eq!(lines.next(), Some("# ricemath-optim-small"));
    let languages = lines.next().expect("Languages line");
    assert!(languages.starts_with("**Languages:** [Rust]("));
    let intro = lines.next().expect("introduction");
    assert!(
        !intro.starts_with('#'),
        "description must follow the Languages line"
    );
    let install = heading("## Install").expect("## Install");
    assert!(README.find(intro).expect("intro position") < install);
    assert!(README.contains("cargo add ricemath-optim-small"));
}

#[test]
fn readme_sections_are_in_order() {
    // Given the README, when headings are located, then they come in the order of the page plan.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for name in order {
        let at = heading(name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(at >= last, "{name} is out of order");
        last = at;
    }
    let install = heading("## Install").expect("## Install");
    let quick = heading("## Quick start").expect("## Quick start");
    let add = README
        .find("cargo add ricemath-optim-small")
        .expect("cargo add line");
    assert!(install < add && add < quick);
    assert!(heading("## Other languages").is_none());
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when it is searched, then no factory, branch, owner or publish-state text occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_has_release_notes_footer_and_page_marker() {
    // Given the README, when it is searched, then it has dated release notes, the footer and the page marker.
    let notes = heading("## Release notes").expect("## Release notes");
    let help = heading("## Help").expect("## Help");
    let notes = &README[notes..help];
    assert!(notes.contains("### Rust 0.1.2 (2026-12-14)"));
    assert!(notes.contains("### Rust 0.1.1 (2026-12-08)"));
    assert!(notes.contains("### Rust 0.1.0 (2026-12-08)"));
    assert!(notes.find("0.1.1").expect("0.1.1") < notes.find("0.1.0").expect("0.1.0"));
    assert!(notes.contains("CHANGELOG.md"));
    assert!(README.contains("justanyone.com"));
    assert!(README.contains("Copyright (c) 2026"));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("not yet published"));
}

#[test]
fn readme_links_are_absolute_or_inside_the_page() {
    // Given the README, when its links are read, then each one is an absolute address or a `#` link.
    for tail in README.split("](").skip(1) {
        let target = tail.split(')').next().expect("link target");
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link {target}"
        );
    }
}

#[test]
fn readme_does_not_claim_a_source_was_read() {
    // Given the README, when its Sources section is read, then it makes no claim of reading a paper or book.
    let start = heading("## Sources").expect("## Sources");
    let end = heading("## Release notes").expect("## Release notes");
    let section = &README[start..end];
    assert!(!section.contains("| Read |"));
    assert!(!section.contains("read: none"));
    assert!(section.contains("PROVENANCE.md"));
}
