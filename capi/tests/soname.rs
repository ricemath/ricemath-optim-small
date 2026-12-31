//! Checks on Linux that the shared library has the SONAME lib<name>.so and that a program linked
//! with its full path needs only the short name.
#![cfg(target_os = "linux")]
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

const SHORT: &str = "libricemath_optim_small_capi.so";

// Built at most once per test run; both tests share the result.
static BUILT: OnceLock<Result<PathBuf, String>> = OnceLock::new();

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Where the shared library may already be: the target folder (`CARGO_TARGET_DIR` or `target/`), with
/// and without the folder of the target triple, the debug profile first and then `release/`.
fn library_candidates() -> Vec<PathBuf> {
    let base =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| repo().join("target"), PathBuf::from);
    let triple = std::env::var("CARGO_BUILD_TARGET")
        .ok()
        .filter(|t| !t.is_empty());
    let mut folders = vec![base.join("debug")];
    if let Some(t) = &triple {
        folders.push(base.join(t).join("debug"));
    }
    folders.push(base.join("release"));
    if let Some(t) = &triple {
        folders.push(base.join(t).join("release"));
    }
    folders.into_iter().map(|f| f.join(SHORT)).collect()
}

/// Returns the shared library, or None when this run may skip the test: a musl build or a build
/// for another system (`CARGO_BUILD_TARGET` set) that found no library. Prints one line then.
/// Elsewhere a missing library is an error, and the test builds the library first.
fn shared_library() -> Option<PathBuf> {
    if let Some(found) = library_candidates().into_iter().find(|p| p.is_file()) {
        return Some(found);
    }
    let other_system = cfg!(target_env = "musl")
        || std::env::var("CARGO_BUILD_TARGET").is_ok_and(|t| !t.is_empty());
    if other_system {
        // Written straight to stderr: the one skip line is the test's only output.
        let _ = writeln!(
            std::io::stderr(),
            "no shared library in the target folder on this system; soname test skipped"
        );
        return None;
    }
    // Both tests need the library: build it once, so two cargo runs never race on one folder.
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
    result.clone().ok()
}

fn readelf(args: &[&str], file: &PathBuf) -> String {
    let out = Command::new("readelf").args(args).arg(file).output().ok();
    let ok = out.as_ref().is_some_and(|o| o.status.success());
    assert!(ok, "readelf failed on {}", file.display());
    String::from_utf8_lossy(&out.map(|o| o.stdout).unwrap_or_default()).into_owned()
}

#[test]
fn soname_is_the_short_name() {
    let Some(lib) = shared_library() else { return };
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
    let Some(lib) = shared_library() else { return };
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
