//! Coverage of the C header by the Fortran, Excel XLL and COBOL folders: each 64-bit C function must be
//! named in the sources of a folder, or be in the short exception list of that folder with a reason.
use std::fs;
use std::path::Path;

const HEADER: &str = include_str!("../capi/include/ricemath_optimsmall.h");
const PREFIX: &str = "rm_optimsmall_";

/// C names (without the prefix) of the 64-bit functions in the header.
fn header_names() -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = HEADER;
    while let Some(at) = rest.find(PREFIX) {
        let tail = &rest[at + PREFIX.len()..];
        let len = tail
            .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
            .unwrap_or(tail.len());
        let (name, after) = tail.split_at(len);
        if after.starts_with('(') && !name.ends_with("_f32") && !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
        rest = after;
    }
    // The number forms of these languages come with their own task: leave out a name with a
    // form ending when its plain function is in the header.
    let plain: Vec<String> = names
        .iter()
        .filter(|n| !n.ends_with("_ratio") && !n.ends_with("_i64"))
        .cloned()
        .collect();
    names.retain(|n| {
        ["_ratio", "_i64"].iter().all(|end| {
            n.strip_suffix(end)
                .is_none_or(|base| !plain.iter().any(|p| p == base))
        })
    });
    names
}

/// The text of the files of a folder (one level) with one of the given extensions.
fn read_folder(folder: &str, extensions: &[&str]) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
    let mut text = String::new();
    let mut files: Vec<_> = fs::read_dir(&root)
        .unwrap_or_else(|e| panic!("{folder}: {e}"))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|p| {
            p.extension()
                .is_some_and(|e| extensions.iter().any(|x| e == *x))
        })
        .collect();
    files.sort();
    for file in files {
        text.push_str(&fs::read_to_string(&file).unwrap_or_default());
        text.push('\n');
    }
    text
}

/// True when `text` holds the C name `rm_optimsmall_<name>` as a whole identifier.
fn has_name(text: &str, name: &str) -> bool {
    let needle = format!("{PREFIX}{name}");
    let mut rest = text;
    while let Some(at) = rest.find(&needle) {
        let after = &rest[at + needle.len()..];
        if !after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
            return true;
        }
        rest = after;
    }
    false
}

/// Names that the header has, that the text does not hold and that have no exception.
fn missing(names: &[String], text: &str, exceptions: &[(&str, &str)]) -> Vec<String> {
    names
        .iter()
        .filter(|n| !has_name(text, n) && !exceptions.iter().any(|(e, _)| e == n))
        .cloned()
        .collect()
}

fn folder_text(folder_files: &[(&str, &[&str])]) -> String {
    folder_files
        .iter()
        .map(|(f, e)| read_folder(f, e))
        .collect()
}

const FORTRAN: &[(&str, &[&str])] = &[("fortran/src", &["f90"])];
const XLL: &[(&str, &[&str])] = &[("excel-xll/src", &["c", "h"])];
const COBOL: &[(&str, &[&str])] = &[
    ("cobol/tests", &["cob"]),
    ("cobol/examples", &["cob"]),
    ("cobol/shim", &["c"]),
    ("cobol/copybooks", &["cpy"]),
    ("cobol", &["md"]),
];

