Implement weighted nonlinear least squares by sharing the existing LM loop.
Read the repository plan and provenance rules before changing the row files.
Generate independent high-precision and scipy reference data, then prove failure before implementation.
Run weighted tests in both feature modes and the declared project gate.
The first weighted test failed with the expected missing API import; added weight validation and callback scaling around the existing LM entry point.
