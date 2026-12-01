Implement weighted nonlinear least squares by sharing the existing LM loop.
Read the repository plan and provenance rules before changing the row files.
Generate independent high-precision and scipy reference data, then prove failure before implementation.
Run weighted tests in both feature modes and the declared project gate.
The first weighted test failed with the expected missing API import; added weight validation and callback scaling around the existing LM entry point.
Generated 28 rows per precision from mpmath roots, scipy LM and the numpy mirror; completed independent replay and scaling properties, now resolving compile/precision checks.
Focused weighted tests passed with and without default features; fixed the gate's prohibited test macro and generator ruff findings, then restarted the full gate.
Strengthened uniform x4 scaling checks to use each generated row's own bound; the focused replay passes, and the full gate reached documentation and microcontroller builds.
Complete: final tools/gate.sh ended GATE GREEN, including all Rust tests in both feature modes, documentation, lints and the no_std microcontroller build; existing fixtures and shared files are unchanged.
