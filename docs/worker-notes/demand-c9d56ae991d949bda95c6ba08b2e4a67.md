Plan: fix 3 points (lint_script cfg unix, soname musl/missing-lib skip, bibliography tools/ absent skip). Edit only named files, focused cargo test, no gate.
- soname.rs: search order + skip on musl/other system; lint_script #![cfg(unix)] done
- bibliography main.rs: tools_present guard added
- Last: focused tests pass (bibliography 12, lint_script 4, soname 2). Committing.
