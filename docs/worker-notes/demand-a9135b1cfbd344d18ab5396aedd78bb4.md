# Worker notes: OPTIM-PYPI-PUBLISH-JOB

- Plan: rewrite .github/workflows/wheels.yml (py-v* trigger, pinned actions, publish job with trusted publishing).
- Add a gate.sh check that parses wheels.yml for the rules in the task.
- Write docs/python-release.md with the release steps and trusted publisher fields.
- Run tools/gate.sh and confirm GATE GREEN.
