//! Given the release workflows, each program is installed before use, each `LIB_` name is defined,
//! and the CPAN tag check accepts the right tags only.

use std::fs;
use std::path::Path;
use std::process::Command;

fn read(name: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".github/workflows")
            .join(name),
    )
    .expect("workflow file")
}

/// True when the workflow folder exists. It is absent in the unpacked crate file.
fn present() -> bool {
    let ok = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github/workflows")
        .is_dir();
    if !ok {
        println!(".github/workflows is absent: the workflow check is skipped");
    }
    ok
}

fn workflows() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !present() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).expect("workflow folder") {
        let name = entry
            .expect("entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if Path::new(&name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("yml"))
        {
            let text = read(&name);
            out.push((name, text));
        }
    }
    out
}

/// Names `LIB_*` that a workflow uses and does not define (`  LIB_X: value` or `LIB_X=` lines).
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut defined = Vec::new();
    let mut used = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        let mut rest = line;
        while let Some(at) = rest.find("LIB_") {
            let tail = &rest[at..];
            let end = tail
                .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                .unwrap_or(tail.len());
            let name = tail[..end].to_string();
            let starts_line = trimmed.starts_with(&name) && trimmed[name.len()..].starts_with(':');
            if starts_line || (rest[..at].ends_with("echo \"") && tail[end..].starts_with('=')) {
                defined.push(name.clone());
            } else {
                used.push(name.clone());
            }
            rest = &tail[end..];
        }
    }
    used.sort();
    used.dedup();
    used.retain(|n| !defined.contains(n));
    used
}

/// Job bodies of a workflow: (job name, text).
fn jobs(text: &str) -> Vec<(String, String)> {
    let body = text.split_once("\njobs:\n").map_or("", |p| p.1);
    let mut out: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        let is_head = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_head {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn is_call(line: &str, words: &[&str]) -> bool {
    let t = line.trim_start();
    !t.starts_with('#')
        && !t.starts_with("- name:")
        && t.split(|c: char| c.is_whitespace() || "(;&|\"'=".contains(c))
            .any(|w| words.contains(&w))
}

fn first_line(job: &str, test: impl Fn(&str) -> bool) -> Option<usize> {
    job.lines().position(test)
}

#[test]
fn given_workflow_with_undefined_lib_name_when_checked_then_it_is_named() {
    let bad =
        "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    assert_eq!(undefined_lib_names(bad), vec!["LIB_MISSING".to_string()]);
    for (name, text) in workflows() {
        assert!(
            undefined_lib_names(&text).is_empty(),
            "{name}: {:?}",
            undefined_lib_names(&text)
        );
    }
}

#[test]
fn given_each_job_when_read_then_cpanm_pytest_and_java_are_installed_first() {
    for (name, text) in workflows() {
        for (job, body) in jobs(&text) {
            let at = format!("{name} job {job}");
            if let Some(call) = first_line(&body, |l| {
                is_call(l, &["cpanm"]) && !l.contains("cpanminus")
            }) {
                let install =
                    first_line(&body, |l| l.contains("install") && l.contains("cpanminus"));
                assert!(
                    install.is_some_and(|i| i < call),
                    "{at}: cpanm not installed first"
                );
                let env = first_line(&body, |l| {
                    l.contains("PERL5LIB=") && l.contains("GITHUB_ENV")
                });
                assert!(
                    env.is_some_and(|i| i < call),
                    "{at}: PERL5LIB not in GITHUB_ENV first"
                );
            }
            let pytest_call = first_line(&body, |l| {
                is_call(l, &["pytest"]) && !l.contains("pip install") && !l.contains("-e ")
            });
            if let Some(call) = pytest_call {
                let install =
                    first_line(&body, |l| l.contains("pip install") && l.contains("pytest"));
                assert!(
                    install.is_some_and(|i| i <= call),
                    "{at}: pytest not installed first"
                );
            }
            let java_call = first_line(&body, |l| is_call(l, &["javac", "java", "mvn"]));
            if let Some(call) = java_call {
                let setup = first_line(&body, |l| l.contains("actions/setup-java@"));
                assert!(
                    setup.is_some_and(|i| i < call),
                    "{at}: no setup-java before first use"
                );
            }
            assert!(
                !(body.contains("JAVA_HOME_") || body.contains("RUNNER_ARCH}")),
                "{at}: Java search by machine name"
            );
        }
    }
}

#[test]
fn given_maven_workflow_when_read_then_setup_java_is_temurin_25() {
    if !present() {
        return;
    }
    let text = read("maven.yml");
    assert!(text.contains("distribution: temurin"));
    assert!(text.contains("java-version: '25'"));
}

/// The `run:` text of the named step.
fn step_run(text: &str, step: &str) -> String {
    let head = format!("- name: {step}");
    let start = text.find(&head).expect("step");
    let mut out = String::new();
    let mut in_run = false;
    for line in text[start..].lines().skip(1) {
        if in_run {
            if !line.trim().is_empty() && !line.starts_with("          ") {
                break;
            }
            out.push_str(line.get(10..).unwrap_or(""));
            out.push('\n');
        } else if line.trim() == "run: |" {
            in_run = true;
        }
    }
    out
}

fn tag_check(tag: &str, tarball: &str) -> bool {
    let text = read("cpan.yml");
    let run = step_run(&text, "Check tag version and skip an existing release");
    let script = run
        .split("status=$(")
        .next()
        .expect("script head")
        .to_string();
    let dir = std::env::temp_dir().join(format!(
        "cpan-tag-{}-{}",
        std::process::id(),
        tag.replace('/', "_")
    ));
    fs::create_dir_all(dir.join("dist")).expect("mkdir");
    fs::write(dir.join("dist").join(tarball), "").expect("tarball");
    let ok = Command::new("bash")
        .args(["-c", &script])
        .env("GITHUB_REF_NAME", tag)
        .current_dir(&dir)
        .status()
        .map(|s| s.success());
    fs::remove_dir_all(&dir).ok();
    ok.expect("bash")
}

#[test]
fn given_cpan_tag_step_when_run_then_v_is_taken_from_both_sides() {
    if !present() {
        return;
    }
    for tarball in [
        "Math-RiceMath-OptimSmall-0.2.0.tar.gz",
        "Math-RiceMath-OptimSmall-v0.2.0.tar.gz",
    ] {
        assert!(tag_check("v0.2.0", tarball), "v0.2.0 {tarball}");
        assert!(tag_check("perl-v0.2.0", tarball), "perl-v0.2.0 {tarball}");
        assert!(!tag_check("v0.2.1", tarball), "v0.2.1 {tarball}");
    }
}
