//! Every function that has a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason; a name in both places is an error.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// Documented functions with no reference rows. A page does not call them checked against
/// reference values. A function with an error outside its tolerance would go here with the
/// words "open fault" and the numbers.
const NOT_IN_REPORT: [(&str, &str); 19] = [
    (
        "bfgs_work_len",
        "helper: returns a length, no reference rows",
    ),
    (
        "bfgs_fd_work_len",
        "helper: returns a length, no reference rows",
    ),
    (
        "lbfgs_work_len",
        "helper: returns a length, no reference rows",
    ),
    (
        "nelder_mead_work_len",
        "helper: returns a length, no reference rows",
    ),
    (
        "powell_work_len",
        "helper: returns a length, no reference rows",
    ),
    ("lm_work_len", "helper: returns a length, no reference rows"),
    (
        "curve_work_len",
        "helper: returns a length, no reference rows",
    ),
    (
        "nnls_work_len",
        "helper: returns a length, no reference rows",
    ),
    (
        "cholesky_factor",
        "no reference rows of its own: the factor is checked only through the cholesky_solve rows and by properties",
    ),
    (
        "curve_start",
        "no reference values: the start guess is checked only by error rows and through the curve_fit rows",
    ),
    (
        "nnls_covariance",
        "no reference file: checked by two hand-computed values and by properties",
    ),
    (
        "nnls_weighted",
        "no reference file: checked by equality with the pre-scaled nnls problem (a property)",
    ),
    (
        "nnls_with_sum_constraint",
        "no reference file: checked by the sum property (to 1e-6) and by signs",
    ),
    (
        "odr_fit",
        "checked in tests/odr.rs against the independent minimum of tools/oracle/gen_odr.py; not yet a row of the report",
    ),
    (
        "odr_fit_cov",
        "checked in tests/odr.rs against the independent oracle values; not yet a row of the report",
    ),
    (
        "odr_fit_fd",
        "checked in tests/odr.rs by agreement with odr_fit; not yet a row of the report",
    ),
    (
        "odr_fit_implicit",
        "checked in tests/odr.rs on a circle and an ellipse against oracle values; not yet a row of the report",
    ),
    (
        "odr_fixed",
        "checked in tests/odr.rs for fixed parameters and bounds; not yet a row of the report",
    ),
    (
        "odr_work_len",
        "helper: returns a length, no reference rows",
    ),
];

fn read(parts: &[&str]) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR")].iter().chain(parts).collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The names of the sections `### name` of the function page.
fn documented(page: &str) -> BTreeSet<String> {
    page.lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|name| name.trim().to_string())
        .collect()
}

/// The names of the functions in the report, from the `function` key of each line.
fn reported(report: &str) -> BTreeSet<String> {
    report
        .lines()
        .filter_map(|l| l.strip_prefix("{\"function\":\""))
        .filter_map(|l| l.split('"').next())
        .map(str::to_string)
        .collect()
}

/// The coverage rule on plain data: the problems found, one text each.
fn problems(
    documented: &BTreeSet<String>,
    reported: &BTreeSet<String>,
    not_in_report: &[(&str, &str)],
) -> Vec<String> {
    let mut found = Vec::new();
    for name in documented {
        let listed = not_in_report.iter().find(|(n, _)| n == name);
        match (reported.contains(name), listed) {
            (false, None) => found.push(format!("{name}: in neither the report nor NOT_IN_REPORT")),
            (true, Some(_)) => found.push(format!("{name}: in the report and in NOT_IN_REPORT")),
            _ => {}
        }
    }
    for (name, reason) in not_in_report {
        if reason.trim().is_empty() {
            found.push(format!("{name}: no reason in NOT_IN_REPORT"));
        }
        if !documented.contains(*name) {
            found.push(format!("{name}: in NOT_IN_REPORT but not documented"));
        }
    }
    found
}

#[test]
fn given_the_function_page_when_compared_then_each_function_is_reported_or_excused() {
    let docs = documented(&read(&["docs", "pages", "functions.md"]));
    let report = reported(&read(&["docs", "validation-report.json"]));
    assert!(docs.len() >= 45, "the page lists {} functions", docs.len());
    let found = problems(&docs, &report, &NOT_IN_REPORT);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn given_a_function_in_neither_place_when_checked_then_it_fails() {
    let docs: BTreeSet<String> = ["a", "b"].map(String::from).into();
    let report: BTreeSet<String> = ["a"].map(String::from).into();
    let found = problems(&docs, &report, &[]);
    assert_eq!(found, ["b: in neither the report nor NOT_IN_REPORT"]);
    assert_eq!(
        problems(&docs, &report, &[("b", "a reason")]),
        Vec::<String>::new()
    );
}

#[test]
fn given_a_name_in_both_places_when_checked_then_it_fails() {
    let docs: BTreeSet<String> = ["a"].map(String::from).into();
    let report = docs.clone();
    let found = problems(&docs, &report, &[("a", "a reason")]);
    assert_eq!(found, ["a: in the report and in NOT_IN_REPORT"]);
}

#[test]
fn given_an_empty_reason_when_checked_then_it_fails() {
    let docs: BTreeSet<String> = ["b"].map(String::from).into();
    let found = problems(&docs, &BTreeSet::new(), &[("b", " ")]);
    assert_eq!(found, ["b: no reason in NOT_IN_REPORT"]);
}
