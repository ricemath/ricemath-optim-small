"""Build the platform wheel `pyrmoptimsmall` with the C library of `capi/` inside."""

from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path
from typing import TYPE_CHECKING

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

if TYPE_CHECKING:
    from setuptools.command.bdist_wheel import bdist_wheel
else:
    try:
        from setuptools.command.bdist_wheel import bdist_wheel
    except ImportError:  # setuptools before 70.1 keeps bdist_wheel in the wheel package
        from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_optim_small_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_optim_small_capi.dylib"
    return "libricemath_optim_small_capi.so"


def release_folder() -> Path:
    """Return the cargo release folder, under `target/<triple>/` when CARGO_BUILD_TARGET is set."""
    target = os.environ.get("CARGO_TARGET_DIR")
    base = Path(target) if target else ROOT / "target"
    triple = os.environ.get("CARGO_BUILD_TARGET")
    return base / triple / "release" if triple else base / "release"


class BuildWithLibrary(build_py):
    """Build the C library with cargo and copy it into the package `_lib/` folder."""

    def run(self) -> None:
        """Run cargo, then the normal build, then copy the shared library."""
        manifest = str(ROOT / "Cargo.toml")
        package = "ricemath-optim-small-capi"
        command = ["cargo", "build", "--release", "--locked", "--manifest-path", manifest]
        self.spawn([*command, "-p", package])
        super().run()
        source = release_folder() / library_name()
        if not source.is_file():
            message = f"cargo did not produce {source}"
            raise FileNotFoundError(message)
        folder = Path(self.build_lib) / "pyrmoptimsmall" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, folder / library_name())


class BinaryDistribution(Distribution):
    """Mark the distribution as platform specific: the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Return True so that bdist_wheel writes a platform tag."""
        return True


class PlatformWheel(bdist_wheel):
    """Write the tag `py3-none-<platform>`: ctypes needs no Python ABI."""

    def finalize_options(self) -> None:
        """Mark the root as platform specific when the distribution has native parts."""
        super().finalize_options()
        self.root_is_pure = not self.distribution.has_ext_modules()

    def get_tag(self) -> tuple[str, str, str]:
        """Return the python, ABI and platform tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
