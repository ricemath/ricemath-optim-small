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
        (
            "minimize_scalar_function",
            include_str!("../docs/guide/minimize-scalar-function.md"),
        ),
        (
            "minimize_without_derivatives",
            include_str!("../docs/guide/minimize-without-derivatives.md"),
        ),
        (
            "fit_nonlinear_least_squares",
            include_str!("../docs/guide/fit-nonlinear-least-squares.md"),
        ),
        (
            "compute_parameter_covariance",
            include_str!("../docs/guide/compute-parameter-covariance.md"),
        ),
    ];
    let source = include_str!("doc_examples.rs");
    let compact = |s: &str| s.split_whitespace().collect::<String>();
    for (name, page) in guides {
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
            let test = format!("fn {name}_block_{}()", index + 1);
            let (_, test_body) = source.split_once(&test).expect("named example test");
            let (_, test_body) = test_body.split_once("{\n").expect("test body");
            assert!(
                compact(test_body).starts_with(&compact(body)),
                "{name}: example drift"
            );
            blocks += 1;
        }
        assert!(blocks > 0, "{name}: no runnable example");
    }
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
