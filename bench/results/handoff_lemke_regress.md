# Hand-off: lemke-regress (branch `lemke-regress`, base main c83ce3d)

Result: `lemke_regress.md`. Change note with the soundness argument: `docs/review/changes/lemke-regress.md`. MAP: section 4 rows `FARKAS_REFINE`, `CHEB_MARGIN`, `lemke_trace`.

Code (all in `solver/` and `utils.rs`; `mplcp.rs` untouched): `refine_ray` and `farkas_retry` in `lp_core.rs`, thread-local band `farkas_margin`, `utils::chebyshev_ball` with band 1e-12, feature `lemke_trace` (`ltrace`), `examples/lemke_regress.rs`, `bench/lemke_exact.py`, three new tests in `farkas_tests`.

For the reviewer and the Lean model:
1. The refinement only changes which ray is tested; the bound is the audit-lp bound. Check that `farkas_raw` with `count = false` computes everything from the refined `y` (it does: `idx`, `val` are the arguments).
2. The Chebyshev band 1e-12 is the same theorem with another constant. The open question is the one stated in section 3 of the note: a facet empty on the data by less than 1e-9 is now `Infeasible`, and the data of a facet carry tableau noise of up to about 1e-9.
3. The masses4_N4 +1 region of e3fac37 is lost again (radius 1.1e-8, no QP solution at the centre); so are the other thin flips listed in the results file.

Not merged. Cluster: `/scratch/negishi/hsuhsing/lemkereg`; nothing is running; the node-local `/tmp` build directories are removed by their trap. Merge only the code, the two markdown files, the MAP rows and `bench/lemke_exact.py`.
