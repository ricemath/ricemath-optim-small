//! Given release-ci.yml, when its jobs are read, then each job tests the unpacked crate package.
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), path)).unwrap_or_default()
}

/// The text of one job: from its name line to the next job name line.
fn job(name: &str) -> String {
    let text = read(".github/workflows/release-ci.yml");
    let marker = format!("\n  {name}:\n");
    let rest = text.split_once(&marker).map_or("", |(_, r)| r);
    let end = rest
        .match_indices("\n  ")
        .find(|(i, _)| rest[i + 3..].starts_with(|c: char| c.is_ascii_lowercase()))
        .map_or(rest.len(), |(i, _)| i);
    rest[..end].to_owned()
}

#[test]
fn each_job_tests_the_unpacked_package() {
    for name in ["native", "musl", "emulated"] {
        let j = job(name);
        assert!(!j.is_empty(), "job {name} is missing");
        assert!(
            j.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(j.contains("tar -xzf"), "{name}");
        assert!(
            j.contains("package-test") || j.contains("cross test"),
            "{name}"
        );
        assert!(
            j.contains("$LIB_CRATE\"-") || j.contains("${LIB_CRATE}-"),
            "{name}"
        );
    }
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    for name in ["native", "musl"] {
        assert!(
            job(name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    assert!(job("native").contains("cygpath -u"));
}

#[test]
fn emulated_job_sets_the_cross_config() {
    assert!(job("emulated").contains("CROSS_CONFIG"));
    let cross = read(".github/cross.toml");
    for t in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        assert!(cross.contains(t), "{t}");
    }
}
