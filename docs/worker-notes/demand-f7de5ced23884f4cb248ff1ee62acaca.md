I will inspect the existing Hessian row and the reported post-check failures.
I will reduce added code by reusing the approved oracle helpers and correct Python typing.
I will preserve the method, generated data, and authorized file scope.
I will verify focused Rust tests and finish with the project gate.
Reused gen_fixtures.ltext/pow2ceil and formulas.hessian; workdps removes the false unused attribute finding. Pyright, vulture, ruff, and both focused Rust configurations pass.
The 362 required TSV lines leave 38 lines under the 400-line total budget; preserving the specified format and coverage requires an owner decision about generated data.
Final verification: pyright reports zero errors; vulture and ruff pass; both focused Hessian test configurations pass; tools/gate.sh ends GATE GREEN. Oracle regeneration cannot run because the approved oracle Python and mpmath/scipy are absent; generated data remains untouched.
Stopped with NEEDS_OWNER.json: recommend exempting generated Hessian data from the line budget; do not alter the fixed packet schema or drop required coverage without owner authorization.
