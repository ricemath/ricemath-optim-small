Resolve the retained MATLAB callback const-pointer lint finding.
Inspect repository rules, the existing callback bridge, and gate checks.
Keep the existing wrapper behavior and task acceptance tests.
Run focused MATLAB checks and tools/gate.sh; record results here.
The retained finding concerns a helper that only reads callback context; made its data parameter const without changing the C ABI callbacks.
Focused GCC passed; const-qualifying the helper exposed cppcheck constParameterCallback warnings in generated ABI callbacks. Checking the generator before choosing the smallest ABI-safe correction.
Generator now documents and narrowly suppresses constParameterCallback for ABI-mandated void pointers; regenerated its table. Gate reached Go lint, then failed because the default staticcheck cache is read-only; retrying with process-local writable caches.
The lint baseline rejects new suppressions, so removed them. Callback context now owns and frees its latest MATLAB answer; adapters borrow const results, preserving the ABI without lint exceptions. Focused test_shapes passed 3/3 in 0.070 seconds before this lifecycle refinement; rerunning the gate and tests now.
Rebuilt the MEX after lifecycle changes: test_shapes passed 3/3 in 0.168 seconds, including bit comparisons, callback errors, and malformed results. Gate passed Rust/no_std and Go lint with writable caches; continuing remaining checks.
Focused cppcheck and clang-tidy now exit 0 with no project diagnostics or new exceptions. Generator check and empty skipped list pass. Full gate passed Go race tests, cross builds, and C smoke tests; WebAssembly and language bindings remain.
Complete: full tools/gate.sh exited 0 and ended GATE GREEN using writable process-local lint caches. Octave passed test_part1 4/4 and test_shapes 3/3; generator --check passed, --list-skipped printed nothing, and git diff --check passed. Final code changes are limited to the MEX callback lifecycle, generator, and regenerated table; this required worker note is the only additional path.
