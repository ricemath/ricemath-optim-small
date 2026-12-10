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
fn readme_starts_with_crate_name_and_description() {
    // Given the README, when its first lines are read, then the crate name and a description come first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-optim-small"));
    let intro = lines
        .find(|line| !line.trim().is_empty())
        .expect("introduction");
    assert!(
        !intro.starts_with('#'),
        "introduction paragraph must follow the title"
    );
    assert!(README.contains("cargo add ricemath-optim-small"));
}

#[test]
fn readme_sections_are_in_order() {
    // Given the README, when headings are located, then Install, Example and Citations are in order.
    let install = heading("## Install").expect("## Install");
    let example = heading("## Example").expect("## Example");
    let citations = heading("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    let add = README
        .find("cargo add ricemath-optim-small")
        .expect("cargo add line");
    assert!(install < add && add < example);
    if let Some(other) = heading("## Other languages") {
        assert!(example < other);
    }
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
fn readme_lists_each_language_with_status_and_document() {
    // Given the README, when Other languages is read, then each language has a header, status and link.
    let start = heading("## Other languages").expect("## Other languages");
    let section = &README[start..];
    let section = section[3..]
        .split_once("\n## ")
        .map_or(section, |(body, _)| body);
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut last = 0;
    for (title, document) in languages {
        let marker = format!("\n{title}\n");
        let at = section.find(&marker).expect("language header") + 1;
        assert!(at >= last, "{title} out of order");
        last = at;
        let body = section[at + title.len()..]
            .split("\n### ")
            .next()
            .expect("language body");
        // Only the JavaScript package is on a package registry (npm).
        let on_npm = title == "### WebAssembly and JavaScript"
            && body.contains("npm install @ricemath/optim-small")
            && body.contains("Status: complete, published on npm.");
        let status = on_npm
            || body.contains("Status: complete, not yet published.")
            || body.contains("Status: partial.");
        assert!(status, "{title} has no status");
        assert!(
            body.contains(&format!("]({document})")),
            "{title} has no link"
        );
    }
}
