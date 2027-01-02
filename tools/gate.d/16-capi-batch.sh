step "C library: batch calls test"
mkdir -p target/capi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/batch.c target/release/libricemath_optim_small_capi.a -ldl -lpthread -lm -o target/capi/batch
target/capi/batch
