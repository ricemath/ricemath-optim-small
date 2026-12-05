Resolve the retained MATLAB callback const-pointer lint finding.
Inspect repository rules, the existing callback bridge, and gate checks.
Keep the existing wrapper behavior and task acceptance tests.
Run focused MATLAB checks and tools/gate.sh; record results here.
The retained finding concerns a helper that only reads callback context; made its data parameter const without changing the C ABI callbacks.
Focused GCC passed; const-qualifying the helper exposed cppcheck constParameterCallback warnings in generated ABI callbacks. Checking the generator before choosing the smallest ABI-safe correction.
