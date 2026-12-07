# demand-db6a5a9ac8e34906b61df0d6aa04e9f4
Review failed: gate step "gofumpt -l and goimports -l print nothing" lists go/cgo/optimsmallcgo.go.
Plan: see what gofumpt wants, reformat that file only, rerun tools/gate.sh until GATE GREEN, commit.
- gofumpt -w go/cgo/optimsmallcgo.go: removed one trailing space; running gate next
