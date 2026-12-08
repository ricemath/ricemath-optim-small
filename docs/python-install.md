# Install pyrmathoptimsmall

## Requirements

The package needs Python 3.11 or newer (`requires-python = ">=3.11"`).
Each wheel has the `cp311-abi3` tag, so one wheel works on all Python versions from 3.11.
The package has no runtime dependency.
The [wheel notes](python-wheels.md) list the platforms.

## Install on Linux and macOS

1. Make a virtual environment: `python3 -m venv .venv`
2. Activate it: `. .venv/bin/activate`
3. Install the package: `pip install pyrmathoptimsmall`

## Install on Windows

1. Make a virtual environment: `py -m venv .venv`
2. Activate it in PowerShell: `.venv\Scripts\Activate.ps1`
3. Install the package: `pip install pyrmathoptimsmall`

## Check the installation

Run this code:

```python
import pyrmathoptimsmall as optim

result = optim.brent_min(lambda x: (x - 2.0) ** 2 + 1.0, 0.0, 5.0)
print(f"x = {result.x:.6f}, f(x) = {result.value:.6f}")
```

The code prints this line:

```text
x = 2.000000, f(x) = 1.000000
```

## Build from source

Use this procedure when no wheel matches your platform.
The release workflow builds no source distribution, so you build from the repository.
You need Git, Python 3.11 or newer and the `stable` Rust toolchain of `rust-toolchain.toml`.
The Python extension needs Rust 1.85 or newer.

These commands are for Linux.
On macOS, the library file name ends in `.dylib` instead of `.so`.

1. Get the source: `git clone https://github.com/ricemath/ricemath-optim-small`
2. Go into the folder: `cd ricemath-optim-small`
3. Make a virtual environment and activate it.
4. Install the build tool: `pip install "maturin>=1.8,<2"`
5. Build the C library and the wheel:

```sh
cargo build --release --locked -p ricemath-optim-small-capi
mkdir -p python/pyrmathoptimsmall/_lib
cp target/release/libricemath_optim_small_capi.so python/pyrmathoptimsmall/_lib/
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
cd python
maturin build --quiet --release --offline --locked -j 2 -o ../target/wheels
```

6. Install the wheel: `pip install ../target/wheels/pyrmathoptimsmall-*.whl`

## Use a C library that you built

The environment variable `RICEMATH_OPTIM_SMALL_LIB` gives the path of the C library.
When you set it, the package loads only that file.

1. Build the library in the source folder: `cargo build --release --locked -p ricemath-optim-small-capi`
2. Set the variable: `export RICEMATH_OPTIM_SMALL_LIB="$PWD/target/release/libricemath_optim_small_capi.so"`

The library file name depends on the system:

- Linux: `libricemath_optim_small_capi.so`
- macOS: `libricemath_optim_small_capi.dylib`
- Windows: `ricemath_optim_small_capi.dll`

Without the variable, the package first looks in the `_lib` folder of the package.
Then it looks in the `target/release` folder of a source checkout.

## When no library is found

The import raises `LibraryNotFoundError`, which is a subclass of `OSError`.
The message shows the value of the variable and the two default paths:

```text
library not found: RICEMATH_OPTIM_SMALL_LIB=None; wheel <wheel path>; default <default path>
```

## Uninstall

Run `pip uninstall pyrmathoptimsmall`.
