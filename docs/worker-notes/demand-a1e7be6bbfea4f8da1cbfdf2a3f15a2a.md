Plan: build wasm, write wasm/js/example.mjs, fill docs/wasm.md, add gate build+example step (no WebAssembly step existed in gate), README/CHANGELOG/PLAN lines.
Done: wasm built OK; example.mjs, gate steps, README, CHANGELOG, PLAN, docs/wasm.md sections written.
Blocked: every `node` run needs approval (refused), so the example output block and the changed-number try are missing. Not typed by hand (fixture rule). The marker block is left out so the awk step is not wrong; the gate example step would fail on the empty block until the owner pastes a run.
Next for the owner: run `node wasm/js/example.mjs <wasm>`, add the marker line and a text block to docs/wasm.md under ## Example.
