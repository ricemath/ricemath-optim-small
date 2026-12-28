//! Checks on Linux that the shared library has the SONAME lib<name>.so and that a program linked
//! with its full path needs only the short name.
#![cfg(target_os = "linux")]
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

const SHORT: &str = "libricemath_optim_small_capi.so";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn shared_library() -> PathBuf {
    // Both tests need the library: build it once, so two cargo runs never race on one folder.
    static BUILT: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    let result = BUILT.get_or_init(|| {
        // A separate target folder: the test runs inside `cargo test`, which holds the lock of the
        // default target folder.
        let target = repo().join("target").join("soname-check");
        let out = Command::new(env!("CARGO"))
            .args([
                "build",
                "--offline",
                "--locked",
                "-p",
                "ricemath-optim-small-capi",
                "--target-dir",
            ])
            .arg(&target)
            .output();
        match out {
            Ok(o) if o.status.success() => {
                let path = target.join("debug").join(SHORT);
                if path.exists() {
                    Ok(path)
                } else {
                    Err(format!("shared library {} was not built", path.display()))
                }
            }
            Ok(o) => Err(format!(
                "building the shared library failed: {}",
                String::from_utf8_lossy(&o.stderr)
            )),
            Err(e) => Err(format!("building the shared library failed: {e}")),
        }
    });
    assert!(
        result.is_ok(),
        "{}",
        result.as_ref().err().map_or("", |m| m.as_str())
    );
    result.clone().unwrap_or_default()
}

fn readelf(args: &[&str], file: &PathBuf) -> String {
    let out = Command::new("readelf").args(args).arg(file).output().ok();
    let ok = out.as_ref().is_some_and(|o| o.status.success());
    assert!(ok, "readelf failed on {}", file.display());
    String::from_utf8_lossy(&out.map(|o| o.stdout).unwrap_or_default()).into_owned()
}

#[test]
fn soname_is_the_short_name() {
    let lib = shared_library();
    let dynamic = readelf(&["-d"], &lib);
    let soname = dynamic
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .unwrap_or_default();
    assert!(
        soname.contains(&format!("Library soname: [{SHORT}]")),
        "SONAME line is: {soname}"
    );
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let lib = shared_library();
    let dir = std::env::temp_dir().join(format!("rm-soname-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let prog = dir.join("prog");
    let linked = Command::new("cc")
        .arg("-std=c99")
        .arg("-I")
        .arg(repo().join("capi/include"))
        .arg(repo().join("capi/tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&prog)
        .status()
        .is_ok_and(|s| s.success());
    assert!(linked, "linking by full path failed");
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
