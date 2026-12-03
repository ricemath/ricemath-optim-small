I will inspect the five modules and existing test helpers, then add tests for the listed surviving mutations.
Production code and generated fixtures will remain unchanged; private boundaries will use unit tests.
I will check mutations with cargo-mutants if available, otherwise apply and restore targeted edits.
I will document equivalent mutations and finish with the declared project gate.
Initial mutation run is active with two workers; added public callback-order, line-budget and simplex boundary tests plus private tie/shrink checks.
Focused tests found an ambiguous float type and a contraction setup that triggered shrink; corrected both test setups. Added exact Brent interpolation boundaries and duplicate-point replacement tests.
All 20 unit tests and four new integration tests now pass in 0.01 seconds per suite; lint checking is underway. The initial mutation sweep continues independently on its original snapshot.
