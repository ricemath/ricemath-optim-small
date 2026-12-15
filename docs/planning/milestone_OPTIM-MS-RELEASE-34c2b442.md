# Milestone OPTIM-MS-RELEASE-34c2b442: Release: the next version

- OPTIM-GATE-PREFIX-CHECK-SKIPS-PLANNING | Gate prefix check skips docs/planning records | 358806c4a706dce38deacbce2aa5b0c0d237bd4f
- OPTIM-PYTHON-PYO3-PYRMOPTIMSMALL | Python pyrmoptimsmall by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - OPTIM-PYTHON-PYO3-PYRMOPTIMSMALL-1 | pyrmoptimsmall pyo3 (a): Cargo package python/pyo3 and exception classes equal to _errors.py | a10f9c2db8be6c29d6ec4736d92ed9edc595a78e
    - OPTIM-PYTHON-WHEEL-PYRMOPTIMSMALL | Python wheel pyrmoptimsmall: the Rust C library inside a platform wheel, import package pyrmoptimsmall, gate step, wheel workflow | 4fa893ace1324663c013b2329d546d517d2c1fc9
  - OPTIM-PYTHON-PYO3-PYRMOPTIMSMALL-2 | pyrmoptimsmall pyo3 (b): every public function by source module, __init__ fallback, signature parity test and .pyi stubs | 39604ad72327ff2944419d48fdb986a9c3fd2b55
  - OPTIM-PYTHON-PYO3-PYRMOPTIMSMALL-3 | pyrmoptimsmall pyo3 (c): replay through pyo3, maturin wheel with both layers, wheels workflow, gate wheel step and docs | 2e5f80eb5bf55a5f2cc1ffe4b2ccc5961692f82b
- OPTIM-README-PROGRESS-20261207-1903 | Update factory progress in README | 2c2b71d8cde5a2ff02e4df966a158ed574ee7cfb
- OPTIM-SVERIF-4-RECHECK-2 | Optimsmall SVERIF recheck 2: check the open findings again after the fix rows, write the new grade and the next follow-ups | 507154f176cc81cddf58d3505a541de15fc573b5
  - OPTIM-SVERIF-FIX-R2-1-OPTIMIZER-SWEEPS | Add optimizer regime sweeps to SVERIF fresh checks | 8d102cc7b46c00d620047833e0241eb2e5f3932f
  - OPTIM-SVERIF-FIX-R2-2-SEALING-PROBE | Add external sealing probe and position sweep checks | 314719ceeeb6cea720bf4967ed15f4d19e499853
  - OPTIM-SVERIF-FIX-R2-3-PLAN-DEFERRALS | Align PLAN.md Later list with implemented methods | bd26bf31f6700224ccb6e2d352788cb83cc818c8
