Continue the Perl documentation row and preserve its acceptance criteria.
Read repository rules and inspect the retained lint and formatting findings.
Fix only authorized Perl documentation/example/test files as needed.
Run focused Perl checks and the declared gate; record outcomes here.
Reproduced perltidy failures in 20-docs.t and 21-dist.t; prior complex-map and backtick findings are already fixed. Applied the configured formatter to both tests.
Focused tests pass: 20-docs.t and 21-dist.t, 71 assertions; perlcritic and perltidy checks pass. An isolated document mutation failed as expected and named output line 1. The full gate is running.
README comparison with the dependency head confirms exactly one Perl sentence was added. Full gate has passed lint stages and is building the Rust tests; no distribution artifacts were left by the focused dist test.
Full gate remains in the Rust test build with no reported failure; awaiting its result before the final artifact check.
Full gate passed Rust tests and doctests and is checking no_std mode. Focused Perl assertions, mutation diagnostic, lint, formatting and README scope checks remain green.
Full gate stopped in Go staticcheck: its default cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME under /tmp, without repository configuration changes.
Awaiting the remaining full-gate checks; no source behavior changes were needed beyond formatting the two Perl tests.
