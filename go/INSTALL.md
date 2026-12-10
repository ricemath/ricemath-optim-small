# Install optimsmall

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install

Get the latest version:

```sh
go get ricemath.com/optim-small@latest
```

Get a fixed version:

```sh
go get ricemath.com/optim-small@v0.1.1
```

Import the package:

```go
import "ricemath.com/optim-small"
```

## Check

```go
package main

import (
	"fmt"

	optimsmall "ricemath.com/optim-small"
)

func main() { fmt.Println(optimsmall.Version) }
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later.
The ricemath.com go-import page names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with the `vendor` folder.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-optim-small
cd ricemath-optim-small/go
go test ./...
```

The repository-only tests run only in a clone.

## For maintainers: the cgo package

The folder `cgo` holds a package that calls the Rust C library.
It builds only with cgo and the tag `ricemath_capi`.
Run `go test -tags ricemath_capi ./cgo/...` in this folder after you build the C library.
