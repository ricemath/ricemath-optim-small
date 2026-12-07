"""Build the platform wheel `pyrmoptimsmall` with the C library of `capi/` inside."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-optim-small-capi"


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
        command = ["cargo", "build", "--release", "--locked", "-p", CRATE]
        subprocess.run(command, cwd=ROOT, check=True)  # noqa: S603, S607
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


def wheel_command() -> dict[str, type]:
    """Return a bdist_wheel that tags the wheel `py3-none-<platform>`."""
    try:
        from setuptools.command.bdist_wheel import bdist_wheel  # noqa: PLC0415
    except ImportError:  # setuptools before 70.1 keeps bdist_wheel in the wheel package
        from wheel.bdist_wheel import bdist_wheel  # noqa: PLC0415

    class PlatformWheel(bdist_wheel):
        """Write the tag `py3-none-<platform>`: ctypes needs no Python ABI."""

        def get_tag(self) -> tuple[str, str, str]:
            """Return the python, ABI and platform tags."""
            _, _, platform = super().get_tag()
            return "py3", "none", platform

    return {"bdist_wheel": PlatformWheel}


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildWithLibrary, **wheel_command()},
)
