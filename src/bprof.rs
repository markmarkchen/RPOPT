//! Per-build phase timer (feature `radius_split`, off by default; examples/build_profile.rs).
//!
//! A thread-local scratch collects, for one candidate, the nanoseconds of each phase of its region build and the number of LPs
//! (`LP_CALLS` deltas) of the LP phases; `commit(outcome)` adds the scratch to the global table of that outcome and zeroes it.
//! Cost: one clock read per phase boundary (about 12 per build) and a few `LP_CALLS` sums. The phases are disjoint except
//! `BOX_FB` (engine fallbacks inside the box chain, a subset of `BOX`).
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

// phases (nanoseconds)
pub const LAW_TAB: usize = 0; // mplcp: law read from the parent's tableau (candidate_law)
pub const LAW_KKT: usize = 1; // law from the active set + KKT rows (kkt_region_from_law) + row filter and normalisation
pub const START: usize = 2; // feasible start point LP (no hint)
pub const CHEB: usize = 3; // Chebyshev LP(s), warm and cold
pub const CLIP: usize = 4; // vertex clip (nt 2..5) including the row LPs it leaves undecided
pub const BOX: usize = 5; // chained bounding-box LPs (box_chain_in), engine fallbacks included
pub const BOX_FB: usize = 6; // subset of BOX: engine LPs (fallbacks and failed starts)
pub const ROWS: usize = 7; // lp_path: per-row tests after the box (shortcuts and lp_row_binds)
pub const SHARED: usize = 8; // shared redundancy step (gen_cr_from_prepared / row_flags / lp_flags)
pub const FACET: usize = 9; // facet bookkeeping after the flags: kept lists, facet_single, row selection, duplicate rows, assembly
pub const GUARD: usize = 10; // mplcp tightness guard (residual, QP)
pub const MISC: usize = 11; // winners: other timed pieces
pub const NPH: usize = 12;
pub const PH_NAMES: [&str; NPH] = ["law_tab", "law_kkt", "start_lp", "cheb", "clip", "box", "box_fb", "rows", "shared", "facet", "guard", "misc"];

// counters
pub const C_ROWS_IN: usize = 0; // rows entering the redundancy step
pub const C_ROWS_KEPT: usize = 1; // rows kept (non redundant, before duplicate removal)
pub const C_FACETS: usize = 2; // rows of the final region
pub const C_BOX_OBJ: usize = 3; // box objectives (2 nt)
pub const C_BOX_ENG: usize = 4; // box objectives answered by the engine (fallback or failed start)
pub const C_BOX_FB: usize = 5; // chain objectives that fell back to the engine because the simplex failed
pub const C_BOX_INIT: usize = 6; // failed chain starts
pub const C_NO_START: usize = 7; // builds that needed a start LP
pub const C_COLD: usize = 8; // builds whose warm Chebyshev LP failed (cold LP run)
pub const C_CLIPFAIL: usize = 9; // clip did not apply (fell to LP path or shared builder)
pub const C_BOXPATH: usize = 10; // builds through the lp_path (box chain)
pub const C_SHAREDPATH: usize = 11; // builds through the shared redundancy step
pub const NCT: usize = 12;
pub const CT_NAMES: [&str; NCT] = ["rows_in", "rows_kept", "facets", "box_obj", "box_engine", "box_fallback", "box_init_fail", "start_lp", "cold_cheb", "clip_fail", "boxpath", "sharedpath"];

pub const NOUT: usize = 3; // mplcp: 0 built at first attempt, 1 other; winners: 0 region built, 1 builder returned None
const SZ: usize = 2 * NPH + NCT + 1;
// layout: [0..NPH) ns, [NPH..2NPH) LPs, [2NPH..2NPH+NCT) counters, last: total ns (mplcp only)

thread_local! {
    static SCR: RefCell<[u64; SZ]> = const { RefCell::new([0; SZ]) };
}
#[allow(clippy::declare_interior_mutable_const)]
const Z: AtomicU64 = AtomicU64::new(0);
#[allow(clippy::declare_interior_mutable_const)]
const ZR: [AtomicU64; SZ] = [Z; SZ];
static G: [[AtomicU64; SZ]; NOUT] = [ZR; NOUT];
static N: [AtomicU64; NOUT] = [Z; NOUT];

