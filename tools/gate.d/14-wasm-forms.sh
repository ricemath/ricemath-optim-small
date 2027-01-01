step "JavaScript number forms: generated files"
python3 -I tools/gen_wasm_forms.py --check
node --test wasm/tests/forms.mjs
