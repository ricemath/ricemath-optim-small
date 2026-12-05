I will inspect the existing XLL work and repository requirements, then complete only the authorized XLL and gate changes.
I will verify the harness and lint checks, run the project gate, and record missing platform prerequisites and timings.
The task plan stays fixed; no Git writes, publication, service access, or SDK files will be used.
Reproduced prerequisite test 43 failure (13 skip lines counted as eight Excel lines); separated XLL checks while preserving all existing assertions.
All 57 prerequisite regression tests now pass; the focused XLL build/lint/Wine stages are running with installed platform tools.
