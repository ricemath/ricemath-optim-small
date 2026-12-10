import subprocess


def f(cmd: list[str]) -> None:
    subprocess.run(cmd, check=True)


def g(platform: str) -> None:
    if platform == "win32":
        subprocess.run(["cargo", "build"], check=True)
    else:
        subprocess.run(["/usr/bin/env", "cargo", "build"], check=True)


def h() -> None:
    args = ["cargo", "build"]
    subprocess.run(args, check=True)
