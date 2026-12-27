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
    let target = std::env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo().join("target"));
    for profile in ["debug", "release"] {
        let path = target.join(profile).join(SHORT);
        if path.exists() {
            return path;
        }
    }
    panic!("shared library {SHORT} is not built; run cargo build -p ricemath-optim-small-capi");
}

fn readelf(args: &[&str], file: &PathBuf) -> String {
    let out = Command::new("readelf")
        .args(args)
        .arg(file)
        .output()
        .expect("readelf must run");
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
    std::fs::create_dir_all(&dir).expect("temp dir");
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
        .expect("cc must run");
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
