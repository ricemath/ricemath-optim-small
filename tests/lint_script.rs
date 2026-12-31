#![cfg(unix)]
//! Given `tools/lint.sh` in a temporary git repository with two language folders and false linters,
//! it lints only the changed language, exits 1 with the language name on a finding, and fails
//! when a tool is missing.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(dir)
        .status()
        .is_ok_and(|s| s.success());
    assert!(ok, "git {args:?} failed");
}

fn fake_tool(bin: &Path, name: &str, body: &str) {
    let path = bin.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

struct Setup {
    repo: PathBuf,
    bin: PathBuf,
}

fn setup(tag: &str, with_perl_tools: bool) -> Option<Setup> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/lint.sh").is_file() {
        println!("tools/ is not in this tree (unpacked crate); lint script test skipped");
        return None;
    }
    let base = std::env::temp_dir().join(format!("lint_script_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let repo = base.join("repo");
    let bin = base.join("bin");
    fs::create_dir_all(repo.join("tools")).unwrap();
    fs::create_dir_all(repo.join("go")).unwrap();
    fs::create_dir_all(repo.join("perl/lib")).unwrap();
    fs::create_dir_all(&bin).unwrap();
    let script = repo.join("tools/lint.sh");
    fs::copy(root.join("tools/lint.sh"), &script).unwrap();
    fs::write(repo.join("go/a.go"), "package a\n").unwrap();
    fs::write(repo.join("perl/lib/A.pm"), "1;\n").unwrap();
    fake_tool(&bin, "gofmt", "exit 0");
    fake_tool(&bin, "go", "exit 0");
    fake_tool(&bin, "golangci-lint", "exit 0");
    if with_perl_tools {
        fake_tool(&bin, "perlcritic", "! test -e perl/lib/bad");
        fake_tool(&bin, "podchecker", "exit 0");
    }
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "seed"]);
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some(Setup { repo, bin })
}

fn run(s: &Setup, args: &[&str]) -> Output {
    let path = format!("{}:/usr/bin:/bin", s.bin.display());
    Command::new("sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(&s.repo)
        .env("PATH", path)
        .env("HOME", &s.repo)
        .output()
        .unwrap()
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn clean_branch_names_no_language() {
    let Some(s) = setup("clean", true) else {
        return;
    };
    let o = run(&s, &[]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(!text(&o).contains("lint:"), "{}", text(&o));
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(s) = setup("new", true) else { return };
    fs::write(s.repo.join("go/b.go"), "package a\n").unwrap();
    let o = run(&s, &[]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert!(t.contains("lint: go is done"), "{t}");
    assert!(!t.contains("perl"), "{t}");
}

#[test]
fn finding_exits_one_and_names_language() {
    let Some(s) = setup("finding", true) else {
        return;
    };
    fs::write(s.repo.join("perl/lib/bad"), "x\n").unwrap();
    let o = run(&s, &[]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("lint: perl has findings"), "{t}");
}

#[test]
fn missing_tool_fails() {
    let Some(s) = setup("missing", false) else {
        return;
    };
    let o = run(&s, &["perl"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("lint: perl has findings"), "{t}");
}
