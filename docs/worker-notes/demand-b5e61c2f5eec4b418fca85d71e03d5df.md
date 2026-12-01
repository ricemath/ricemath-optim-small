Will reproduce the reported function documentation lint failure.
Will add the missing Usage and See also sections in src/diff.rs.
Will preserve numerical behavior, fixtures, dependencies, and the existing plan.
Will run the focused check and the declared project gate before finishing.
Reproduced src/diff.rs:217 missing Usage and See also; added both sections to hessian_fd without code changes. Focused documentation check now passes; next run the full gate.
Gate has passed documentation lint, formatting, clippy, lint self-tests, all default-feature tests, and all 25 doctests; no_std tests and documentation build remain.
Finished: full nice -n 10 bash tools/gate.sh exited 0 with GATE GREEN, including default/no_std tests, doctests, rustdoc, and the microcontroller build. Only Hessian documentation and this required work record changed.
