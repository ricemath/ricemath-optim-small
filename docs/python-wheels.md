# pyrmathoptimsmall wheels

## Platforms

The workflow [wheels.yml](../.github/workflows/wheels.yml) builds these wheels:

| Operating system | CPU | Platform tag | Python tag | Build runner |
|---|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux` x86_64 | `cp311-abi3` | `ubuntu-24.04` |
| Linux (glibc) | aarch64 | `manylinux` aarch64 | `cp311-abi3` | `ubuntu-24.04-arm` |
| macOS 11.0 or newer | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` | `macos-15-intel` |
| macOS 11.0 or newer | arm64 | `macosx_11_0_arm64` | `cp311-abi3` | `macos-14` |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` | `windows-2022` |

The Linux builds use the `manylinux: auto` setting.
The workflow does not set a minimum glibc version.
The wheel file name shows the exact `manylinux` tag.
The workflow builds no `musllinux` wheel.

## Contents of a wheel

- The compiled pyo3 module `pyrmathoptimsmall._native_pyo3`.
- The C library of the Rust core, in `pyrmathoptimsmall/_lib/`.
- The Python files, which include the `ctypes` layer.
- The type stubs `__init__.pyi` and the marker file `py.typed`.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE`.

## Runtime dependencies

The package has no runtime dependency.

## Source distribution

The workflow builds no source distribution.
See [Build from source](python-install.md#build-from-source).

## Tests of each wheel

The workflow installs each wheel in a new virtual environment.
It then runs the fixture replay test and the wheel test.

## Releases

A push of the tag `py-v<version>` starts the build and the upload.
The version in the tag must be equal to the version in `python/pyproject.toml`.
The workflow uploads the wheels through PyPI trusted publishing, without a token.
See the [release procedure](python-release.md).
