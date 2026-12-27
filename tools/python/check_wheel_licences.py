"""Check that each wheel in FOLDER holds the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

Each *.whl file must have *.dist-info/licenses/<name> for LICENSE-MIT, LICENSE-APACHE and
NOTICE, and each copy must equal the root file after line ends are made the same (Windows
can change them). Standard library only.
"""

import pathlib
import sys
import zipfile

LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def normal(data: bytes) -> bytes:
    """Return the bytes with CRLF and CR line ends made LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def problems_for(wheel: pathlib.Path, root: pathlib.Path = ROOT) -> list[str]:
    """Return the reasons the wheel fails.

    An empty list means the wheel holds every licence file, equal to the root file.
    """
    found: list[str] = []
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        for name in LICENCE_FILES:
            suffix = ".dist-info/licenses/" + name
            matches = [n for n in names if n.endswith(suffix)]
            if not matches:
                found.append(f"{wheel.name}: no *.dist-info/licenses/{name}")
            expected = normal((root / name).read_bytes())
            found.extend(
                f"{wheel.name}: {match} differs from {name}"
                for match in matches
                if normal(archive.read(match)) != expected
            )
    return found


def main(argv: list[str]) -> int:
    """Run the check on the folder named in argv and return the exit status."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = pathlib.Path(argv[1])
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: no .whl file in {folder}", file=sys.stderr)
        return 1
    problems = [problem for wheel in wheels for problem in problems_for(wheel)]
    for line in problems:
        print(line, file=sys.stderr)
    if problems:
        return 1
    print(f"check_wheel_licences: {len(wheels)} wheel(s) in {folder} hold the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
