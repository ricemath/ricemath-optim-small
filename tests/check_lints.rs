//! Given lint standard v1 inputs, verify enforcement and rejection through Python's stdlib.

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

fn python(source: &str) {
    let mut child = Command::new("python3")
        .args(["-I", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start lint checker test");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(source.as_bytes())
        .expect("write test source");
    let output = child.wait_with_output().expect("checker output");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn given_conditional_exceptions_when_counted_then_require_reason_and_baseline() {
    if !python_available() {
        return;
    }
    python(
        r#"
import pathlib
import runpy
import tempfile

checker = runpy.run_path('tools/lint/check_lints.py')
with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    source = root / 'sample.rs'
    attribute = '#' + '[cfg_attr(test, expect(dead_code, clippy::panic, reason = "test"))]'
    source.write_text(attribute, encoding='utf-8')
    faults, counts = checker['counts'](root)
    assert not faults, faults
    assert counts == {'sample.rs': 2}, counts
    source.write_text(attribute.replace(', reason = "test"', ''), encoding='utf-8')
    faults, counts = checker['counts'](root)
    assert any('without reason' in fault for fault in faults), faults
    source.write_text(attribute.replace('"test"', '"test (quoted)"'), encoding='utf-8')
    assert checker['counts'](root) == ([], {'sample.rs': 2})
    source.write_text('#' + '[cfg_attr(test, allow(dead_code))]', encoding='utf-8')
    assert checker['counts'](root)[0], 'conditional allow must fail'
"#,
    );
}

#[test]
fn given_excluded_directories_when_scanned_then_ignore_their_exceptions() {
    if !python_available() {
        return;
    }
    python(
        r#"
import pathlib
import runpy
import tempfile

checker = runpy.run_path('tools/lint/check_lints.py')
with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    for name in ('target', '.git', 'node_modules'):
        directory = root / name / 'nested'
        directory.mkdir(parents=True)
        (directory / 'ignored.rs').write_text('#' + '[allow(dead_code)]', encoding='utf-8')
    (root / 'sample.rs').write_text(
        '#' + '[expect(dead_code, reason = "test")]'
        + '\n// NO' + 'LINT\n// NO' + 'LINTNEXTLINE\n'
        + '// cppcheck-' + 'suppress warning\n//no' + 'lint:example', encoding='utf-8')
    assert checker['counts'](root) == ([], {'sample.rs': 5})
"#,
    );
}

#[test]
fn given_repository_when_checked_then_accept_and_replay_unchanged() {
    if !python_available() {
        return;
    }
    python(
        r"
import pathlib
import runpy

checker = runpy.run_path('tools/lint/check_lints.py')
faults, total = checker['check'](pathlib.Path.cwd())
assert not faults, faults
assert total >= 0
assert not checker['self_test'](pathlib.Path.cwd())
",
    );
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
