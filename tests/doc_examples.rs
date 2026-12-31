//! README examples and documentation acceptance checks through the public root API.

mod common;

#[test]
fn readme_structure_and_root_function_index() {
    // Given the root exports, when a reader opens the README, then every function is indexed and has a section.
    let readme = include_str!("../README.md");
    let headings = [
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
    let mut rest = readme;
    for heading in headings {
        let (_, next) = rest
            .split_once(&format!("\n{heading}\n"))
            .expect("required section in order");
        rest = next;
    }
    let root = include_str!("../src/lib.rs");
    for line in root.lines().filter(|line| line.starts_with("pub use ")) {
        let names = line.rsplit("::").next().expect("export names");
        for name in names.trim_matches(['{', '}', ';']).split(',') {
            let name = name.trim();
            if name.starts_with(char::is_lowercase) {
                assert!(
                    readme.contains(&format!("| [`{name}`](#{name}) |")),
                    "missing {name} in the index"
                );
                let section = readme
                    .split_once(&format!("\n### `{name}`\n"))
                    .unwrap_or_else(|| panic!("missing section {name}"))
                    .1;
                let section = section.split("\n### ").next().expect("section body");
                for part in [
                    "**In plain words:**",
                    "**Call:**",
                    "**Inputs:**",
                    "**Result:**",
                    "**Errors:**",
                    "**Example:**",
                    "**Method:**",
                ] {
                    assert!(section.contains(part), "{name}: missing {part}");
                }
            }
        }
    }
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
        let result =
            ricemath_optim_small::golden(|x| problem.f1(x), case.a(), case.b(), &case.options())?;
        Ok(common::Outcome {
            values: vec![result.x, result.value],
            evals: Some(result.evaluations),
        })
    });
}

#[test]
fn readme_block_1() -> Result<(), ricemath_optim_small::Error<f64>> {
    use ricemath_optim_small::{Error, Options, brent_min};

    let options = Options::<f64>::default();
    let objective = |x: f64| (x - 2.0) * (x - 2.0);
    let minimum = brent_min(objective, 0.0, 5.0, &options)?;
    assert!((minimum.x - 2.0).abs() <= options.x_tolerance(2.0));
    assert!(minimum.value >= 0.0);
    assert!(minimum.evaluations > 0);
    // Propagate input and convergence errors to the caller.
    Ok::<(), Error<f64>>(())
}

/// Reads the simple string arrays used by the authored package metadata.
fn string_array<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    let (_, value) = text.split_once(&format!("{key} = [")).expect("array field");
    let (value, _) = value.split_once(']').expect("array closing bracket");
    value.split('"').skip(1).step_by(2).collect()
}

