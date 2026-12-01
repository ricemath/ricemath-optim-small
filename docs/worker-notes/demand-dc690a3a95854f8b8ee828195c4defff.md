Implement the Brent minimizer row within its three assigned source, test and spec paths.
Read the repository plan, provenance rules and module method before implementing.
Write replay and property tests first and confirm the missing implementation fails.
Implement the prescribed arithmetic and tie rules, then run focused tests and the project gate.
The first focused run failed on the missing brent_min import; implementation now follows the stub arithmetic and ties, with replay and evaluation-count properties ready to rerun.
All six focused tests pass, including both fixture types and the golden evaluation comparison; the full gate has passed fixture integrity, specs, formatting, clippy, lint checks and default-feature tests, and is checking no_std next.
Finished: tools/gate.sh exited 0 with GATE GREEN, including default and no-default-feature tests, docs and the installed microcontroller target build; only the assigned Brent files and required worker notes were edited.
