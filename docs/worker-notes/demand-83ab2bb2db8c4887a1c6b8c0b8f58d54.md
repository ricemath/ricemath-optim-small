start: read AGENTS.md, check which of 19 functions missing in fortran/excel-xll/cobol, add per language.
fortran: add 4 bind(C) interfaces + nnls_work_len + test nnls.f90 replay; then xll, cobol
fortran done+tested (nnls.f90 passes, 0 failures). next: xll, cobol, coverage rust test, docs
xll: plan = new UDFs in xll.c + udf_list.h, harness.c extra test reading tests/data; docs/excel-xll.md; docs.c checks guide
xll.c + udf_list.h edited; next compile w/ mingw, harness/docs updates
