//! Given the pinned template, check local platform workflows and the wheel replay.

mod common;

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .expect("read workflow evidence")
}

#[test]
fn given_workflows_when_actions_checked_then_use_pinned_actions_and_no_remote_workflows() {
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows"))
        .expect("workflow directory")
    {
        let path = entry.expect("workflow entry").path();
        if path.extension().is_none_or(|ext| ext != "yml") {
            continue;
        }
        let text = fs::read_to_string(path).expect("workflow text");
        for line in text.lines() {
            if let Some((_, spec)) = line.split_once("uses:") {
                let (action, revision) = spec.trim().split_once('@').expect("action pin");
                assert!(!action.contains("/.github/workflows/"), "{line}");
                let pin = revision.split_whitespace().next().expect("revision");
                assert_eq!(pin.len(), 40, "{line}");
                assert!(pin.bytes().all(|byte| byte.is_ascii_hexdigit()), "{line}");
            }
        }
        for retired in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(retired), "{retired}");
        }
    }
}

#[test]
fn given_template_when_platform_files_checked_then_preserve_jobs_and_library_values() {
    let capi_text = read(".github/workflows/c-release.yml");
    // c-release.yml grew the ARM64 Windows and level builds on purpose; the template copy stays as is.
    for needle in [
        "LIB_CAPI_PACKAGE: ricemath-optim-small-capi",
        "LIB_CAPI_FILE: ricemath_optim_small_capi",
        "LIB_HEADER: ricemath_optimsmall.h",
    ] {
        assert!(capi_text.contains(needle), "{needle}");
    }
    {
        let name = "release-ci.yml";
        let source = read(&format!("docs/sources/ci-template/{name}"));
        let expected = source
            .replace("ricemath-roots", "ricemath-optim-small")
            .replace("ricemath_roots_capi", "ricemath_optim_small_capi")
            .replace("ricemath_roots.h", "ricemath_optimsmall.h")
            .replace("pyrmathroots", "pyrmathoptimsmall")
            .replace("  LIB_REPLAY_EXAMPLE: catalog_results\n", "");
        assert_eq!(read(&format!(".github/workflows/{name}")), expected);
    }
    let wheels = read(".github/workflows/wheels.yml");
    let source = read("docs/sources/ci-template/wheels.yml");
    let matrix = |text: &str| {
        text.split_once("      matrix:\n")
            .expect("matrix")
            .1
            .split_once("    steps:\n")
            .expect("steps")
            .0
            .to_owned()
    };
    assert_eq!(matrix(&wheels), matrix(&source));
    for value in [
        "LIB_CAPI_PACKAGE: ricemath-optim-small-capi",
        "LIB_WASM_PACKAGE: ricemath-optim-small-wasm",
        "LIB_PYTHON_PACKAGE: pyrmathoptimsmall",
    ] {
        assert!(wheels.contains(value), "{value}");
    }
    let publish = wheels.split_once("\n  publish:\n").expect("publish job").1;
    for required in [
        "name: publish to PyPI",
        "name: pypi",
        "url: https://pypi.org/p/pyrmathoptimsmall",
        "id-token: write",
        "pypa/gh-action-pypi-publish@",
        "name: check the version against the tag",
        "name: check the wheel names",
        "name: publish to PyPI (trusted publishing)",
        "ls dist/*.whl > /dev/null",
    ] {
        assert!(publish.contains(required), "{required}");
    }
}

#[test]
fn given_wheel_build_when_replayed_then_use_local_tests_and_package_env() {
    let wheels = read(".github/workflows/wheels.yml");
    for required in [
        "--example fixture_results",
        "python/tests/test_replay.py",
        "python/tests/test_bdd_pyo3_wheel.py",
        "RICEMATH_OPTIM_SMALL_RESULTS=",
        "RICEMATH_OPTIM_SMALL_REQUIRE_PYO3=1",
        "RICEMATH_OPTIM_SMALL_WHEEL=",
        "python/\"$LIB_PYTHON_PACKAGE\"/_lib",
    ] {
        assert!(wheels.contains(required), "{required}");
    }
    for pilot in [
        "catalog",
        "pyrmathroots",
        "wheel_replay.py",
        "python/pyrmathoptimsmall/",
    ] {
        assert!(!wheels.contains(pilot), "{pilot}");
    }
    // Check that the replay's core entry point still passes the shared routes.
    common::replay::<f64, _>("golden", |case| {
        let problem = case.problem().expect("golden problem");
        let result =
            ricemath_optim_small::golden(|x| problem.f1(x), case.a(), case.b(), &case.options())?;
        Ok(common::Outcome {
            values: vec![result.x, result.value],
            evals: Some(result.evaluations),
        })
    });
}

#[test]
fn given_maven_workflow_when_read_then_only_version_tags_publish_after_all_replays() {
    let workflow = read(".github/workflows/maven.yml");
    assert!(workflow.contains("tags: ['v*']"));
    assert!(workflow.contains("  workflow_dispatch:"));
    let publish = workflow
        .split_once("\n  publish:\n")
        .expect("publish job")
        .1;
    for required in [
        "needs: replay",
        "if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith(github.ref_name, 'v')",
        "environment: maven-central",
        "Tag does not match java/pom.xml version",
        "Version already on Maven Central; nothing to publish",
        "if error.code != 404:",
        "if: steps.central.outputs.exists == 'false'",
        "Maven Central publish requires secret $name",
        "CENTRAL_USERNAME",
        "CENTRAL_PASSWORD",
        "GPG_PRIVATE_KEY",
        "GPG_PASSPHRASE",
        "python3 - <<'PY_PUBLISH'",
    ] {
        assert!(publish.contains(required), "{required}");
    }
    let capi = read(".github/workflows/c-release.yml");
    for line in capi.lines().filter(|line| {
        (line.trim_start().starts_with("- target:") || line.trim_start().starts_with("os:"))
            && !line.contains("aarch64-pc-windows-msvc")
            && !line.contains("windows-11-arm")
    }) {
        assert!(workflow.contains(line), "matrix must preserve {line}");
    }
    for required in [
        "matrix: *platforms",
        "needs: jar",
        "name: java-jars",
        "Replay from the combined jar without library overrides",
        "mvn --batch-mode --no-transfer-progress -f java/pom.xml verify",
        "java/src/main/resources/native",
    ] {
        assert!(workflow.contains(required), "{required}");
    }
}

#[test]
fn given_nuget_workflow_when_read_then_only_a_version_tag_publishes_from_environment_nuget() {
    let text = read(".github/workflows/nuget.yml");
    let publish = text.split_once("\n  publish:\n").expect("publish job").1;
    assert!(publish.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(publish.contains("environment: nuget"));
    assert_eq!(text.matches("dotnet nuget push").count(), 1);
    assert!(!text.contains("uses: ricemath/"));
}
