# Review: alloc-cut (mplcp allocation cut), Fable, 2026-11-17

Verdict: merge after fixes. The code is sound by reading:

- **Re-entry:** `clip_flags` and `build_region` do not re-enter the scratch they borrow (the `RefCell` of `CLIP_BUFS` is held only while `clip_n` runs; `BUILD_BUFS` is a `Cell` taken and put back around the clip with no early return in between).
- **Threads:** both scratches are thread-local, so the 4-thread `MplcpParallel` and `PivotParallel` paths each use their own.
- **Put-back on every return:** `clip_n` moves the buffers into locals and back on its single exit; the early `return None` paths of the body leave through the same wrapper.
- **Clear before read:** every buffer is cleared or refilled (`pts`, `npts`, `tight`, `ntight`, `bit`, `seen`, `order`, `slack`) before its first read; `val`, `ins` and `outs` are cleared per row. The hash map is only probed and inserted into, so its capacity cannot change results.
- **Exactness:** no arithmetic or loop order changed; the gate is bit-identical (163 `region_hash`, 50 walk variants).

Fixes asked for and done (see `bench/results/mplcp_alloc_cut.md`):

1. Cluster tests of the parallel and build paths (`mplcp_certificate`, `mplcp_tableau_law`, `presolve`, `box_cut`, `box_118`, `mplcp_guard_frac`, `mplcp_chain_skip`, `mplcp_rows`, `mplcp_facet_pair`, `mplcp_search_cut`, `mplcp_undecided`, `weakly_active`, `duplicate_rows`, `scale_tol`): counts in the write-up.
2. `cargo check` with `lp_census radius_split degen_profile mplcp_trace box118_diag`: builds.
3. Allocator wording: mimalloc is registered in 24 files, not only `ppopt_bench.rs`; the 0.93 to 0.94 gains are glibc numbers (`alg_time`, `hw_profile`), unmeasured and probably smaller under mimalloc.
4. Instruction accounting: the change adds about 1.7% of cheap new instructions (moves, clears, extends), so instructions fall 1.8% while the allocator share falls about 3.5 points.
5. Raw per-task timing JSONs (with node and load) and `hw` outputs committed.
