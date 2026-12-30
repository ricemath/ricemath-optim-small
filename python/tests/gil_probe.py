"""Print the GIL state before and after the import of the package, in a fresh process."""

import importlib
import sys


def main() -> None:
    """Print two values: the GIL state before and after the import."""
    before = sys._is_gil_enabled()  # noqa: SLF001
    importlib.import_module(sys.argv[1] if len(sys.argv) > 1 else "pyrmathoptimsmall")
    print(before, sys._is_gil_enabled())  # noqa: SLF001


if __name__ == "__main__":
    main()
