Start: review state of lint.sh work vs base; check diff and findings.
- 2026-12-30T20:44:16Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-e0ffc1c1ae774ca7ade2b828e3d9fd90.md.
Fixed ada (main gpr only) and PERL5LIB in lint.sh; lint.sh --all clean for those; tests/lint_script.rs passes. Gate's duplicate lint commands left in gate.sh (some need compiled libs).
