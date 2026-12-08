"""Check that python/pyproject.toml and the root Cargo.toml state the same version.

The Python package version follows the crate version. Standard library only.
Run with --self-test to check that a different version is rejected.
"""

import pathlib
import re
import sys

VERSION = re.compile(r'^version\s*=\s*"([^"]+)"\s*$', re.MULTILINE)


def first_version(text: str) -> str | None:
    """Return the first top-level `version = "..."` value of a TOML text."""
    found = VERSION.search(text)
    return found.group(1) if found else None


def compare(cargo: str, pyproject: str) -> list[str]:
    """Return the error list for the two manifest texts."""
    crate = first_version(cargo)
    python = first_version(pyproject)
    if crate is None:
        return ["Cargo.toml has no version"]
    if python is None:
        return ["python/pyproject.toml has no version"]
    if crate != python:
        return [f"python/pyproject.toml version {python} differs from Cargo.toml version {crate}"]
    return []


def self_test() -> list[str]:
    """Check that equal versions pass and that each mismatch or missing version fails."""
    failures = []
    if compare('version = "1.2.3"\n', '[project]\nversion = "1.2.3"\n'):
        failures.append("equal versions must pass")
    if not compare('version = "1.2.3"\n', '[project]\nversion = "1.2.4"\n'):
        failures.append("different versions must fail")
    if not compare('name = "x"\n', 'version = "1.2.3"\n'):
        failures.append("missing crate version must fail")
    if not compare('version = "1.2.3"\n', 'name = "x"\n'):
        failures.append("missing python version must fail")
    return failures


def main() -> int:
    """Check the repository, or run the self-test with --self-test."""
    if "--self-test" in sys.argv[1:]:
        failures = self_test()
        for failure in failures:
            print(f"check_versions self-test: {failure}", file=sys.stderr)
        if not failures:
            print("check_versions self-test: 4 cases ok")
        return 1 if failures else 0
    cargo = pathlib.Path("Cargo.toml").read_text(encoding="utf-8")
    pyproject = pathlib.Path("python/pyproject.toml").read_text(encoding="utf-8")
    errors = compare(cargo, pyproject)
    for error in errors:
        print(f"check_versions: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
