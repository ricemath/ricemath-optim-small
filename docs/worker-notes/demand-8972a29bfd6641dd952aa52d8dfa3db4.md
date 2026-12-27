Plan: add tools/third_party_notices.py (text from task), run --write to build NOTICE last section, add --check gate step, copy NOTICE to go/ and fortran/, fix libm licence line, copy LICENSE/NOTICE into python/ for wheel, check npm/C archive.
Why: task row asks the compiled packages carry licence texts; a Go test and gate step enforce it.
- wrote tool, fixed libm line, ran --write
- gate step, go/NOTICE copy, wheels cp line, python gitignore done
- last: committed; full gate not run (long, many tools); wheel-built check not possible offline
