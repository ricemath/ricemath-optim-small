//! Given small sample repositories, check that `tools/bibliography.py --check` fails with the name of each fault.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SRC: &str = "/// Alpha.\npub fn alpha() {}\n\n/// Beta.\npub fn beta() {}\n";
const WORKS: &str = "[paper1990]\nkind = \"paper\"\nauthors = [\"Doe, J.\"]\ntitle = \"A title\"\nyear = 1990\nchecked = \"no\"\n";
const METHOD: &str =
    "# Method\n\n## alpha\n\nAlpha is defined as nothing.\n\n## beta\n\nBeta text.\n";
const ALPHA: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n";

fn beta(read: &str, extra: &str) -> String {
    format!(
        "[\"beta\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/m.md#beta\"\nrefs = [{{ work = \"paper1990\", locator = \"{extra}\", read = \"{read}\", role = \"formula\" }}]\n"
    )
}

/// Make a sample root under the temp folder and return it.
fn sample(tag: &str, funcs: &str, gaps: &str, first: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bibtest-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in ["src", "docs/methods", "docs/bibliography", "spec"] {
        fs::create_dir_all(root.join(dir)).expect("make folder");
    }
    let files = [
        ("src/m.rs", SRC),
        ("docs/methods/m.md", METHOD),
        ("docs/bibliography/works.toml", WORKS),
        ("docs/bibliography/functions.toml", funcs),
        ("docs/missing-citations.txt", gaps),
        ("docs/bibliography/first-gaps.txt", first),
    ];
    for (path, text) in files {
        fs::write(root.join(path), text).expect("write sample file");
    }
    root
}

fn tool(root: &Path, mode: &str) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/bibliography.py", mode, "--root"])
        .arg(root)
        .output()
        .expect("start python3");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

fn fails_with(root: &Path, needle: &str) {
    let (ok, text) = tool(root, "--check");
    assert!(!ok, "check must fail: {text}");
    assert!(
        text.contains(needle),
        "output must contain {needle:?}: {text}"
    );
}

/// The tool sits in `tools/`, which the unpacked crate does not carry: then print one line and let
/// the test end. With the folder present, a missing `tools/bibliography.py` is a failure.
fn tools_present() -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("tools/ is not in this tree (unpacked crate); bibliography test skipped");
        return false;
    }
    assert!(
        root.join("tools/bibliography.py").is_file(),
        "tools/ is present but tools/bibliography.py is missing"
    );
    true
}

#[test]
fn given_good_sample_when_written_then_check_passes() {
    if !tools_present() {
        return;
    }
    let funcs = format!("{ALPHA}\n{}", beta("none", "missing"));
    let root = sample("good", &funcs, "beta\tcited work not read\n", "beta\n");
    assert!(tool(&root, "--write").0);
    let (ok, text) = tool(&root, "--check");
    assert!(ok, "{text}");
}

#[test]
fn given_function_without_entry_when_checked_then_fail_and_name_it() {
    if !tools_present() {
        return;
    }
    let root = sample("noentry", ALPHA, "", "");
    fails_with(&root, "beta");
}

#[test]
fn given_read_none_function_not_in_gap_list_when_checked_then_fail() {
    if !tools_present() {
        return;
    }
    let funcs = format!("{ALPHA}\n{}", beta("none", "missing"));
    let root = sample("notgap", &funcs, "", "");
    fails_with(&root, "beta: not complete");
}

#[test]
fn given_gap_name_not_in_first_gaps_when_checked_then_fail() {
    if !tools_present() {
        return;
    }
    let funcs = format!("{ALPHA}\n{}", beta("none", "missing"));
    let root = sample("firstgaps", &funcs, "beta\tnot read\n", "");
    fails_with(&root, "beta: gap name is not in");
}

#[test]
fn given_complete_function_in_gap_list_when_checked_then_fail() {
    if !tools_present() {
        return;
    }
    let funcs = format!("{ALPHA}\n{}", beta("direct", "page 3"));
    let root = sample("complete", &funcs, "beta\tnot read\n", "beta\n");
    fails_with(&root, "beta: complete");
}

#[test]
fn given_name_not_in_src_when_checked_then_fail() {
    if !tools_present() {
        return;
    }
    let funcs = format!(
        "{ALPHA}\n{}\n[\"gamma\"]\nkind = \"same-as\"\nof = \"alpha\"\n",
        beta("direct", "page 3")
    );
    let root = sample("nosrc", &funcs, "", "");
    fails_with(&root, "gamma: does not exist in src/");
}

#[test]
fn given_ref_with_unknown_work_when_checked_then_fail() {
    if !tools_present() {
        return;
    }
    let funcs = format!(
        "{ALPHA}\n{}",
        beta("direct", "page 3").replace("paper1990", "nobody2000")
    );
    let root = sample("nowork", &funcs, "", "");
    fails_with(&root, "names no work: nobody2000");
}

#[test]
fn given_via_without_work_or_heading_when_checked_then_fail() {
    if !tools_present() {
        return;
    }
    let mut f = beta("via", "page 3");
    f = f
        .replace("role", "via = \"nobody2000\", role")
        .replace("#beta", "#nothing");
    let root = sample("via", &format!("{ALPHA}\n{f}"), "", "");
    fails_with(&root, "`via` must be a key");
    fails_with(&root, "method heading missing");
}

#[test]
fn given_direct_ref_without_locator_when_checked_then_fail() {
    if !tools_present() {
        return;
    }
    let funcs = format!("{ALPHA}\n{}", beta("direct", ""));
    let root = sample("noloc", &funcs, "", "");
    fails_with(&root, "needs a locator");
}

#[test]
fn given_stale_generated_file_when_checked_then_fail() {
    if !tools_present() {
        return;
    }
    let funcs = format!("{ALPHA}\n{}", beta("none", "missing"));
    let root = sample("stale", &funcs, "beta\tcited work not read\n", "beta\n");
    assert!(tool(&root, "--write").0);
    fs::write(root.join("src/m.rs"), SRC).expect("write");
    fails_with(&root, "src/m.rs: differs");
}

#[test]
fn given_stale_made_file_when_checked_then_check_writes_it() {
    if !tools_present() {
        return;
    }
    let funcs = format!("{ALPHA}\n{}", beta("none", "missing"));
    let root = sample("made", &funcs, "beta\tcited work not read\n", "beta\n");
    assert!(tool(&root, "--write").0);
    let bib = root.join("docs/bibliography/works.bib");
    let good = fs::read_to_string(&bib).expect("read");
    fs::write(&bib, "stale").expect("write");
    assert!(tool(&root, "--check").0);
    assert_eq!(fs::read_to_string(&bib).expect("read"), good);
}

#[test]
fn given_spec_citation_that_reads_more_than_register_when_checked_then_fail() {
    if !tools_present() {
        return;
    }
    let funcs = format!("{ALPHA}\n{}", beta("none", "missing"));
    let root = sample("spec", &funcs, "beta\tcited work not read\n", "beta\n");
    let spec = "citations:\n  - source: \"Doe 1990\"\n    work: paper1990\n    read: direct\n";
    fs::write(root.join("spec/m.yaml"), spec).expect("write spec");
    fails_with(&root, "says read: direct");
}
