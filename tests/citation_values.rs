//! Checks of the equations and documentation used to close the method register.

mod common;

use ricemath_optim_small::{Float, Options, golden};

#[test]
fn given_named_methods_when_register_is_complete_then_derivations_are_present() {
    for text in [
        include_str!("../docs/methods/golden.md"),
        include_str!("../docs/methods/bracket.md"),
        include_str!("../docs/methods/brent.md"),
        include_str!("../docs/methods/bfgs.md"),
        include_str!("../docs/methods/lm.md"),
        include_str!("../docs/methods/nnls.md"),
        include_str!("../docs/methods/linalg.md"),
    ] {
        assert!(text.contains("Derivation:"));
    }
}

#[test]
fn given_oracle_rows_when_golden_is_replayed_then_all_routes_agree() {
    let report = common::replay::<f64, _>("golden", |case| {
        let p = case.problem().unwrap();
        let s = golden(|x: f64| p.f1(x), case.a(), case.b(), &case.options())?;
        Ok(common::Outcome {
            values: vec![s.x, s.value],
            evals: Some(s.evaluations),
        })
    });
    assert!(report.rows > 0);
}
