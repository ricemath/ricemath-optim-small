Will reproduce the reported function documentation lint failure.
Will add the missing Usage and See also sections in src/diff.rs.
Will preserve numerical behavior, fixtures, dependencies, and the existing plan.
Will run the focused check and the declared project gate before finishing.
Reproduced src/diff.rs:217 missing Usage and See also; added both sections to hessian_fd without code changes. Focused documentation check now passes; next run the full gate.
