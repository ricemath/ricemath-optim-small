start: read AGENTS.md, check which of 19 functions missing in fortran/excel-xll/cobol, add per language.
fortran: add 4 bind(C) interfaces + nnls_work_len + test nnls.f90 replay; then xll, cobol
fortran done+tested (nnls.f90 passes, 0 failures). next: xll, cobol, coverage rust test, docs
xll: plan = new UDFs in xll.c + udf_list.h, harness.c extra test reading tests/data; docs/excel-xll.md; docs.c checks guide
xll.c + udf_list.h edited; next compile w/ mingw, harness/docs updates
- 2026-12-25T14:04:05Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-83ab2bb2db8c4887a1c6b8c0b8f58d54.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, fortran/fpm.toml, fortran/src/ricemath_optimsmall.f90, fortran/test/nnls.f90.
xll harness reference.c compiled; run wine next, then docs/excel-xll.md rows
xll done: 10 UDFs, reference.c, docs; wine harness 0 failures. next cobol
- 2026-12-25T14:07:38Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-83ab2bb2db8c4887a1c6b8c0b8f58d54.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/docs.h, excel-xll/tests/harness.c, excel-xll/tests/reference.c, fortran/fpm.toml, fortran/src/ricemath_optimsmall.f90, fortran/test/nnls.f90, tools/gate.sh.
cobol/tests/nnls.cob written, run_tests.sh step added; compile+run next
cobol nnls.cob passes. next: tests/language_coverage.rs, docs (cobol README, fortran README, functions.md, CHANGELOG)
coverage test tests/language_coverage.rs green; next docs: cobol/README, fortran/README, functions.md, CHANGELOG
docs done; check functions.md XLL curves lines, run cargo fmt/clippy on tests file, final summary
