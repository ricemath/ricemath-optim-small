//! The uncertainty guide: its Rust example runs here and its printed output is the one on the page.

use ricemath_optim_small::Error;
use ricemath_optim_small::nnls::{nnls, nnls_weighted};

/// Reads the page at run time. `None` when the docs folder is absent (unpacked crate file).
fn page() -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/guide").is_dir() {
        println!("docs/guide is absent: the guide check is skipped");
        return None;
    }
    let text = std::fs::read_to_string(root.join("docs/guide/numbers-with-an-uncertainty.md"))
        .expect("guide page is readable");
    Some(text)
}

/// Runs the example of the page and returns what it prints.
fn example() -> Result<String, Error<f64>> {
    let a = [1.0_f64, 1.0];
    let b = [1.0, 3.0];
    let mut x = [0.0];
    let mut work = [0.0; 16];
    let plain = nnls(&a, 2, 1, &b, &mut x, &mut work)?;
    let plain_x = x[0];
    let sigma = [0.5, 2.0];
    let weighted = nnls_weighted(&a, 2, 1, &b, &sigma, &mut x, &mut work)?;
    let weighted_x = x[0];
    let same = nnls_weighted(&a, 2, 1, &b, &[1.0, 1.0], &mut x, &mut work)?;
    let lines = [
        format!("plain: x={:.4} norm={:.4}\n", plain_x, plain.residual_norm),
        format!(
            "weighted: x={:.4} norm={:.4}\n",
            weighted_x, weighted.residual_norm
        ),
        format!(
            "equal sigma: x={:.4} norm={:.4}\n",
            x[0], same.residual_norm
        ),
    ];
    let out = lines.concat();
    Ok(out)
}

#[test]
fn page_output_is_the_example_output() -> Result<(), Error<f64>> {
    // Given the guide, when its example runs, then each output line is the one on the page.
    let Some(page) = page() else { return Ok(()) };
    let (_, tail) = page
        .split_once("Output:\n\n```text\n")
        .expect("output block");
    let (shown, _) = tail.split_once("```").expect("closed block");
    assert_eq!(shown, example()?);
    Ok(())
}

#[test]
fn page_explains_std_dev_before_the_end_of_section_two() {
    // Given a reader who does not know std_dev, when they read two sections, then the term is explained.
    let Some(page) = page() else { return };
    let (head, _) = page.split_once("\n## Inputs").expect("third section");
    assert!(head.contains("## Without uncertainty nothing changes"));
    assert!(head.contains("`std_dev` means"));
    assert!(head.contains("one standard deviation"));
}

#[test]
fn page_example_code_is_the_tested_code() {
    // Given the page, when its Rust block is compared with this file, then the calls are the same.
    let compact = |s: &str| s.split_whitespace().collect::<String>();
    let Some(page) = page() else { return };
    let (_, tail) = page.split_once("```rust\n").expect("rust block");
    let (body, _) = tail.split_once("```").expect("closed block");
    let this = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/guide_uncertainty.rs"
    ))
    .expect("test source is readable");
    for line in body.lines().filter(|l| l.contains("nnls")) {
        assert!(compact(&this).contains(&compact(line)), "drift: {line}");
    }
}

#[test]
fn zero_std_dev_is_refused() {
    // Given sigma 0, when nnls_weighted runs, then it answers InvalidInput.
    let mut x = [0.0];
    let mut work = [0.0; 16];
    let r = nnls_weighted(
        &[1.0_f64, 1.0],
        2,
        1,
        &[1.0, 3.0],
        &[0.0, 1.0],
        &mut x,
        &mut work,
    );
    assert!(matches!(r, Err(Error::InvalidInput { .. })));
}
