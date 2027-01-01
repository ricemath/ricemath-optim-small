step "C batch calls: scalar bits, invalid rows and length errors"
nice -n 10 cargo build --offline --locked -j 2 --release --manifest-path capi/Cargo.toml
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include capi/tests/batch.c target/release/libricemath_optim_small_capi.a -ldl -lpthread -lm -o target/batch-test
target/batch-test
step "Python batches: native double buffers"
PYTHONPATH=python RICEMATH_OPTIM_SMALL_LIB="$PWD/target/release/libricemath_optim_small_capi.so" python3 python/tests/batch_check.py
