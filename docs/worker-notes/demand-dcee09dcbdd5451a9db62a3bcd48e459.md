# Notes: OPTIM-SVERIF-FIX-R3-5-UPSTREAM-NAME-CROSSWALK

- Plan: classify scipy 1.18.1 optimize public names (counterpart / stated exclusion / uncovered) from the pinned page.
- First check whether docs/sources/scipy-1.18.1-optimize.html is here; if not, request it with NEEDS_INPUT.json.
- Found: docs/sources/ does not exist, so the page is not yet fetched. Next: check history and write the request.
- Wrote NEEDS_INPUT.json again (same URL and destination, per owner answers). report.md already records D1.12 as SKIPPED for this reason.
- Last line: stopping for input. Next run: add the PROVENANCE.md row, write the crosswalk, run tools/gate.sh.
