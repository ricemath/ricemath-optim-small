I will reproduce the reported XLL include-check failures and make the smallest source correction.
I will read the repository plan and provenance rules before inspecting implementation files.
I will run the focused XLL checks and the declared project gate, preserving the assigned branch.
Reproducing the exact clang-tidy command; both files already include stddef.h after Windows headers, so I will test putting the standard header first.
Moved stddef.h before all Windows headers in both XLL translation units. Focused clang-tidy passes; the full gate has passed initial regression, fixture, spec, Rust lint and C lint checks.
