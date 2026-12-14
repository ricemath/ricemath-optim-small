"""Fill the @@NN@@ placeholders of docs/c-api.md with the real output of each example."""
import subprocess
import sys

LIB = "target/release/libricemath_optim_small_capi.a"
OUT = "target/capi/page"
PAGE = "docs/c-api.md"

subprocess.run(["sh", "capi/tests/check_page.sh", PAGE, LIB, OUT], check=False, capture_output=True)
text = open(PAGE).read()
for i in range(1, 18):
    base = f"{OUT}/{i:02d}"
    cc = ["cc", "-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I", "capi/include",
          base + ".c", LIB, "-ldl", "-lpthread", "-lm", "-o", base + ".bin"]
    r = subprocess.run(cc, capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"compile {i}: {r.stderr}")
    run = subprocess.run([base + ".bin"], capture_output=True, text=True)
    text = text.replace(f"@@{i:02d}@@", run.stdout.rstrip("\n"), 1)
open(PAGE, "w").write(text)
