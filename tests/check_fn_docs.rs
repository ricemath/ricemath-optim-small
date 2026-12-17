//! Given public function declarations, check their attached rustdoc sections through the CLI.

mod common;

use std::io::Write;
use std::process::{Command, Stdio};

/// True when python3 runs. When it is missing, the test prints the reason and skips.
fn have_python(test: &str) -> bool {
    let ok = Command::new("python3").arg("--version").output().is_ok();
    if !ok {
        eprintln!("SKIP {test}: python3 is not installed");
    }
    ok
}

fn check(source: &str) -> std::process::Output {
    let mut child = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start documentation checker");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(source.as_bytes())
        .expect("write source");
    child.wait_with_output().expect("checker output")
}

const SECTIONS: &str = "/// # Usage\n/// # Examples\n/// # See also\n";

#[test]
fn given_missing_sections_when_checked_then_report_file_line_and_sections() {
    if !have_python("given_missing_sections_when_checked_then_report_file_line_and_sections") {
        return;
    }
    let output = check("pub fn missing() {}\n");
    assert_eq!(output.status.code(), Some(1));
    let errors = String::from_utf8(output.stderr).expect("UTF-8 diagnostic");
    assert!(errors.contains("<stdin>:1"));
    for heading in ["# Usage", "# Examples", "# See also"] {
        assert!(errors.contains(heading));
    }
}

#[test]
fn given_result_return_when_errors_missing_then_reject() {
    if !have_python("given_result_return_when_errors_missing_then_reject") {
        return;
    }
    let output = check(&format!(
        "{SECTIONS}pub fn f<T>(x: T)\n -> core::result::Result<T, ()> {{ Ok(x) }}"
    ));
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .expect("diagnostic")
            .contains("# Errors")
    );
}

#[test]
fn given_documented_functions_when_checked_then_accept() {
    if !have_python("given_documented_functions_when_checked_then_accept") {
        return;
    }
    let source = format!(
        "{SECTIONS}#[must_use]\npub const fn size(n: usize) -> usize {{ n }}\n\
         {SECTIONS}/// # Errors\n#[cfg(\n feature = \"std\"\n)]\n\
         pub fn f<T: Fn() -> Result<(), ()>>(callback: T) -> Result<(), ()>\n\
         where T: Copy {{ callback() }}\n\
         {SECTIONS}pub fn callback(f: impl Fn() -> Result<(), ()>) {{}}"
    );
    let output = check(&source);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn given_comment_and_string_lookalikes_when_checked_then_ignore() {
    if !have_python("given_comment_and_string_lookalikes_when_checked_then_ignore") {
        return;
    }
    let source = r####"
// pub fn comment() {}
/* pub fn block() {} /* nested */ */
const TEXT: &str = r###"pub fn raw() {}"###;
const OTHER: &str = "pub fn quoted() {}";
pub(crate) fn private() {}
fn helper() {}
"####;
    assert!(check(source).status.success());
}

#[test]
fn given_example_headings_when_not_sections_then_reject() {
    if !have_python("given_example_headings_when_not_sections_then_reject") {
        return;
    }
    let source = "/// Example:\n/// ```rust\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn missing() {}";
    assert_eq!(check(source).status.code(), Some(1));
}

#[test]
fn given_crate_when_checked_then_accept() {
    if !have_python("given_crate_when_checked_then_accept") {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .output()
        .expect("run checker");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // Replay a documented public entry point through the shared validation routes.
    common::replay::<f64, _>("golden", |case| {
        let problem = case.problem().expect("golden problem");
        let result =
            ricemath_optim_small::golden(|x| problem.f1(x), case.a(), case.b(), &case.options())?;
        Ok(common::Outcome {
            values: vec![result.x, result.value],
            evals: Some(result.evaluations),
        })
    });
}
