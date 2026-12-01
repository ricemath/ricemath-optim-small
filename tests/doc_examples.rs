//! README examples and documentation acceptance checks through the public root API.

mod common;

#[test]
fn readme_structure_and_root_function_index() {
    // Given the root exports, when a reader opens the README, then every function is indexed.
    let readme = include_str!("../README.md");
    let headings = [
        "## What you can compute",
        "## Install and minimize a scalar function",
        "## Function index",
        "## Errors and input rules",
        "## Accuracy and validation",
        "## Citations and licence",
    ];
    let mut rest = readme;
    for heading in headings {
        let (_, next) = rest.split_once(heading).expect("required section in order");
        rest = next;
    }
    let root = include_str!("../src/lib.rs");
    for line in root.lines().filter(|line| line.starts_with("pub use ")) {
        let names = line.rsplit("::").next().expect("export names");
        for name in names.trim_matches(['{', '}', ';']).split(',') {
            let name = name.trim();
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
    assert!(readme.contains("caller"));
    assert!(readme.contains("units"));
}

#[test]
fn package_description_fits_search_results() {
    // Given package metadata, when displayed in search, then its description stays within the limit.
    assert!(env!("CARGO_PKG_DESCRIPTION").chars().count() <= 200);
}

#[test]
fn readme_scalar_example_replays_reference_cases() {
    common::replay::<f64, _>("golden", |case| {
        let problem = case.problem().expect("fixture problem");
        let result = ricemath_optim_small::golden(
            |x| problem.f1(x),
            case.a(),
            case.b(),
            &case.options(),
        )?;
        Ok(common::Outcome {
            values: vec![result.x, result.value],
            evals: Some(result.evaluations),
        })
    });
}
