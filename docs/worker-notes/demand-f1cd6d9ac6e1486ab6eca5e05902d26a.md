# OPTIM-MUTANTS-7-FLOAT-GOLDEN worker notes
Plan: run cargo-mutants on src/float.rs and src/golden.rs, check each of the 6 MISSED mutants.
Hand analysis: all 6 look equivalent (disjoint bits for OR->XOR, exponent 897 gives same shift/value, a==b rejected before golden:92).
So: write docs/mutants/7-float-golden.md with the table; no src change; run gate.
- read code; starting cargo mutants run to confirm the MISSED list.
