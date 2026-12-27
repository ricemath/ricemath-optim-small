# demand-a48d54535d9747cca923ef0e482bbeba notes
- Plan: add 'use Math::RiceMath::OptimSmall qw(...);' to each printing example in docs/perl.md; fix tool that writes page if any; make perl/t example test write each example as-is and run with perl.
- Keep gate green; commit often.
- Found: branch already has docs/perl.md use-lines + 20-docs.t example test vs base. Verifying with prove + gate.
- FFI::Platypus missing: perl tests cannot run here. Imports checked OK (52 names). Trying gate for fact.
