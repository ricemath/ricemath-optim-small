Inspect the repository plan and Excel bindings to account for the 22 named C functions.
Reuse existing worksheet names and document technical limits where callbacks cannot cross the cell API.
Add focused coverage checks and regenerate only the Excel gap list.
Run the relevant language and coverage gate steps; leave the full gate to factory validation.
Confirmed the new coverage tests fail on the base table. Recorded 20 callback exclusions, the native options-record limit and the existing fixed ODR model names; next validate the documentation and gap reduction.
Gap generation removed exactly the 22 requested names. The coverage assertions exposed two callback typedef spellings, which are now checked explicitly. mw-test cannot dispatch Node tests (it invokes cargo with pytest flags), so run the project Node test command directly.
All focused type, ESLint, Prettier, metadata and manifest checks passed. The checker self-test passed; a base comparison confirms exactly 22 Excel gap removals and no additions. The wasm build passed; generate native replay results next and run all Excel tests.
Finished: all 37 Excel Node tests passed, including 93 native replay rows and existing ODR reference replays; TypeScript, ESLint, Prettier, metadata, manifest, add-in build, parts checks, checker/self-test and diff checks passed. Exactly 22 Excel gaps were removed with no additions. Full tools/gate.sh was intentionally left for factory validation under the session rule.
