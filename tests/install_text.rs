//! Install texts of the user pages stay true before and after a release.
//!
//! A package on a registry keeps its page for ever, so a page must never say that a
//! package is absent from a registry. Where a page gives the fallback "If the registry
//! does not have this version, build it from the source:", an install command must
//! come before it. The check reads the pages of the checkout; when a folder is absent
//! (the unpacked crate), its pages are skipped with a message.

use std::fs;
use std::path::{Path, PathBuf};

const ABSENT_PREFIXES: [&str; 3] = ["not on ", "not yet on ", "not in "];
const REGISTRIES: [&str; 6] = ["nuget", "maven central", "npm", "cpan", "pypi", "crates.io"];
const ABSENT_PHRASES: [&str; 4] = [
    "not on a package index",
    "not on packagist",
    "not on the alire index",
    "alire index yet",
];
const FALLBACK: &str = "if the registry does not have this version, build it from the source";
const INSTALL_MARKERS: [&str; 11] = [
    "dotnet add package",
    "npm install",
    "cpanm ",
    "pip install",
    "composer require",
    "alr with",
    "implementation '",
    "<dependency>",
    "go get ",
    "cargo add",
    "install the java package",
];
const SKIPPED_DIRS: [&str; 6] = [
    "target",
    "vendor",
    "worker-notes",
    "planning",
    "expansion",
    "sources",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Collects the Markdown files of the user pages: the root pages, a README in each
/// language folder, and every Markdown file under docs/ except work notes.
fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        eprintln!("install_text: folder {} is absent; skipped", dir.display());
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !SKIPPED_DIRS.contains(&name.as_str()) && !name.starts_with('.') {
                collect(&path, out);
            }
        } else if Path::new(&name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            out.push(path);
        }
    }
}

fn user_pages() -> Vec<(String, String)> {
    let base = root();
    let mut files = Vec::new();
    for top in ["README.md", "CHANGELOG.md"] {
        let path = base.join(top);
        if path.is_file() {
            files.push(path);
        }
    }
    for folder in [
        "docs", "csharp", "vb", "java", "kotlin", "perl", "wasm", "python", "excel", "php", "go",
        "r", "swift", "fortran", "cobol", "ada", "matlab",
    ] {
        let path = base.join(folder);
        if path.is_dir() {
            collect(&path, &mut files);
        } else {
            eprintln!("install_text: folder {folder} is absent; skipped");
        }
    }
    files
        .into_iter()
        .map(|p| {
            let name = p.strip_prefix(&base).unwrap_or(&p).display().to_string();
            let text = fs::read_to_string(&p).unwrap_or_default();
            (name, text)
        })
        .collect()
}

/// Returns one message per problem, each naming the page and the line.
fn problems(page: &str, text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let line_of = |at: usize| lower[..at].matches('\n').count() + 1;
    let mut out = Vec::new();
    for prefix in ABSENT_PREFIXES {
        for registry in REGISTRIES {
            let needle = format!("{prefix}{registry}");
            for (at, _) in lower.match_indices(&needle) {
                out.push(format!(
                    "{page}:{}: absent-registry sentence \"{needle}\"",
                    line_of(at)
                ));
            }
        }
    }
    for phrase in ABSENT_PHRASES {
        for (at, _) in lower.match_indices(phrase) {
            out.push(format!(
                "{page}:{}: absent-registry sentence \"{phrase}\"",
                line_of(at)
            ));
        }
    }
    for (at, _) in lower.match_indices(FALLBACK) {
        let before = &lower[..at];
        if !INSTALL_MARKERS.iter().any(|m| before.contains(m)) {
            out.push(format!(
                "{page}:{}: build fallback has no install command before it",
                line_of(at)
            ));
        }
    }
    out
}

#[test]
fn pages_have_no_absent_registry_sentence_and_install_comes_first() {
    let mut all = Vec::new();
    for (name, text) in user_pages() {
        all.extend(problems(&name, &text));
    }
    assert!(all.is_empty(), "install text problems:\n{}", all.join("\n"));
}

#[test]
fn a_page_that_says_not_on_nuget_fails_and_names_the_page() {
    let bad = problems(
        "csharp/README.md",
        "# Title\n\nThe package is not on NuGet yet.\n",
    );
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].starts_with("csharp/README.md:3:"), "{bad:?}");
}

#[test]
fn a_build_fallback_without_install_command_fails() {
    let bad = problems(
        "java/README.md",
        "Intro.\n\nIf the registry does not have this version, build it from the source:\n",
    );
    assert_eq!(bad.len(), 1, "{bad:?}");
    let good = problems(
        "java/README.md",
        "Install:\n\n```xml\n<dependency>\n```\n\nIf the registry does not have this version, build it from the source:\n",
    );
    assert!(good.is_empty(), "{good:?}");
}
