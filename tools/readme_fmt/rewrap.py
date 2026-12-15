"""One-off: README tables with 3+ columns to lists; Rust lines to 72 columns."""
import subprocess
import sys


def cells(line):
    return [c.strip() for c in line.strip().strip('|').split('|')]


def strip_dot(s):
    return s[:-1] if s.endswith('.') else s


def table_to_list(rows):
    head = cells(rows[0])
    out = []
    for r in rows[2:]:
        c = cells(r)
        if len(head) == 5:
            out.append(f"- {c[0]}: type {c[1]}; unit {strip_dot(c[2])}; "
                       f"meaning {strip_dot(c[3])}; limits {c[4]}")
        else:
            out.append(f"- {c[0]}: cause {strip_dot(c[1])}; to correct: {c[2]}")
    return out


def fmt_block(code):
    sig = code.lstrip().startswith('pub fn')
    body = code.rstrip('\n')
    if sig:
        src = body + " {}\n"
    else:
        src = "fn __w() {\n" + "".join(
            "    " + l + "\n" if l else "\n" for l in body.split('\n')) + "}\n"
    w = 72 if sig else 76
    p = subprocess.run(
        ["rustfmt", "--edition", "2024", "--config", f"max_width={w}", "--emit", "stdout"],
        input=src, capture_output=True, text=True)
    if p.returncode != 0:
        print("rustfmt failed", p.stderr[:300], file=sys.stderr)
        return None
    lines = p.stdout.rstrip('\n').split('\n')
    if sig:
        while lines and lines[-1].strip() in ("{}", "{", "}"):
            lines.pop()
        if lines[-1].endswith(" {}"):
            lines[-1] = lines[-1][:-3]
        elif lines[-1].endswith(" {"):
            lines[-1] = lines[-1][:-2]
        res = lines
    else:
        res = [l[4:] if l.startswith('    ') else l for l in lines[1:-1]]
    return "\n".join(res) + "\n"


lines = open('README.md').read().split('\n')
out = []
i = 0
while i < len(lines):
    l = lines[i]
    if l.startswith('```rust'):
        j = i + 1
        while not lines[j].startswith('```'):
            j += 1
        code = "\n".join(lines[i + 1:j]) + "\n"
        if any(len(x) > 72 for x in code.split('\n')):
            new = fmt_block(code)
            if new is not None:
                code = new
            if any(len(x) > 72 for x in code.split('\n')):
                print("long line left in block at line", i + 1, file=sys.stderr)
        out.append(l)
        out.extend(code.rstrip('\n').split('\n'))
        out.append(lines[j])
        i = j + 1
    elif l.startswith('|'):
        j = i
        while j < len(lines) and lines[j].startswith('|'):
            j += 1
        rows = lines[i:j]
        if len(cells(rows[0])) >= 3:
            out.extend(table_to_list(rows))
        else:
            out.extend(rows)
        i = j
    else:
        out.append(l)
        i += 1
open('README.md', 'w').write("\n".join(out))
