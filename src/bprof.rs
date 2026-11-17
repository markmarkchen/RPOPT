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
    glreset();
    for e in SN.iter().chain(SNS.iter()).chain(OV.iter()) {
        e.store(0, Relaxed);
    }
    for r in R1G.iter() {
        for e in r.iter() {
            e.store(0, Relaxed);
        }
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

// Facet classes of the searched facets (mplcp; branch search-settle): count and nanoseconds of the `adjacent` call (plus the per-facet setup) of each class.
// 0 searched, at least one candidate; 1..6 no vanishing row (Theta boundary) by row kind (omega, lambda, regular) and facet_single (1 omega single, 2 omega multi,
// 3 lambda single, 4 lambda multi, 5 regular single, 6 regular multi); 7..10 Case 1 toggle already in Seen (7 no index context, 8 facet_single false, 9 single
// but the lookup failed, 10 single and found but the slot is not Built); 11 rank-1 with no member to test (pm empty); 12 rank-1 with every member known;
// 13 rank-1 whose tested members were all empty; 14 certificate skip; 15 walk, no candidate; 16 other.
pub const NSC: usize = 17;
pub const SC_NAMES: [&str; NSC] = ["with_cand", "th_omega_single", "th_omega_multi", "th_lambda_single", "th_lambda_multi", "th_regular_single", "th_regular_multi", "c1_known_noctx", "c1_known_not_single", "c1_known_single_lookup_fail", "c1_known_single_slot_not_built", "r1_pm_empty", "r1_all_known", "r1_members_empty", "cert_skip", "walk_empty", "other_empty"];
static SN: [AtomicU64; NSC] = [Z; NSC];
static SNS: [AtomicU64; NSC] = [Z; NSC];
pub fn sadd(class: usize, ns: u64) {
    SN[class].fetch_add(1, Relaxed);
    SNS[class].fetch_add(ns, Relaxed);
}
pub fn sget() -> ([u64; NSC], [u64; NSC]) {
    (std::array::from_fn(|i| SN[i].load(Relaxed)), std::array::from_fn(|i| SNS[i].load(Relaxed)))
}
// Per-region overhead outside `adjacent` (nanoseconds): 0 index-first check at the pop (all pops), 1 setup before the facet loop, 2 facet loop wall time,
// 3 `seen_claim` of the candidates, 4 enqueue block after the candidates, 5 index lookups of the facets the loop skipped (entry and index-first), 6 pops dropped by index-first (count)
pub const NOV: usize = 8;
static OV: [AtomicU64; NOV] = [Z; NOV];
pub fn ovadd(slot: usize, v: u64) {
    OV[slot].fetch_add(v, Relaxed);
}
pub fn ovget() -> [u64; NOV] {
    std::array::from_fn(|i| OV[i].load(Relaxed))
}
thread_local! {
    static EXIT: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}
/// How the last `adjacent` call ended: 1 no vanishing row, 2 known Case-1 toggle, 3 certificate skip, 4 rank-1 pm empty, 5 rank-1 all known, 6 rank-1 members empty, 7 rank-1 candidates, 8 refused rank-1 then walk, 9 fast Case-1 candidate
pub fn set_exit(x: u8) {
    EXIT.with(|c| c.set(x));
}
pub fn get_exit() -> u8 {
    EXIT.with(|c| c.get())
}

// Phases inside `rank1_case2` of one facet (scratch, taken by `expand_candidates` and added to the table of the facet's class):
// 0 ns from entry to the member list (gates, multipliers, member lookups), 1 ns facet polytope setup, 2 ns cuts, 3 ns witness test, 4 ns DAQP, 5 ns LP,
// 6 members tested (unknown), 7 empty by a constant cut, 8 empty by DAQP, 9 empty by LP, 10 emitted by witness, 11 emitted by LP, 12 members known and skipped
// 13 facets that reached the early all-known check (r1cost bit 0), 14 of them skipped, 15 members given the two-row emptiness test (bit 2), 16 of them proved empty, 17 facets with every A + {c} - {j} known (whatever A + {c} is), 18 LP empties with no feasible point, 19 LP empties with radius at most 1e-9, 20 members at the DAQP stage with no coordinate bound
pub const NR1: usize = 21;
thread_local! {
    static R1S: std::cell::RefCell<[u64; NR1]> = const { std::cell::RefCell::new([0; NR1]) };
}
#[allow(clippy::declare_interior_mutable_const)]
const ZR1: [AtomicU64; NR1] = [Z; NR1];
static R1G: [[AtomicU64; NR1]; NSC] = [ZR1; NSC];
pub fn r1add(slot: usize, v: u64) {
    R1S.with(|s| s.borrow_mut()[slot] += v);
}
pub fn r1clear() {
    R1S.with(|s| *s.borrow_mut() = [0; NR1]);
}
pub fn r1commit(class: usize) {
    R1S.with(|s| {
        let mut s = s.borrow_mut();
        for i in 0..NR1 {
            R1G[class][i].fetch_add(s[i], Relaxed);
        }
        *s = [0; NR1];
    });
}
pub fn r1get() -> Vec<Vec<u64>> {
    (0..NSC).map(|c| (0..NR1).map(|i| R1G[c][i].load(Relaxed)).collect()).collect()
}

// Gap-ledger counters (mplcp): tableau rebuilds, depth-cap and budget causes, lp_core refactor path.
pub const G_REBUILD_N: usize = 0; // rebuild_dropped calls (tableau rebuilt from the active set when a region is popped)
pub const G_REBUILD_NS: usize = 1; // their time
pub const G_REFACTOR_CAP: usize = 2; // Case-1 candidates sent without a pivot because depth + 1 reached REFACTOR
pub const G_BUDGET_OVER: usize = 3; // candidates queued without a tableau because the live-parent budget was exceeded
pub const G_LPCORE_REFAC: usize = 4; // lp_core: refactor() calls after an Optimal exit that failed primal_ok, or an unbounded ray
pub const G_LPCORE_ACC: usize = 5; // lp_core: solves accepted after a refactor
pub const G_LPCORE_UNB_REFAC: usize = 6; // lp_core: refactor after an unproved Unbounded ray
pub const NG: usize = 7;
pub const G_NAMES: [&str; NG] = ["rebuild_n", "rebuild_ns", "refactor_cap", "budget_over", "lpcore_refactor", "lpcore_accept_after_refactor", "lpcore_unb_refactor"];
static GL: [AtomicU64; NG] = [Z; NG];
pub fn gl(k: usize, v: u64) {
    GL[k].fetch_add(v, Relaxed);
}
pub fn glget() -> [u64; NG] {
    std::array::from_fn(|i| GL[i].load(Relaxed))
}
pub fn glreset() {
    for e in GL.iter() {
        e.store(0, Relaxed);
    }
}

// Cost of the rank-1 call of mplcp by decision path (stage 2 of the redesign, feature `radius_split`): path 0 = tableau or data route decided, path 1 = QR decided.
// 0 rank-1 calls that reached the gate, 1 ns of the decision (`decide::dependency`), 2 ns from the decision to the member list (zcol check, multipliers, laws, Seen
// lookups, lambda), 3 ns of the member loop proper (`rank1_members_flat`), 4 members tested, 5 law rows read (the tableau's, or the KKT rows), 6 positive
// multipliers, 7 calls that reached the member loop
pub const NQC: usize = 8;
#[allow(clippy::declare_interior_mutable_const)]
const ZQC: [AtomicU64; NQC] = [Z; NQC];
static QRCOST: [[AtomicU64; NQC]; 2] = [ZQC; 2];
pub fn qrcost_add(path: usize, slot: usize, v: u64) {
    QRCOST[path][slot].fetch_add(v, Relaxed);
}
pub fn qrcost_get(path: usize) -> [u64; NQC] {
    std::array::from_fn(|i| QRCOST[path][i].load(Relaxed))
}
