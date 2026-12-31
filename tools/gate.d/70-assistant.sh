step "assistant: descriptions, true examples and word search of docs/assistant (self-test first)"
PYTHONPATH=python RICEMATH_OPTIM_SMALL_LIB="$PWD/target/release/libricemath_optim_small_capi.so" python3 tools/check_assistant.py pyrmathoptimsmall --self-test
PYTHONPATH=python RICEMATH_OPTIM_SMALL_LIB="$PWD/target/release/libricemath_optim_small_capi.so" python3 tools/check_assistant.py pyrmathoptimsmall
