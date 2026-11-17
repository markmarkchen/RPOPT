# Review: qr-stage1 (7b6ac30), Fable, 2026-11-16

Verdict: merge after one named fix (remove the stray `docs/review/MAP.md.bak`); no correctness finding. Read only.

Applied at merge (coordinator):
- `docs/review/MAP.md.bak` removed.
- `debug_assert!(self.pend.is_none())` added to `Basis::pivot_part`, `pivot_measure` and `row_data_parts` (they read stored `t` with no pending-pivot test, as the old free functions did).
- `Tab::fill_from`: `nt = src.width().saturating_sub(1)` (underflow on `Tab::empty()`, not reachable today).
- `cargo check --features lp_census,radius_split,mplcp_trace,box118_diag --examples` passes (the gate had not checked `mplcp_trace` and `box118_diag`).

Answers, condensed:
1. Parallel path clean: no new statics or shared state; per-thread `WS` work tableau fully overwritten by `fill_from` (sets `pend = None`); `trait Basis: Sized` has no Send/Sync bound, so a stage 2 QR type must stay `Send + Sync` (parents are shared as `Arc` across rayon threads).
2. No new panic: `col_of` unwraps as before; index stride `i * self.nc + k` equals the old `i * p.n + k` for region tableaux.
3. Only walk work tableaux are ever pending; every walk read is pend-aware. Reads relying on the caller having flushed: `entry_settled` (debug-asserted) and the three methods above (now asserted).
4. Stage 2 readiness (for the stage 2 brief): about 47 point-read sites, about 12 of them column reads written as point reads in `rank1_inner`, `adjacent`, `rank1_probe`, `measure_argmax` (use one `col_into` into caller scratch); no `RefCell` cache in the basis (would make it `!Sync`), use caller-owned scratch or `OnceLock`; `adjacent` calls `law_row` for all n rows per facet (largest QR cost risk unless laws are formed once per region); the rank-1 symmetry test `T[c,colw]` vs `-T[i,kk]` becomes vacuous under QR and needs the same treatment as the error estimates; `fill_from` materialises the whole tableau per walked facet (build by columns, price it); `rvars()`/`cvars()` slices, `col_of` linear scan at 17 sites, about 40 signatures still name `&Tab`.
5. Feature-gated code: `lp_census` blocks converted one for one; `radius_split` untouched; `fb_diag`/`infeas_diag` are not features on main.
6. Docs: no em dashes. Timing wording: "under 1% in the median, about 1% on a few mid-size problems" (masses5_N3 1.017, rand_t12 1.015, rand_t8 1.012) is more exact than "nothing measurable"; the extra alternations on the four out-of-range problems were selective. The change note lacks a "Conflict resolution" section (none was needed).
