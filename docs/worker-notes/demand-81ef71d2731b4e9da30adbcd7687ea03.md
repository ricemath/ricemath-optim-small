Plan: add docs/assistant data, tools/check_assistant.py, gate step, package data. Why: task OPTIM-ASSISTANT-DESCRIPTIONS.
built capi lib; listing public functions; next write check_assistant.py and data
turn ~15: reading functions.md; next: write tool + generator for data
tool written+committed; next: generator /tmp/gen.py for functions.json, questions.tsv
gen.py wrote functions.json; next run --write and fix
check passes except questions; writing questions.tsv
done: gate.d/70, test, changelog; final checks
