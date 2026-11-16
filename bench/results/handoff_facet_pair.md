# Hand-off: facet-pair (branch `facet-pair`, from main 67ee914; not merged)

State: code, test, scripts, note, results, MAP and README done and committed. Both switches are off by default, so default behaviour equals 67ee914 (the one change is that the thinness constant has a name).

Read first: `docs/review/changes/facet-pair.md` (proof of the bound in section 1), then `bench/results/mplcp_facet_pair.md`.

Open points for the reviewer and the coordinator:
1. The brief's gate 2 (row-scaled variants identical) failed at the plain threshold (3 of 50 variants, 1 to 2 regions of `masses5_N3`); the cause is LP radius noise at those scales, not an unsound bound (note section 3). The default fraction 0.1 passes 50 of 50 and 161 of 161, at the price of about a third of the gain (`masses5_N4` 0.74 instead of 0.61).
2. (b) not implemented: no warm class agrees with the cold LP 100%. The `COLD_SKIP` switch is left in (default 0) only to reproduce the table; delete it if (b) is dropped.
3. Turning it on: `mplcp::set_facet_pair(1)` or `FACET_PAIR=1`. Merge decision is the coordinator's; the default stays off until the reviewer agrees.
4. Not measured: parallel runs, and problems outside the 161 and the 50 variants. The diagnostic `eprintln!` lines (`FPNEAR`, `FPWARM`) fire only in check modes 2 and 3.
5. Scratch: `/scratch/negishi/hsuhsing/facetpair/` holds outputs (target directory deleted); sources and binaries are in `~/rpopt/facetpair/`.
