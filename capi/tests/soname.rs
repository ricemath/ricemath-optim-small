//! Checks on Linux that the shared library has the SONAME lib<name>.so and that a program linked
//! with its full path needs only the short name.
#![cfg(target_os = "linux")]
use std::path::PathBuf;
use std::process::Command;

const SHORT: &str = "libricemath_optim_small_capi.so";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn shared_library() -> PathBuf {
    // A separate target folder: the test runs inside `cargo test`, which holds the lock of the
    // default target folder.
    let target = repo().join("target").join("soname-check");
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-optim-small-capi",
            "--target-dir",
        ])
        .arg(&target)
        .status()
        .unwrap_or_else(|e| panic!("cargo must run: {e}"));
    assert!(status.success(), "building the shared library failed");
    let path = target.join("debug").join(SHORT);
    assert!(
        path.exists(),
        "shared library {} was not built",
        path.display()
    );
    path
}

fn readelf(args: &[&str], file: &PathBuf) -> String {
    let out = Command::new("readelf")
        .args(args)
        .arg(file)
        .output()
        .unwrap_or_else(|e| panic!("readelf must run: {e}"));
    assert!(out.status.success(), "readelf failed on {}", file.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn soname_is_the_short_name() {
    let lib = shared_library();
    let dynamic = readelf(&["-d"], &lib);
    let soname = dynamic
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .unwrap_or_else(|| panic!("no SONAME in {}", lib.display()));
    assert!(
        soname.contains(&format!("Library soname: [{SHORT}]")),
        "SONAME line is: {soname}"
    );
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let lib = shared_library();
    let dir = std::env::temp_dir().join(format!("rm-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("temp dir: {e}"));
    let prog = dir.join("prog");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg("-I")
        .arg(repo().join("capi/include"))
        .arg(repo().join("capi/tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&prog)
        .status()
        .unwrap_or_else(|e| panic!("cc must run: {e}"));
    assert!(status.success(), "linking by full path failed");
    let dynamic = readelf(&["-d"], &prog);
    let needed: Vec<&str> = dynamic.lines().filter(|l| l.contains("(NEEDED)")).collect();
    assert!(
        needed.iter().any(|l| l.contains(&format!("[{SHORT}]"))),
        "NEEDED list lacks {SHORT}: {needed:?}"
    );
    assert!(
        needed.iter().all(|l| !l.contains("[/")),
        "NEEDED list holds a path: {needed:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
