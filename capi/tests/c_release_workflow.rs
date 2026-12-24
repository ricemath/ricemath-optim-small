//! Checks the C release workflow file and its documentation.
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), path)).unwrap_or_default()
}

fn check_workflow(w: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !w.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    for line in w.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("unpinned action: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "SHA256SUMS.txt",
    ] {
        if !w.contains(t) {
            return Err(format!("missing {t}"));
        }
    }
    let rel = w.split("\n  release:").nth(1).ok_or("no release job")?;
    let cond = rel
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("no release if")?;
    if !cond.contains("github.event_name == 'push'") {
        return Err("release not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes() {
    check_workflow(&read(".github/workflows/c-release.yml")).unwrap();
}

#[test]
fn workflow_fails_when_dispatch_can_release() {
    let w = read(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
    assert!(check_workflow(&w).is_err());
}

#[test]
fn workflow_fails_when_pin_removed() {
    let w = read(".github/workflows/c-release.yml").replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    );
    assert!(check_workflow(&w).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-optim-small/releases"));
    assert!(d.contains("ricemath-optim-small-capi-<version>-<target>"));
    assert!(d.contains("sha256sum -c SHA256SUMS.txt"));
}

#[test]
fn matrix_has_ten_entries_with_levels() {
    let w = read(".github/workflows/c-release.yml");
    let build = w.split("\n  release:").next().unwrap_or("");
    let entries = build
        .lines()
        .filter(|l| l.trim_start().starts_with("- target:"))
        .count();
    assert_eq!(entries, 10);
    assert_eq!(build.matches("level: baseline").count(), 6);
    assert_eq!(build.matches("level: x86-64-v3").count(), 2);
    assert_eq!(build.matches("level: x86-64-v4").count(), 2);
    assert!(build.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm"));
}

#[test]
fn level_builds_turn_off_fma_and_never_use_native() {
    let w = read(".github/workflows/c-release.yml");
    assert!(w.contains("-C target-cpu={0} -C target-feature=-fma"));
    assert!(!w.contains("target-cpu=native"));
    assert!(w.contains("tests/c-archives/cpu.rs"));
    assert!(w.contains("built and not run"));
    assert!(w.contains("test_replay.py"));
    assert!(w.contains("python/pyrmathoptimsmall/_lib"));
}

#[test]
fn windows_arm_picks_the_tools_and_release_counts_ten() {
    let w = read(".github/workflows/c-release.yml");
    assert!(w.contains("-arch=$arch -host_arch=$arch"));
    assert!(w.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(w.contains("-eq 10"));
    assert!(!w.contains("-eq 5"));
}

#[test]
fn docs_table_lists_normal_archive_first() {
    let d = read("docs/c-api.md");
    let normal = d.find("| `ricemath-optim-small-capi-<version>-x86_64-unknown-linux-gnu` |");
    let level = d.find("-x86-64-v3` |");
    assert!(normal.is_some() && level.is_some() && normal < level);
    assert!(d.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(d.contains("-x86-64-v4` |"));
}