#[test]
fn search_metadata_limits_and_terms() {
    // Given both metadata files, when parsed, then search fields meet the package limits.
    let package = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    let keywords = string_array(package, "keywords");
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    assert!(
        keywords
            .iter()
            .all(|s| s.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
    );
    for category in string_array(package, "categories") {
        assert!(
            [
                "science",
                "mathematics",
                "no-std",
                "embedded",
                "simulation",
                "algorithms"
            ]
            .contains(&category)
        );
    }
    let description = metadata.lines().next().expect("description line");
    let description = description
        .strip_prefix("description = \"")
        .and_then(|s| s.strip_suffix('"'))
        .expect("description string");
    assert!(!description.is_empty() && description.chars().count() <= 350);
    let topics = string_array(metadata, "topics");
    assert!(!topics.is_empty() && topics.len() <= 20);
    assert!(
        topics
            .iter()
            .all(|s| s.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
    );
    assert!((10..=20).contains(&string_array(metadata, "search_phrases").len()));
}

#[test]
fn guide_pages_have_contracts_and_tested_blocks() {
    // Given each guide, when read, then its contract and each runnable block are present.
    let guides = [
        include_str!("../docs/guide/minimize-scalar-function.md"),
        include_str!("../docs/guide/minimize-without-derivatives.md"),
        include_str!("../docs/guide/fit-nonlinear-least-squares.md"),
        include_str!("../docs/guide/compute-parameter-covariance.md"),
        include_str!("../docs/guide/compute-finite-difference-derivatives.md"),
        include_str!("../docs/guide/solve-positive-definite-system.md"),
    ];
    let source = include_str!("doc_examples.rs");
    let compact = |s: &str| s.split_whitespace().collect::<String>();
    for page in guides {
        let name = page.lines().next().expect("page title");
        assert!(page.lines().count() <= 70, "{name}: page too long");
        for heading in [
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(heading), "{name}: missing {heading}");
        }
        assert!(page.contains("| Input | Unit | Valid range | Outside range |"));
        assert!(page.contains("../validation-report.json"));
        let mut blocks = 0;
        for (index, tail) in page.split("```rust\n").skip(1).enumerate() {
            let (body, _) = tail.split_once("```").expect("closed Rust fence");
            assert!(index == 0, "one named example per page");
            assert!(
                compact(source).contains(&compact(body)),
                "{name}: example drift"
            );
            blocks += 1;
        }
        assert!(blocks > 0, "{name}: no runnable example");
    }
}

/// The absolute address of the guide folder, as the README links it.
const GUIDE_URL: &str = "https://github.com/ricemath/ricemath-optim-small/blob/main/docs/guide/";

/// Returns the targets of the inline Markdown links of a page.
fn link_targets(page: &str) -> impl Iterator<Item = &str> {
    page.split("](")
        .skip(1)
        .filter_map(|tail| tail.split_once(')').map(|(target, _)| target))
}

#[test]
fn readme_and_guide_links_resolve() {
    // Given the README and every guide page, when each link is followed, then its target exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let guide = root.join("docs/guide");
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(&guide).expect("guide folder") {
        pages.push(entry.expect("guide entry").path());
    }
    for path in pages {
        let page = std::fs::read_to_string(&path).expect("readable page");
        let folder = path.parent().expect("page folder");
        for target in link_targets(&page).filter(|t| !t.starts_with("http")) {
            let file = target.split('#').next().expect("link path");
            assert!(
                folder.join(file).exists(),
                "{}: broken link {target}",
                path.display()
            );
        }
    }
}

#[test]
fn guide_index_covers_every_task_group() {
    // Given the README task groups, when the index is read, then each page and its question map exist.
    let readme = include_str!("../README.md");
    let index = include_str!("../docs/guide/index.md");
    let (_, groups) = readme
        .split_once("\n## Functions\n")
        .expect("functions section");
    let (groups, _) = groups.split_once("\n## ").expect("next section");
    let (_, map) = index
        .split_once("## Which function do I need?")
        .expect("question map");
    let mut count = 0;
    for page in link_targets(groups).filter_map(|t| t.strip_prefix(GUIDE_URL)) {
        if page != "index.md" {
            assert!(
                index.contains(&format!("]({page}): ")),
                "no line for {page}"
            );
            assert!(
                map.contains(&format!("]({page})")),
                "no question for {page}"
            );
            count += 1;
        }
    }
    assert!(count > 0);
}

#[test]
fn compute_finite_difference_derivatives_block_1() -> Result<(), ricemath_optim_small::Error<f64>> {
    use ricemath_optim_small::{Error, gradient_fd, jacobian_fd};

    let mut x = [2.0_f64, 1.0];
    let mut g = [0.0; 2];
    let evaluations = gradient_fd(|v| v[0] * v[0] + 3.0 * v[1], &mut x, &mut g)?;
    println!("gradient={g:?} (dimensionless), evaluations={evaluations}");
    assert!((g[0] - 4.0).abs() < 1e-8 && (g[1] - 3.0).abs() < 1e-8);
    let residual = |v: &[f64], r: &mut [f64]| r.copy_from_slice(&[v[0] * v[1], v[0] - v[1]]);
    let mut r0 = [0.0; 2];
    residual(&x, &mut r0);
    let mut jac = [0.0; 4];
    let mut work = [0.0; 2];
    jacobian_fd(residual, &mut x, &r0, &mut jac, &mut work)?;
    println!("row-major Jacobian={jac:?} (dimensionless)");
    for (got, exact) in jac.iter().zip([1.0, 2.0, 1.0, -1.0]) {
        assert!((got - exact).abs() < 1e-6);
    }
    Ok::<(), Error<f64>>(())
}

#[test]
fn solve_positive_definite_system_block_1() -> Result<(), ricemath_optim_small::Error<f64>> {
    use ricemath_optim_small::{Error, cholesky_factor, cholesky_solve};

    let mut a = [4.0_f64, 2.0, 2.0, 3.0];
    let mut b = [2.0, 1.0];
    cholesky_factor(&mut a, 2)?;
    cholesky_solve(&a, 2, &mut b)?;
    println!("x={b:?} (dimensionless)");
    assert!((b[0] - 0.5).abs() <= 4.0 * f64::EPSILON);
    assert!(b[1].abs() <= 4.0 * f64::EPSILON);
    Ok::<(), Error<f64>>(())
}

#[test]
fn minimize_scalar_function_block_1() -> Result<(), ricemath_optim_small::Error<f64>> {
    use ricemath_optim_small::{Error, Options, bracket_min, brent_min, golden};

    let options = Options::<f64>::default();
    let objective = |x: f64| (x - 2.0) * (x - 2.0);
    let bounded = brent_min(objective, 0.0, 5.0, &options)?;
    let section = golden(objective, 0.0, 5.0, &options)?;
    let bracket = bracket_min(objective, 0.0, 1.0, &options)?;
    let searched = brent_min(objective, bracket.a, bracket.c, &options)?;
    for result in [bounded, section, searched] {
        println!("x={} (dimensionless), f={}", result.x, result.value);
        assert!((result.x - 2.0).abs() <= options.x_tolerance(2.0));
    }
    assert!(bracket.fb <= bracket.fa && bracket.fb <= bracket.fc);
    Ok::<(), Error<f64>>(())
}

#[test]
fn minimize_without_derivatives_block_1() -> Result<(), ricemath_optim_small::Error<f64>> {
    use ricemath_optim_small::{Error, Options, nelder_mead, nelder_mead_work_len};
    use ricemath_optim_small::{powell, powell_work_len};

    let options = Options::<f64>::default();
    let objective = |x: &[f64]| x.iter().map(|v| v * v).sum::<f64>();
    let mut x = [1.0, 2.0, 3.0];
    let mut work = vec![0.0; nelder_mead_work_len(x.len())];
    let minimum = nelder_mead(objective, &mut x, &options, &mut work)?;
    println!("Nelder-Mead: x={x:?} (dimensionless), f={}", minimum.value);
    assert!(x.iter().all(|v| v.abs() <= options.x_tolerance(3.0)));
    let mut x = [1.0, 2.0, 3.0];
    let mut work = vec![0.0; powell_work_len(x.len())];
    let minimum = powell(objective, &mut x, &options, &mut work)?;
    println!("Powell: x={x:?} (dimensionless), f={}", minimum.value);
    assert!(x.iter().all(|v| v.abs() <= options.x_tolerance(3.0)));
    Ok::<(), Error<f64>>(())
}

#[test]
fn fit_nonlinear_least_squares_block_1() -> Result<(), ricemath_optim_small::Error<f64>> {
    use ricemath_optim_small::{Error, Options, levenberg_marquardt};
    use ricemath_optim_small::{levenberg_marquardt_fd, lm_work_len};

    let residual = |p: &[f64], r: &mut [f64]| {
        for (ri, t) in r.iter_mut().zip([1.0, 2.0, 3.0]) {
            *ri = p[0] * t - 2.0 * t;
        }
    };
    let jacobian = |_: &[f64], j: &mut [f64]| j.copy_from_slice(&[1.0, 2.0, 3.0]);
    let options = Options::<f64>::default();
    let mut work = vec![0.0; lm_work_len(3, 1)];
    let mut p = [0.5];
    let fit = levenberg_marquardt(residual, jacobian, &mut p, 3, &options, &mut work)?;
    println!("supplied J: a={} (dimensionless), cost={}", p[0], fit.value);
    assert!((p[0] - 2.0).abs() <= options.x_tolerance(2.0));
    let mut p = [0.5];
    let fit = levenberg_marquardt_fd(residual, &mut p, 3, &options, &mut work)?;
    println!(
        "estimated J: a={} (dimensionless), cost={}",
        p[0], fit.value
    );
    assert!((p[0] - 2.0).abs() <= options.x_tolerance(2.0));
    Ok::<(), Error<f64>>(())
}

#[test]
fn compute_parameter_covariance_block_1() -> Result<(), ricemath_optim_small::Error<f64>> {
    use ricemath_optim_small::{Error, covariance};

    let jacobian = [1.0_f64, 1.0, 1.0];
    let residuals = [1.0_f64, 0.0, -1.0];
    let cost = residuals.iter().map(|r| r * r).sum::<f64>() / 2.0;
    let mut cov = [0.0];
    let mut work = [0.0; 2];
    covariance(&jacobian, 3, 1, cost, &mut cov, &mut work)?;
    println!("variance={} (dimensionless squared)", cov[0]);
    assert!((cov[0] - 1.0 / 3.0).abs() <= f64::EPSILON);
    Ok::<(), Error<f64>>(())
}

#[test]
fn worked_examples_run_and_match_the_page() {
    // Given the worked examples, when the Rust blocks run, then each shown result matches.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page_path = root.join("docs/pages/examples.md");
    if !page_path.is_file() {
        eprintln!("worked examples page is absent in this package copy; skipping");
        return;
    }
    let page = std::fs::read_to_string(page_path).expect("read worked examples page");
    let readme = std::fs::read_to_string(root.join("README.md")).expect("read README");
    assert!(readme.contains(
        "[Worked examples](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/examples.md)"
    ));
    let source = include_str!("doc_examples.rs");
    let compact = |s: &str| s.split_whitespace().collect::<String>();
    let runs = [
        readme_examples::worked_valve::run(),
        readme_examples::worked_meter::run(),
        readme_examples::worked_nodes::run(),
    ];
    let sections: Vec<&str> = page.split("\n## ").skip(1).collect();
    assert_eq!(sections.len(), runs.len(), "one tested block per example");
    for (section, run) in sections.iter().zip(runs) {
        let rust = section.split("```rust\n").nth(1).expect("Rust block");
        let (rust, _) = rust.split_once("\n```").expect("closed Rust block");
        assert!(compact(source).contains(&compact(rust)), "Rust block drift");
        assert!(section.contains("```python\n"), "Python block missing");
        let shown = section
            .split("Result:\n\n```text\n")
            .nth(1)
            .and_then(|tail| tail.split("\n```").next())
            .expect("printed result");
        assert_eq!(shown, run.trim_end());
    }
}

#[test]
fn numerical_docs_state_precision_and_units() {
    // Given numerical functions, when their docs are read, then arithmetic and units are explicit.
    for source in [
        include_str!("../src/golden.rs"),
        include_str!("../src/brent.rs"),
        include_str!("../src/bracket.rs"),
        include_str!("../src/nelder_mead.rs"),
        include_str!("../src/powell.rs"),
        include_str!("../src/lm.rs"),
        include_str!("../src/diff.rs"),
        include_str!("../src/linalg.rs"),
        include_str!("../src/covariance.rs"),
    ] {
        let mut docs = String::new();
        for line in source.lines() {
            if let Some(text) = line.strip_prefix("///") {
                docs.push_str(text);
                docs.push('\n');
            } else if line.starts_with("pub fn ") {
                assert!(docs.contains("`f32`"), "{line}: arithmetic missing");
                assert!(
                    docs.to_lowercase().contains("units"),
                    "{line}: units missing"
                );
                docs.clear();
            } else if !line.starts_with("#[") {
                docs.clear();
            }
        }
        assert!(source.contains("read: none; locator: missing"));
        assert!(!source.contains("Items to write"));
    }
}

#[test]
fn readme_examples_run_and_print_the_shown_result() {
    // Given each README example, when it runs, then it prints the result that the README shows.
    let readme = include_str!("../README.md");
    let compact = |s: &str| s.split_whitespace().collect::<String>();
    let source = compact(include_str!("doc_examples.rs"));
    let runs = readme_example_runs();
    let parts: Vec<&str> = readme.split("\n\nResult:\n\n```text\n").collect();
    assert_eq!(
        parts.len(),
        runs.len() + 1,
        "one result block for each example"
    );
    for (index, run) in runs.iter().enumerate() {
        let code = parts[index]
            .rsplit("```rust\n")
            .next()
            .expect("example block");
        let code = code.strip_suffix("\n```").expect("closed example block");
        assert!(
            source.contains(&compact(code)),
            "example {index}: tested copy differs"
        );
        let shown = parts[index + 1]
            .split("\n```")
            .next()
            .expect("result block");
        assert_eq!(
            shown,
            run.trim_end(),
            "example {index}: printed result differs"
        );
    }
}

// BEGIN GENERATED README EXAMPLES: the text of each example is the text in README.md.
#[rustfmt::skip]
mod readme_examples {
    use core::cell::RefCell;
    use ricemath_optim_small::Error;

    thread_local! {
        static OUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    pub(crate) fn take() -> String {
        OUT.with(RefCell::take)
    }

    // The examples call `println!`. This macro keeps the text, so a test can compare it.
    pub(crate) fn push(text: &str) {
        OUT.with(|out| {
            let mut out = out.borrow_mut();
            out.push_str(text);
            out.push('\n');
        });
    }

    macro_rules! println {
        ($($text:tt)*) => {
            crate::readme_examples::push(&format!($($text)*))
        };
    }

    macro_rules! example {
        ($name:ident, plain $body:block) => {
            pub(crate) mod $name {
                use super::*;

                pub(crate) fn run() -> String {
                    $body
                    take()
                }
            }
        };
        ($name:ident, $body:block) => {
            pub(crate) mod $name {
                use super::*;

                pub(crate) fn run() -> String {
                    let result: Result<(), Error<f64>> = (|| $body)();
                    result.expect("the example runs");
                    take()
                }
            }
        };
    }

    pub(crate) mod quick_ok {
        use ricemath_optim_small::{Error, Options, brent_min};

        fn main() -> Result<(), Error<f64>> {
            // The objective is (x - 2)^2. Its lowest point is at x = 2.
            let options = Options::<f64>::default();
            let minimum = brent_min(|x: f64| (x - 2.0) * (x - 2.0), 0.0, 5.0, &options)?;
            println!("x = {:.6}", minimum.x);
            println!("value = {:.3e}", minimum.value);
            println!("evaluations = {}", minimum.evaluations);
            Ok(())
        }

        pub(crate) fn run() -> String {
            main().expect("the example runs");
            super::take()
        }
    }

    pub(crate) mod quick_err {
        use ricemath_optim_small::{Error, Options, brent_min};

        fn main() {
            // Both endpoints are the same.
            // The call gives an error and does not panic.
            let options = Options::<f64>::default();
            match brent_min(|x: f64| x * x, 1.0, 1.0, &options) {
                Ok(minimum) => println!("x = {}", minimum.x),
                Err(Error::InvalidInput { name, reason }) => {
                    println!("bad input {name}: {reason}");
                }
                Err(error) => println!("error: {error}"),
            }
        }

        pub(crate) fn run() -> String {
            main();
            super::take()
        }
    }

    example!(golden, {
        use ricemath_optim_small::{Error, Options, golden};

        let options = Options::<f64>::default();
        let found = golden(|x: f64| (x - 2.0) * (x - 2.0), 0.0, 5.0, &options)?;
        println!(
            "x = {:.5}, evaluations = {}, stop = {:?}",
            found.x, found.evaluations, found.stop
        );
        Ok::<(), Error<f64>>(())
    });

    example!(brent_min, {
        use ricemath_optim_small::{Error, Options, brent_min};

        let options = Options::<f64>::default();
        let found = brent_min(|x: f64| (x - 1.5).powi(2) + 1.0, -4.0, 6.0, &options)?;
        println!(
            "x = {:.5}, value = {:.5}, evaluations = {}",
            found.x, found.value, found.evaluations
        );
        Ok::<(), Error<f64>>(())
    });

    example!(bracket_min, {
        use ricemath_optim_small::{Error, Options, bracket_min};

        let options = Options::<f64>::default();
        let bracket = bracket_min(|x: f64| (x - 2.0) * (x - 2.0), 0.0, 1.0, &options)?;
        println!(
            "a = {:.3}, b = {:.3}, c = {:.3}",
            bracket.a, bracket.b, bracket.c
        );
        println!(
            "fa = {:.3}, fb = {:.3}, fc = {:.3}",
            bracket.fa, bracket.fb, bracket.fc
        );
        Ok::<(), Error<f64>>(())
    });

    example!(nelder_mead, {
        use ricemath_optim_small::{
            Error, Options, nelder_mead, nelder_mead_work_len,
        };

        let options = Options::<f64>::default();
        let mut x = [1.0, 2.0, 3.0];
        let mut work = vec![0.0; nelder_mead_work_len(x.len())];
        let objective = |p: &[f64]| {
            (p[0] - 1.0).powi(2) + (p[1] + 2.0).powi(2) + (p[2] - 0.5).powi(2)
        };
        let minimum = nelder_mead(objective, &mut x, &options, &mut work)?;
        println!("x = [{:.3}, {:.3}, {:.3}]", x[0], x[1], x[2]);
        println!("value = {:.1e}, stop = {:?}", minimum.value, minimum.stop);
        Ok::<(), Error<f64>>(())
    });

    example!(nelder_mead_work_len, plain {
        use ricemath_optim_small::nelder_mead_work_len;

        println!("work length for 3 parameters = {}", nelder_mead_work_len(3));
    });

    example!(powell, {
        use ricemath_optim_small::{Error, Options, powell, powell_work_len};

        let options = Options::<f64>::default();
        let mut x = [1.0, 2.0, 3.0];
        let mut work = vec![0.0; powell_work_len(x.len())];
        let objective = |p: &[f64]| {
            (p[0] - 1.0).powi(2) + (p[1] + 2.0).powi(2) + (p[2] - 0.5).powi(2)
        };
        let minimum = powell(objective, &mut x, &options, &mut work)?;
        println!("x = [{:.3}, {:.3}, {:.3}]", x[0], x[1], x[2]);
        println!("value = {:.1e}, stop = {:?}", minimum.value, minimum.stop);
        Ok::<(), Error<f64>>(())
    });

    example!(powell_work_len, plain {
        use ricemath_optim_small::powell_work_len;

        println!("work length for 3 parameters = {}", powell_work_len(3));
    });

    example!(levenberg_marquardt, {
        use ricemath_optim_small::{
            Error, Options, levenberg_marquardt, lm_work_len,
        };

        let t = [0.0, 1.0, 2.0, 3.0];
        let y = [1.0, 3.1, 4.9, 7.0];
        // Model: y = a * t + b.
        // The residual is the model minus the measurement.
        let residual = |p: &[f64], r: &mut [f64]| {
            for ((ri, ti), yi) in r.iter_mut().zip(t).zip(y) {
                *ri = p[0] * ti + p[1] - yi;
            }
        };
        let jacobian = |_: &[f64], j: &mut [f64]| {
            for (row, ti) in j.chunks_exact_mut(2).zip(t) {
                row[0] = ti;
                row[1] = 1.0;
            }
        };
        let options = Options::<f64>::default();
        let mut p = [0.0, 0.0];
        let mut work = vec![0.0; lm_work_len(4, 2)];
        let fit = levenberg_marquardt(
            residual, jacobian, &mut p, 4, &options, &mut work,
        )?;
        println!("a = {:.4}, b = {:.4}, cost = {:.4}", p[0], p[1], fit.value);
        Ok::<(), Error<f64>>(())
    });

    example!(levenberg_marquardt_fd, {
        use ricemath_optim_small::{
            Error, Options, levenberg_marquardt_fd, lm_work_len,
        };

        let t = [0.0, 1.0, 2.0, 3.0];
        let y = [1.0, 3.1, 4.9, 7.0];
        // Model: y = a * t + b.
        // The residual is the model minus the measurement.
        let residual = |p: &[f64], r: &mut [f64]| {
            for ((ri, ti), yi) in r.iter_mut().zip(t).zip(y) {
                *ri = p[0] * ti + p[1] - yi;
            }
        };
        let options = Options::<f64>::default();
        let mut p = [0.0, 0.0];
        let mut work = vec![0.0; lm_work_len(4, 2)];
        let fit = levenberg_marquardt_fd(residual, &mut p, 4, &options, &mut work)?;
        println!("a = {:.4}, b = {:.4}, cost = {:.4}", p[0], p[1], fit.value);
        Ok::<(), Error<f64>>(())
    });

    example!(lm_work_len, plain {
        use ricemath_optim_small::lm_work_len;

        println!(
            "work length for 4 residuals and 2 parameters = {}",
            lm_work_len(4, 2)
        );
    });

    example!(covariance, {
        use ricemath_optim_small::{Error, covariance};

        // Jacobian of the line fit above:
        // one row (t, 1) for each of the four measurements.
        let jacobian = [0.0, 1.0, 1.0, 1.0, 2.0, 1.0, 3.0, 1.0];
        let cost = 0.009;
        let mut cov = [0.0; 4];
        let mut work = [0.0; 6];
        covariance(&jacobian, 4, 2, cost, &mut cov, &mut work)?;
        println!(
            "var(a) = {:.5}, var(b) = {:.5}, cov(a, b) = {:.5}",
            cov[0], cov[3], cov[1]
        );
        Ok::<(), Error<f64>>(())
    });

    example!(gradient_fd, {
        use ricemath_optim_small::{Error, gradient_fd};

        let mut x = [2.0, 1.0];
        let mut g = [0.0; 2];
        let evaluations = gradient_fd(|v: &[f64]| v[0] * v[0] + 3.0 * v[1], &mut x, &mut g)?;
        println!(
            "g = [{:.5}, {:.5}], evaluations = {}",
            g[0], g[1], evaluations
        );
        Ok::<(), Error<f64>>(())
    });

    example!(jacobian_fd, {
        use ricemath_optim_small::{Error, jacobian_fd};

        let residual = |v: &[f64], r: &mut [f64]| {
            r.copy_from_slice(&[v[0] * v[1], v[0] - v[1]]);
        };
        let mut x = [2.0, 1.0];
        let mut r0 = [0.0; 2];
        residual(&x, &mut r0);
        let mut jac = [0.0; 4];
        let mut work = [0.0; 2];
        let evaluations = jacobian_fd(residual, &mut x, &r0, &mut jac, &mut work)?;
        println!(
            "J = [{:.4}, {:.4}, {:.4}, {:.4}], evaluations = {}",
            jac[0], jac[1], jac[2], jac[3], evaluations
        );
        Ok::<(), Error<f64>>(())
    });

    example!(cholesky_factor, {
        use ricemath_optim_small::{Error, cholesky_factor};

        let mut a = [4.0_f64, 2.0, 2.0, 3.0];
        cholesky_factor(&mut a, 2)?;
        println!("L = [{:.5}, -, {:.5}, {:.5}]", a[0], a[2], a[3]);
        Ok::<(), Error<f64>>(())
    });

    example!(cholesky_solve, {
        use ricemath_optim_small::{Error, cholesky_factor, cholesky_solve};

        let mut a = [4.0_f64, 2.0, 2.0, 3.0];
        let mut b = [6.0, 5.0];
        cholesky_factor(&mut a, 2)?;
        cholesky_solve(&a, 2, &mut b)?;
        println!("x = [{:.5}, {:.5}]", b[0], b[1]);
        Ok::<(), Error<f64>>(())
    });

    example!(worked_valve, {
        use ricemath_optim_small::{Error, Options, brent_min};

        let options = Options::<f64>::default();
        let minimum = brent_min(|x| (10.0 * (x - 0.65)).powi(2), 0.0, 1.0, &options)?;
        println!("Valve opening: {:.1} %", minimum.x * 100.0);
        Ok::<(), Error<f64>>(())
    });

    example!(worked_meter, {
        use ricemath_optim_small::{Error, Options, levenberg_marquardt, lm_work_len};

        let raw = [1.0, 2.0, 3.0];
        let known = [1.5, 3.0, 4.5];
        let residual = |p: &[f64], r: &mut [f64]| {
            for ((out, raw), known) in r.iter_mut().zip(raw).zip(known) {
                *out = p[0] * raw - known;
            }
        };
        let jacobian = |_: &[f64], j: &mut [f64]| j.copy_from_slice(&raw);
        let options = Options::<f64>::default();
        let mut gain = [1.0];
        let mut work = vec![0.0; lm_work_len(3, 1)];
        levenberg_marquardt(residual, jacobian, &mut gain, 3, &options, &mut work)?;
        println!("Flow gain: {:.3}", gain[0]);
        Ok::<(), Error<f64>>(())
    });

    example!(worked_nodes, {
        use ricemath_optim_small::{Error, cholesky_factor, cholesky_solve};

        let mut matrix = [4.0_f64, 2.0, 2.0, 3.0];
        let mut current = [6.0, 5.0];
        cholesky_factor(&mut matrix, 2)?;
        cholesky_solve(&matrix, 2, &mut current)?;
        println!("Node voltages: {:.3} V, {:.3} V", current[0], current[1]);
        Ok::<(), Error<f64>>(())
    });
}

/// Runs each README example and returns its printed text, in README order.
fn readme_example_runs() -> Vec<String> {
    vec![
        readme_examples::quick_ok::run(),
        readme_examples::quick_err::run(),
        readme_examples::golden::run(),
        readme_examples::brent_min::run(),
        readme_examples::bracket_min::run(),
        readme_examples::nelder_mead::run(),
        readme_examples::nelder_mead_work_len::run(),
        readme_examples::powell::run(),
        readme_examples::powell_work_len::run(),
        readme_examples::levenberg_marquardt::run(),
        readme_examples::levenberg_marquardt_fd::run(),
        readme_examples::lm_work_len::run(),
        readme_examples::covariance::run(),
        readme_examples::gradient_fd::run(),
        readme_examples::jacobian_fd::run(),
        readme_examples::cholesky_factor::run(),
        readme_examples::cholesky_solve::run(),
    ]
}
