I will inspect the current function documentation checker and repository rules.
The requested correction is to reduce the checker to the eight-function budget while preserving its checks.
I will run focused checker tests and the declared project gate, and record their outcomes here.
Confirmed the budget failure at nine functions, then folded the single-use return-type helper into check; the count is now eight including gate helpers.
All six Rust CLI tests and the crate documentation scan pass; running the complete project gate next.
Complete: the full gate ended GATE GREEN, including Python lint, Rust tests in both feature modes, rustdoc with warnings denied, and the microcontroller build; git diff --check passed.
