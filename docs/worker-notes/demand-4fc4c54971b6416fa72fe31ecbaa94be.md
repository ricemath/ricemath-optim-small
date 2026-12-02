Implement the shared caller-owned C error detail ABI in capi/src/lib.rs.
Read the plan and boundary helpers, then add failing coverage before implementation.
Preserve status codes, move iteration-limit results to output structs, and keep errors local to each call.
Validate with the focused C API tests and tools/gate.sh; document the C rules in AGENTS.md.
