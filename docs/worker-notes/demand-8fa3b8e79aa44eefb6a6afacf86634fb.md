# demand-8fa3b8e79aa44eefb6a6afacf86634fb

Plan: make wasm/js an installable npm package @ricemath/optim-small.
- package.json: drop private, add files/publishConfig/repository/engines, version from root Cargo.toml.
- optim-small.js: load() with no arg reads the packaged .wasm next to the .js.
- wasm/build-npm.sh, .gitignore entries, README, .github/workflows/npm.yml (OIDC, sha-pinned), wasm/tests/package.mjs.

Log:
- 23:06 read wrapper, gate, fixture_results format (col3 = TABLE index); writing files next
- 23:07 wrote package.json, load(), build-npm.sh, README, npm.yml, wasm/tests/package.mjs; node --test passes 4/4 in 11 s; running gate next
- 2026-12-07T23:09:14Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-8fa3b8e79aa44eefb6a6afacf86634fb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/optim-small.d.ts, wasm/js/optim-small.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:10:15Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-8fa3b8e79aa44eefb6a6afacf86634fb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/optim-small.d.ts, wasm/js/optim-small.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:11:15Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-8fa3b8e79aa44eefb6a6afacf86634fb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/optim-small.d.ts, wasm/js/optim-small.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:12:16Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-8fa3b8e79aa44eefb6a6afacf86634fb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/optim-small.d.ts, wasm/js/optim-small.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:13:16Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-8fa3b8e79aa44eefb6a6afacf86634fb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/optim-small.d.ts, wasm/js/optim-small.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:14:17Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-8fa3b8e79aa44eefb6a6afacf86634fb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/optim-small.d.ts, wasm/js/optim-small.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:15:18Z launcher: no commit for 60 s; 574 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-8fa3b8e79aa44eefb6a6afacf86634fb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/optim-small.d.ts, wasm/js/optim-small.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:16:18Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-8fa3b8e79aa44eefb6a6afacf86634fb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/optim-small.d.ts, wasm/js/optim-small.js, wasm/js/package.json, wasm/tests/package.mjs.
- 23:16 tools/gate.sh ends GATE GREEN; package test 4/4; done
