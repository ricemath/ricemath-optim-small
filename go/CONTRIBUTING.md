# Contributing

The Go code is a port. Its behaviour comes from the Rust crate and from `spec/` in this repository.
A change starts there. Then change the Go code.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` to check everything. The last line must be `GATE GREEN`.

## Format and lint

The Go steps of `tools/gate.sh` are `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`.
The settings of `golangci-lint` are in [.golangci.yml](.golangci.yml).

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository root.
The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-optim-small/issues.
