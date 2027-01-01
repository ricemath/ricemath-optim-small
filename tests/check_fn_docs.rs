//! Given public function declarations, check their attached rustdoc sections through the CLI.

mod common;

use std::io::Write;
use std::process::{Command, Stdio};

/// True when `python3` starts. Otherwise print the SKIP reason: these checks need the program.
fn python_available() -> bool {
    let ok = Command::new("python3").arg("--version").output().is_ok();
    if !ok {
        eprintln!("SKIP: python3 cannot start");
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
    if !python_available() {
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
    if !python_available() {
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
    if !python_available() {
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
    if !python_available() {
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
    if !python_available() {
        return;
    }
    let source = "/// Example:\n/// ```rust\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn missing() {}";
    assert_eq!(check(source).status.code(), Some(1));
}

#[test]
fn given_crate_when_checked_then_accept() {
    if !python_available() {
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

#[test]
fn given_generated_forms_when_scanned_then_only_handwritten_docs_are_required() {
    if !python_available() {
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import pathlib
import runpy
import tempfile

checker = runpy.run_path('tools/lint/check_fn_docs.py')
main = checker['main']
with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    generated = root / 'src' / 'generated'
    generated.mkdir(parents=True)
    (generated / 'sample.rs').write_text('pub fn sample_ratio() {}\n', encoding='utf-8')
    main.__globals__['ROOT'] = root
    assert main() == 0, 'generated forms inherit their documentation'
    (root / 'src' / 'sample.rs').write_text('pub fn sample_ratio() {}\n', encoding='utf-8')
    assert main() == 1, 'handwritten functions still need all sections'
"#,
        ])
        .output()
        .expect("start directory scan regression");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
