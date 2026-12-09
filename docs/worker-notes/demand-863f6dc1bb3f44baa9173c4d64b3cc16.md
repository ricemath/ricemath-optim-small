Plan: fix pyright/refurb findings and cut tools/sverif/fresh_points.py (and diff) under the bloat budget (400 lines), keeping the generated TSV byte-identical.
Fixed lint findings, cut to ~355 added lines; 706 generator rows identical before/after; 11 sverif tests and clippy pass. pyright/refurb need approval, not run. Next: gate.