/// Fortran has no exception.
const FORTRAN_EXCEPTIONS: &[(&str, &str)] = &[
    (
        "curve_value_batch",
        "the other languages get the batch calls with a later task",
    ),
    (
        "curve_inverse_batch",
        "the other languages get the batch calls with a later task",
    ),
];
/// The XLL adapters accept cell ranges and numbers and return numeric or text cells.
/// Worksheet cells cannot provide the C callbacks required by the exceptions below.
const XLL_EXCEPTIONS: &[(&str, &str)] = &[
    ("bfgs", "needs a callback"),
    ("bfgs_fd", "needs a callback"),
    ("lbfgs", "needs a callback"),
    (
        "bfgs_work_len",
        "workspace of a function that needs a callback",
    ),
    (
        "bfgs_fd_work_len",
        "workspace of a function that needs a callback",
    ),
    (
        "lbfgs_work_len",
        "workspace of a function that needs a callback",
    ),
    ("bracket_min", "needs a callback"),
    ("brent_min", "needs a callback"),
    ("golden", "needs a callback"),
    ("derivative_richardson", "needs a callback"),
    ("gradient_fd", "needs a callback"),
    ("gradient_richardson", "needs a callback"),
    ("hessian_fd", "needs a callback"),
    ("jacobian_fd", "needs a callback"),
    ("levenberg_marquardt", "needs a callback"),
    ("levenberg_marquardt_fd", "needs a callback"),
    ("levenberg_marquardt_robust", "needs a callback"),
    ("levenberg_marquardt_weighted", "needs a callback"),
    ("nelder_mead", "needs a callback"),
    ("nelder_mead_bounded", "needs a callback"),
    ("powell", "needs a callback"),
    ("powell_bounded", "needs a callback"),
    (
        "error_kind_name",
        "returns a text; a cell adapter returns numbers",
    ),
    (
        "odr_fit",
        "needs a callback; the add-in offers odr_fit_model",
    ),
    (
        "odr_fit_cov",
        "needs a callback; the add-in offers odr_fit_model",
    ),
    (
        "odr_fit_fd",
        "needs a callback; the add-in offers odr_fit_model",
    ),
    (
        "odr_fit_implicit",
        "needs a callback; the add-in offers odr_fit_model",
    ),
    (
        "odr_fixed",
        "needs a callback; the add-in offers odr_fit_model",
    ),
    (
        "curve_value_batch",
        "the other languages get the batch calls with a later task",
    ),
    (
        "curve_inverse_batch",
        "the other languages get the batch calls with a later task",
    ),
];
/// COBOL calls the C functions directly (tests and page); it has no exception.
const COBOL_EXCEPTIONS: &[(&str, &str)] = &[
    (
        "odr_fit",
        "needs a callback; COBOL offers the fixed models of odr_fit_model",
    ),
    (
        "odr_fit_cov",
        "needs a callback; COBOL offers the fixed models of odr_fit_model",
    ),
    (
        "odr_fit_fd",
        "needs a callback; COBOL offers the fixed models of odr_fit_model",
    ),
    (
        "odr_fit_implicit",
        "needs a callback; COBOL offers the fixed models of odr_fit_model",
    ),
    (
        "odr_fixed",
        "needs a callback; COBOL offers the fixed models of odr_fit_model",
    ),
    (
        "curve_value_batch",
        "the other languages get the batch calls with a later task",
    ),
    (
        "curve_inverse_batch",
        "the other languages get the batch calls with a later task",
    ),
];

fn check(label: &str, files: &[(&str, &[&str])], exceptions: &[(&str, &str)]) {
    let text = folder_text(files);
    let names = header_names();
    assert!(names.len() > 50, "header read failed");
    let gone = missing(&names, &text, exceptions);
    assert!(
        gone.is_empty(),
        "{label} lacks C functions: {}",
        gone.join(", ")
    );
    for (name, reason) in exceptions {
        assert!(
            names.iter().any(|n| n == name),
            "{label}: exception {name} is not in the header"
        );
        assert_ne!(*reason, "", "{label}: exception {name} needs a reason");
        assert!(
            !has_name(&text, name),
            "{label}: {name} is there, so remove its exception"
        );
    }
}

#[test]
fn given_header_when_fortran_folder_read_then_each_function_is_there() {
    check("fortran", FORTRAN, FORTRAN_EXCEPTIONS);
}

#[test]
fn given_header_when_xll_folder_read_then_each_function_is_there_or_has_a_reason() {
    check("excel-xll", XLL, XLL_EXCEPTIONS);
}

#[test]
fn given_header_when_cobol_folder_read_then_each_function_is_there() {
    check("cobol", COBOL, COBOL_EXCEPTIONS);
}

#[test]
fn given_a_copy_without_a_function_when_checked_then_the_function_is_named() {
    let names = header_names();
    for (files, exceptions) in [
        (FORTRAN, FORTRAN_EXCEPTIONS),
        (XLL, XLL_EXCEPTIONS),
        (COBOL, COBOL_EXCEPTIONS),
    ] {
        let text = folder_text(files);
        for name in ["nnls", "bounded_least_squares", "nnls_with_sum_constraint"] {
            let cut = text.replace(&format!("{PREFIX}{name}"), "removed_name");
            let gone = missing(&names, &cut, exceptions);
            assert!(gone.iter().any(|g| g == name), "{name} must be named");
        }
    }
}
