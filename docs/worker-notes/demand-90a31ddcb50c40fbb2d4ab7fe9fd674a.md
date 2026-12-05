Implement the four Cholesky XLL functions with an independently declared Excel ABI.
Write the Windows harness first, then registration, wrappers, and all future XLL gate stages.
Keep changes within the named task paths plus this required progress record.
Validate with focused builds and the repository gate; record unavailable tools and timings.
Harness first failed compilation because the ABI header did not exist; now the ABI, four adapters and registration are written. External reference was not read: network and provenance rules prohibit it; no SDK was accessed.
Windows Rust static library built in 6.33 seconds. Added the four XLL gate stages and began the focused cross-build/lint/Wine route; fixing diagnostics before the full gate.
Cross compilation passes. Clang initially used incompatible GCC intrinsic headers; removed that include path and corrected strict declaration/pointer-copy warnings. Full gate reached prerequisite regression tests and exposed one failure, under investigation.
Full gate fails existing gate-prerequisites test 43: it permits exactly eight Excel SKIPPED lines and forbids every new XLL skip reason. Its .github/workflows/gate-prerequisites.mjs path is protected by task scope; will request permission to update that regression after completing XLL validation.
Cppcheck found only small const/registration-alias style issues; corrected them. Replaced umbrella Windows headers with direct API headers for misc-include-cleaner; bit comparisons now copy to uint64_t before comparison, preserving the exact-bit requirement without floating memory-compare diagnostics.
XLL cross-build, clang-tidy, cppcheck and repository lint standard pass. Wine startup hit sandbox read-only /run/user/1000; retrying with XDG_RUNTIME_DIR inside target/xll/runtime, also set in the new gate stage.
Wine still requires the protected /run/user/1000/wine directory even with a workspace XDG_RUNTIME_DIR; removed the ineffective workaround. Harness execution and fresh/kept prefix timings cannot be measured in this sandbox. Full gate remains blocked by protected regression test 43; no existing gate step or test was changed.
Review corrected xlfRegister function-help placement and argument-name count. Import inspection found libgcc_s_seh-1.dll; added -static-libgcc so the XLL and harness do not need that compiler runtime DLL beside them.
