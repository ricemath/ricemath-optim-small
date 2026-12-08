# Python package release

The Python package `pyrmathoptimsmall` is published to PyPI by `.github/workflows/wheels.yml`
through PyPI trusted publishing. No token and no secret are used. Nothing is uploaded unless a
`py-v*` tag is pushed.

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its
tag is `py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).

## Trusted publisher (once, before the first release)

On PyPI, add a trusted publisher to the project `pyrmathoptimsmall` with these fields:

- PyPI project: `pyrmathoptimsmall`
- Owner: `ricemath`
- Repository: `ricemath-optim-small`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1` for version `0.1.1`.
4. The `wheels` jobs build the wheels. The `publish` job checks that the version equals the tag
   and that every file in `dist` starts with `pyrmathoptimsmall-`, then uploads them to PyPI.

A `v*` tag is the Rust release and does not start this workflow.
The gate (`tools/gate.sh`) fails when a workflow file names the retired macOS runners `macos-13` or `macos-14`.
