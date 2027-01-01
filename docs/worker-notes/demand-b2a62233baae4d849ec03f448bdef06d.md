OPTIM-NUMBER-FORMS-TOOL worker notes
- Plan: write tools/gen_number_forms.py verbatim from the task text (tabs kept), add the gate step, add AGENTS.md section, CHANGELOG entry.
- Run only `python3 -I tools/gen_number_forms.py --check` and the sha256 check; run lint checks of the changed Python file (ruff) if available.
- No whole-gate run (refused in this session).
- Done: tool written (tabs expanded to spaces with expand -i -t 4, sha de600d25 matches), gate part, AGENTS section, CHANGELOG part. --check exits 0, ruff baseline clean, check_lints ok, parts --check ok.
- Last: nothing left to do; the harness snapshot commits already hold the work.