#[inline]
pub fn now() -> Instant {
    Instant::now()
}
pub fn clear() {
    SCR.with(|s| *s.borrow_mut() = [0; SZ]);
}
pub fn add(ph: usize, t: Instant) -> u64 {
    let ns = t.elapsed().as_nanos() as u64;
    SCR.with(|s| s.borrow_mut()[ph] += ns);
    ns
}
pub fn add_ns(ph: usize, ns: u64) {
    SCR.with(|s| s.borrow_mut()[ph] += ns);
}
pub fn lp_delta(mark: u64) -> u64 {
    crate::solver::lp::LP_CALLS.load() - mark
}
pub fn add_lp_n(ph: usize, n: u64) {
    SCR.with(|s| s.borrow_mut()[NPH + ph] += n);
}
/// Adds to `GUARD` the time between `new()` and the drop, less the time up to `built()` (the builder's own part).
pub struct GuardTimer(Instant, Option<u64>);
impl GuardTimer {
    pub fn new() -> GuardTimer {
        GuardTimer(Instant::now(), None)
    }
    pub fn built(&mut self) {
        self.1 = Some(self.0.elapsed().as_nanos() as u64);
    }
}
impl Drop for GuardTimer {
    fn drop(&mut self) {
        if let Some(b) = self.1 {
            add_ns(GUARD, (self.0.elapsed().as_nanos() as u64).saturating_sub(b));
        }
    }
}
pub fn lp_mark() -> u64 {
    crate::solver::lp::LP_CALLS.load()
}
pub fn add_lp(ph: usize, mark: u64) {
    let d = crate::solver::lp::LP_CALLS.load() - mark;
    SCR.with(|s| s.borrow_mut()[NPH + ph] += d);
}
pub fn cnt(k: usize, v: u64) {
    SCR.with(|s| s.borrow_mut()[2 * NPH + k] += v);
}
/// Adds the scratch to the table of `outcome` (with `total_ns` of the whole build when known) and clears it.
pub fn commit(outcome: usize, total_ns: u64) {
    SCR.with(|s| {
        let mut s = s.borrow_mut();
        s[SZ - 1] = total_ns;
        for i in 0..SZ {
            G[outcome][i].fetch_add(s[i], Relaxed);
        }
        *s = [0; SZ];
    });
    N[outcome].fetch_add(1, Relaxed);
}
pub fn reset() {
    for o in 0..NOUT {
        N[o].store(0, Relaxed);
        for i in 0..SZ {
            G[o][i].store(0, Relaxed);
        }
    }
    for e in EXTRA.iter() {
        e.store(0, Relaxed);
    }
    clear();
}
/// (count, ns per phase, LPs per phase, counters, total ns) of one outcome
pub fn get(outcome: usize) -> (u64, [u64; NPH], [u64; NPH], [u64; NCT], u64) {
    let g = |i: usize| G[outcome][i].load(Relaxed);
    (N[outcome].load(Relaxed), std::array::from_fn(|i| g(i)), std::array::from_fn(|i| g(NPH + i)), std::array::from_fn(|i| g(2 * NPH + i)), g(SZ - 1))
}

// Search-side counters (mplcp): facets of searched regions and what became of them.
pub const X_REGIONS: usize = 0; // regions searched
pub const X_FACETS: usize = 1; // rows of searched regions
pub const X_ENTRY_SKIP: usize = 2; // skipped as the entry facet
pub const X_IDX_SKIP: usize = 3; // skipped by the index-first lookup
pub const X_NO_CAND: usize = 4; // searched, no candidate returned (Theta boundary, or neighbours known)
pub const X_WITH_CAND: usize = 5; // searched, at least one candidate
pub const X_CANDS: usize = 6; // candidates returned
pub const X_FRESH: usize = 7; // candidates not yet in Seen (a build is tried)
pub const X_DUP: usize = 8; // candidates already in Seen
pub const X_BUILT: usize = 9; // fresh candidates that gave a region
pub const NX: usize = 10;
pub const X_NAMES: [&str; NX] = ["regions_searched", "facets", "entry_skip", "index_skip", "searched_no_cand", "searched_with_cand", "cands", "fresh", "dup", "built"];
static EXTRA: [AtomicU64; NX] = [Z; NX];
pub fn xadd(k: usize, v: u64) {
    EXTRA[k].fetch_add(v, Relaxed);
}
pub fn xget() -> [u64; NX] {
    std::array::from_fn(|i| EXTRA[i].load(Relaxed))
}
