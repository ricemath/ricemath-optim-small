I will confirm the repository rules and plan before editing.
I will update the row line cap from 400 to 800 in AGENTS.md only.
I will check whether any tool or test enforces that number, then run the project gate.
Checked AGENTS.md and PLAN.md. CodeGraph index was empty; literal search found no enforcement of the cap in tools or tests.
Changed only the AGENTS.md cap from 400 to 800; new-file limit and adjacent rules remain unchanged.
Gate passed fixtures, spec checks, docs, formatting, clippy, all lint checks, and the standard Rust test and doctest suite. It was still running the no_std test step when command output ended.
I will confirm gate exit status, append the final work note, and verify only the authorized AGENTS.md line changed.
