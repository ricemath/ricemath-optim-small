Inspect the repository plan and Excel bindings to account for the 22 named C functions.
Reuse existing worksheet names and document technical limits where callbacks cannot cross the cell API.
Add focused coverage checks and regenerate only the Excel gap list.
Run the relevant language and coverage gate steps; leave the full gate to factory validation.
Confirmed the new coverage tests fail on the base table. Recorded 20 callback exclusions, the native options-record limit and the existing fixed ODR model names; next validate the documentation and gap reduction.
