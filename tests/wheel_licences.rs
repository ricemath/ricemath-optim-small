//! Given the wheel workflow and the wheel scripts, prove each wheel build stages the licence files and each wheel job checks them before upload.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";
const BUILD: &str = "maturin build";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).expect("read repository file")
}

/// The jobs under `jobs:` as (name, lines). A job header is a two-space indented name ending in ':'.
fn jobs(text: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
        } else if !in_jobs {
            continue;
        } else if line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
        {
            out.push((line.trim().trim_end_matches(':').to_string(), Vec::new()));
        } else if let Some((_, lines)) = out.last_mut() {
            lines.push(line);
        }
    }
    out
}

/// The steps of one job. A step starts with a line of six spaces and '- '.
fn steps<'a>(job: &[&'a str]) -> Vec<Vec<&'a str>> {
    let mut out: Vec<Vec<&str>> = Vec::new();
    for &line in job {
        if line.starts_with("      - ") {
            out.push(vec![line]);
        } else if let Some(step) = out.last_mut() {
            step.push(line);
        }
    }
    out
}

/// Steps that run `maturin build` with no staging call before the build in the same step.
fn unstaged_builds(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for (job_name, job) in jobs(text) {
        for step in steps(&job) {
            let Some(build) = step.iter().position(|line| line.contains(BUILD)) else {
                continue;
            };
            if !step[..build].iter().any(|line| line.contains(STAGE)) {
                bad.push(format!("{job_name}: {}", step[0].trim()));
            }
        }
    }
    bad
}

/// Jobs that build wheels without a check call after their last build and before their first upload.
fn unchecked_jobs(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for (name, job) in jobs(text) {
        let Some(last_build) = job.iter().rposition(|line| line.contains(BUILD)) else {
            continue;
        };
        let check = job
            .iter()
            .enumerate()
            .skip(last_build)
            .find(|(_, l)| l.contains(CHECK));
        let upload = job
            .iter()
            .enumerate()
            .skip(last_build)
            .find(|(_, l)| l.contains("upload-artifact"));
        let ok = match (check, upload) {
            (Some((c, _)), Some((u, _))) => c < u,
            (Some(_), None) => true,
            (None, _) => false,
        };
        if !ok {
            bad.push(name);
        }
    }
    bad
}

/// Names of the jobs that build a wheel.
fn wheel_jobs(text: &str) -> Vec<String> {
    jobs(text)
        .into_iter()
        .filter(|(_, job)| job.iter().any(|line| line.contains(BUILD)))
        .map(|(name, _)| name)
        .collect()
}

fn without_lines_with(text: &str, needle: &str) -> String {
    text.lines()
        .filter(|line| !line.contains(needle))
        .collect::<Vec<_>>()
        .join("\n")
}

fn python_available() -> bool {
    Command::new("python3").arg("--version").output().is_ok()
}

#[test]
fn given_workflow_when_each_maturin_build_step_checked_then_it_stages_the_licences_first() {
    let text = read(".github/workflows/wheels.yml");
    assert_eq!(unstaged_builds(&text), Vec::<String>::new());
    let builds: usize = jobs(&text)
        .iter()
        .map(|(_, job)| {
            steps(job)
                .iter()
                .filter(|s| s.iter().any(|l| l.contains(BUILD)))
                .count()
        })
        .sum();
    assert_eq!(builds, 3, "Linux image, macOS and Windows, free-threaded");
}

#[test]
fn given_changed_copy_without_stage_call_when_checked_then_it_is_refused() {
    let text = read(".github/workflows/wheels.yml");
    let changed = without_lines_with(&text, STAGE);
    assert_eq!(unstaged_builds(&changed).len(), 3);
}

#[test]
fn given_workflow_when_wheel_jobs_checked_then_each_checks_its_wheels_before_upload() {
    let text = read(".github/workflows/wheels.yml");
    assert_eq!(
        wheel_jobs(&text),
        vec!["wheels".to_string(), "freethreaded".to_string()]
    );
    assert_eq!(unchecked_jobs(&text), Vec::<String>::new());
}

#[test]
fn given_changed_copy_without_check_call_when_checked_then_it_is_refused() {
    let text = read(".github/workflows/wheels.yml");
    let changed = without_lines_with(&text, CHECK);
    assert_eq!(
        unchecked_jobs(&changed),
        vec!["wheels".to_string(), "freethreaded".to_string()]
    );
}

#[test]
fn given_source_package_job_when_checked_then_it_does_not_stage_the_licences() {
    let text = read(".github/workflows/wheels.yml");
    let (_, sdist) = jobs(&text)
        .into_iter()
        .find(|(name, _)| name == "sdist")
        .expect("sdist job");
    assert!(sdist.iter().all(|line| !line.contains(STAGE)));
}

#[test]
fn given_stage_script_when_a_root_licence_file_is_missing_then_it_stops_and_copies_nothing() {
    let dir = std::env::temp_dir().join(format!("stage-licences-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("python")).expect("temp dir");
    fs::write(dir.join("LICENSE-MIT"), "mit\n").expect("write");
    fs::write(dir.join("LICENSE-APACHE"), "apache\n").expect("write");
    let script = root().join(STAGE);
    let status = Command::new("bash")
        .arg(&script)
        .current_dir(&dir)
        .status()
        .expect("run bash");
    assert!(!status.success());
    assert!(!dir.join("python/NOTICE").exists());
    fs::write(dir.join("NOTICE"), "notice\n").expect("write");
    let status = Command::new("bash")
        .arg(&script)
        .current_dir(&dir)
        .status()
        .expect("run bash");
    assert!(status.success());
    assert_eq!(
        fs::read_to_string(dir.join("python/NOTICE")).expect("copied"),
        "notice\n"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn given_wheel_licence_check_when_wheels_differ_then_only_matching_wheels_pass() {
    if !python_available() {
        eprintln!("SKIP: python3 cannot start");
        return;
    }
    let dir: &Path =
        &std::env::temp_dir().join(format!("check-wheel-licences-{}", std::process::id()));
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir).expect("temp dir");
    let code = r#"
import pathlib, sys, zipfile
sys.path.insert(0, sys.argv[1])
import check_wheel_licences as c
tmp = pathlib.Path(sys.argv[2])
root = tmp / "root"
root.mkdir(exist_ok=True)
names = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
for n in names:
    (root / n).write_bytes(b"text\n")
def wheel(name, body, skip=()):
    path = tmp / name
    with zipfile.ZipFile(path, "w") as z:
        for n in names:
            if n not in skip:
                z.writestr("pkg-1.dist-info/licenses/" + n, body)
    return path
print("same", len(c.problems_for(wheel("a.whl", b"text\n"), root)))
print("crlf", len(c.problems_for(wheel("b.whl", b"text\r\n"), root)))
print("missing", len(c.problems_for(wheel("c.whl", b"text\n", skip=("NOTICE",)), root)))
print("changed", len(c.problems_for(wheel("d.whl", b"other\n"), root)))
"#;
    let tools = root().join("tools/python");
    let out = Command::new("python3")
        .args(["-I", "-c", code])
        .arg(&tools)
        .arg(&dir)
        .output()
        .expect("run python3");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("same 0"), "{stdout}");
    assert!(stdout.contains("crlf 0"), "{stdout}");
    assert!(stdout.contains("missing 1"), "{stdout}");
    assert!(stdout.contains("changed 3"), "{stdout}");
    let _ = fs::remove_dir_all(dir);
}
