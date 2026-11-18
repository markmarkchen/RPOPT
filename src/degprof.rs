//! Degeneracy profile (feature `degen_profile`, off by default; examples/degen_profile.rs).
//!
//! Charges the whole solve to classes by reading, at each boundary, a cycle counter (rdtsc) and a retired-instruction counter
//! (perf_event_open, read from user space with rdpmc, user mode only). No other timer of the crate is switched on by the feature, so the
//! instruction counts do not carry the clock reads of the `radius_split` timers. Where the platform has no counter the instruction columns are 0.
//!
//! Units: every accumulator holds (events, cycles, instructions). Cycles are TSC ticks; `tsc_per_ns` converts them.
use std::cell::Cell;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};

#[derive(Clone, Copy, Default)]
pub struct Tk {
    pub c: u64,
    pub i: u64,
}

const MASK48: u64 = (1u64 << 48) - 1;
/// Intervals whose instruction counter went backwards (a stale or wrapped read): counted in `glitches`, charged as 0. A real interval never exceeds 2^44.
static GLITCH: AtomicU64 = AtomicU64::new(0);
pub fn glitches() -> u64 {
    GLITCH.load(Relaxed)
}
/// Largest rejected interval (the wrapped 48-bit difference of a glitch), for the log. A stale-high read inflates an interval instead of
/// being caught by the backwards test, so the magnitude is reported next to the count.
static GLITCH_MAX: AtomicU64 = AtomicU64::new(0);
pub fn glitch_max() -> u64 {
    GLITCH_MAX.load(Relaxed)
}
#[inline(always)]
fn idelta(a: u64, b: u64) -> u64 {
    let d = a.wrapping_sub(b) & MASK48;
    if d > (1u64 << 44) {
        GLITCH.fetch_add(1, Relaxed);
        GLITCH_MAX.fetch_max(d, Relaxed);
        0
    } else {
        d
    }
}
/// address of the perf mmap page (`struct perf_event_mmap_page`; 0: no instruction counter). Fields used, by byte offset:
/// lock (u32) at 8, index (u32) at 12, offset (i64) at 16, capabilities (u64, bit 2 = cap_user_rdpmc) at 40, pmc_width (u16) at 48.
static PAGE: AtomicUsize = AtomicUsize::new(0);

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
unsafe extern "C" {
    fn syscall(num: i64, ...) -> i64;
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
}

/// Opens the instruction counter of the calling thread. Returns false when the platform or the kernel does not allow it.
pub fn open_counter() -> bool {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    unsafe {
        let mut attr = [0u64; 16];
        attr[0] = 0 | (128u64 << 32); // type HARDWARE, size
        attr[1] = 1; // PERF_COUNT_HW_INSTRUCTIONS
        attr[5] = 4 | 32 | 64; // pinned, exclude_kernel, exclude_hv
        let fd = syscall(298, attr.as_ptr(), 0i32, -1i32, -1i32, 0u64);
        if fd < 0 {
            return false;
        }
        let p = mmap(std::ptr::null_mut(), 4096, 1, 1, fd as i32, 0);
        if p as isize == -1 || p.is_null() {
            return false;
        }
        let idx = std::ptr::read_volatile(p.add(12) as *const u32);
        let caps = std::ptr::read_volatile(p.add(40) as *const u64);
        if idx == 0 || caps & 4 == 0 {
            return false;
        }
        PAGE.store(p as usize, Relaxed);
        true
    }
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    {
        false
    }
}

#[inline(always)]
pub fn tick() -> Tk {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    unsafe {
        let c = core::arch::x86_64::_rdtsc();
        let pg = PAGE.load(Relaxed);
        let mut i = 0u64;
        if pg != 0 {
            // the perf mmap read protocol: retry while the kernel updates the page (lock sequence), add the offset, and sign-extend the
            // counter by pmc_width. If the event is not on the PMU (index 0) the count is the offset alone.
            let rd32 = |off: usize| std::ptr::read_volatile((pg + off) as *const u32);
            loop {
                let seq = rd32(8);
                std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
                let idx = rd32(12);
                let mut count = std::ptr::read_volatile((pg + 16) as *const i64);
                if idx != 0 {
                    let width = std::ptr::read_volatile((pg + 48) as *const u16) as u32;
                    let (lo, hi): (u32, u32);
                    core::arch::asm!("rdpmc", in("ecx") idx - 1, out("eax") lo, out("edx") hi, options(nomem, nostack, preserves_flags));
                    let raw = (hi as u64) << 32 | lo as u64;
                    let sh = 64 - width.clamp(1, 64);
                    let pmc = ((raw << sh) as i64) >> sh;
                    count = count.wrapping_add(pmc);
                }
                std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
                if rd32(8) == seq {
                    i = count as u64;
                    break;
                }
            }
        }
        Tk { c, i }
    }
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    {
        use std::sync::OnceLock;
        static T0: OnceLock<std::time::Instant> = OnceLock::new();
        let t0 = T0.get_or_init(std::time::Instant::now);
        Tk { c: t0.elapsed().as_nanos() as u64, i: 0 }
    }
}

/// (cycles, instructions) since `t0`
#[inline(always)]
pub fn since(t0: Tk) -> (u64, u64) {
    let t = tick();
    (t.c.wrapping_sub(t0.c), idelta(t.i, t0.i))
}

/// TSC ticks per nanosecond (measured against the monotonic clock over 30 ms)
pub fn tsc_per_ns() -> f64 {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let t0 = std::time::Instant::now();
        let c0 = tick().c;
        while t0.elapsed().as_millis() < 30 {}
        let c1 = tick().c;
        (c1 - c0) as f64 / t0.elapsed().as_nanos() as f64
    }
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    {
        1.0
    }
}

#[allow(clippy::declare_interior_mutable_const)]
const Z: AtomicU64 = AtomicU64::new(0);

// facet classes of the neighbour search
pub const F_ENTRY: usize = 0; // entry facet skipped, no scan
pub const F_IDX: usize = 1; // settled by the index-first lookup, no scan
pub const F_THETA: usize = 2; // scan found no vanishing row (boundary of Theta)
pub const F_NDKNOWN: usize = 3; // one vanishing row, nonzero pivot, Case-1 toggle already known
pub const F_NDCAND: usize = 4; // same, toggle unknown: candidate emitted
pub const F_R1PM: usize = 5; // zero pivot, no positive multiplier (no member)
pub const F_R1KNOWN: usize = 6; // zero pivot, every member known
pub const F_R1EARLY: usize = 7; // early all-neighbours-known check, before the pivot is classified
pub const F_R1EMPTY: usize = 8; // zero pivot, unknown members tested, all empty
pub const F_R1FOUND: usize = 9; // zero pivot, unknown members tested, at least one region found
pub const F_TIEEMPTY: usize = 10; // walk, no candidate
pub const F_TIECAND: usize = 11; // walk, candidates
pub const F_CERT: usize = 12; // facet-pair certificate skip
pub const F_OTHER: usize = 13; // other empty
pub const F_PROBE: usize = 14; // other with candidates (Across probes)
pub const NF: usize = 15;
pub const F_NAMES: [&str; NF] = ["entry_skip", "index_first", "theta_boundary", "nondeg_known", "nondeg_cand", "r1_no_member", "r1_all_known", "early_all_known", "r1_members_empty", "r1_member_found", "tie_empty", "tie_cand", "cert_skip", "other_empty", "probe_cand"];

static FT: [AtomicU64; NF * 3] = [Z; NF * 3];
static FL: [AtomicU64; NF * 2] = [Z; NF * 2]; // member lookups (rank-1 classes)
static FX: [AtomicU64; NF * 2] = [Z; NF * 2]; // member tests
static FE: [AtomicU64; NF * 2] = [Z; NF * 2]; // candidate emission

// named slots
pub const S_EXPSETUP: usize = 0; // per-region setup before the facet loop
pub const S_POP: usize = 1; // index-first check of a popped region
pub const S_RES_LAZY: usize = 2; // tableau resolve of a Case-1 child (the pivot)
pub const S_RES_OTHER: usize = 3; // tableau resolve of a child without a pivot (rebuild from the active set, or none)
pub const S_CLAIM: usize = 4; // seen_claim of the candidates (Seen hashing)
pub const S_ENQ: usize = 5; // enqueue block (Seen insert, queue push)
pub const S_PRE: usize = 6; // call to entry of the solver
pub const S_SETUP: usize = 7; // entry to loop start (dedupe, Plcp::new, initial region, Seen)
pub const S_LOOP: usize = 8; // the main loop
pub const S_POST: usize = 9; // loop end to return (unreduce, relabel, Solution)
pub const S_TOTAL: usize = 10; // call to return
pub const S_RETRY: usize = 11; // retry builds inside build_cand (part of the build outcome time)
pub const S_CANDREST: usize = 12; // iteration of the candidate loop outside claim and build (not used)
// parametric_daqp
pub const P_LICQ: usize = 13; // count tests, parallel-row test, Gram LDL
pub const P_LAW: usize = 14; // multiplier law and the box early-empty test
pub const P_DAQP1: usize = 15; // DAQP stage 1 (lambda, theta rows)
pub const P_PREP: usize = 16; // stage 2 rows (mu) assembly and normalisation
pub const P_DAQP2: usize = 17; // DAQP stage 2
pub const P_LP: usize = 18; // LP fallback after a DAQP breakdown
pub const P_BUILD: usize = 19; // region build (kkt_region_from_law, gen_cr_from_kkt)
pub const P_POP: usize = 20; // pop, active-set extraction
pub const P_PUSH: usize = 21; // neighbour generation, explored-set hashing, queue push
// combinatorial (mask and general paths)
pub const C_RANK: usize = 22; // multiplier law (QP, nt > 1) and rank test of the child
pub const C_WIT: usize = 23; // witness tightness tests
pub const C_LP: usize = 24; // feasibility LP of the child
pub const C_BUILD: usize = 25; // region build that returned a region
pub const C_BUILDNONE: usize = 26; // region build that returned none (empty or not full dimensional)
pub const C_ENUM: usize = 27; // candidate generation, pruning-list test, witness pool for the children
pub const C_BOOK: usize = 28; // pruning-list insertion, region and parent list bookkeeping
pub const NS: usize = 29;
pub const S_NAMES: [&str; NS] = ["exp_setup", "pop_check", "resolve_lazy", "resolve_other", "seen_claim", "enqueue", "pre", "setup", "loop", "post", "total", "retry", "cand_rest", "pd_licq_gram", "pd_law", "pd_daqp1", "pd_prep", "pd_daqp2", "pd_lp", "pd_build", "pd_pop", "pd_push", "c_rank", "c_wit", "c_lp", "c_build", "c_build_none", "c_enum", "c_book"];
static SL: [AtomicU64; NS * 3] = [Z; NS * 3];

// build outcomes (codes as radius_split): 0 built, 1 built by retry, 2 Empty, 3 Singular, 4 Thin, 5 Undecided, 6 margin, 7 forced, 8 release margin, 9 memo
pub const NB: usize = 10;
static BC: [AtomicU64; NB * 3] = [Z; NB * 3];
// pd tests by result: 0 licq, 1 empty, 2 region
static PDR: [AtomicU64; 3] = [Z; 3];
// the facet classes again, for the facets of saturated expanded regions (|A| >= n_x): total, member lookups, member tests, emission
static FTS: [AtomicU64; NF * 3] = [Z; NF * 3];
static FLS: [AtomicU64; NF * 2] = [Z; NF * 2];
static FXS: [AtomicU64; NF * 2] = [Z; NF * 2];
static FES: [AtomicU64; NF * 2] = [Z; NF * 2];
// whole expand_candidates call of a region: 0 non-saturated, 1 saturated (events, cycles, instructions)
static RG: [AtomicU64; 6] = [Z; 6];
// successful builds of radius below 1e-6 (events, cycles, instructions); a subset of build codes 0 and 1
static BT: [AtomicU64; 3] = [Z; 3];
// the same for the shared builder of the other two solvers (masses-thin-split): [events, cycles, instructions] of successful thin builds of parametric_daqp (0..3) and
// combinatorial (3..6), then builds that returned no region of parametric_daqp (6..9) and combinatorial (9..12)
static BT2: [AtomicU64; 12] = [Z; 12];
// inside builds, by the final outcome code of the candidate: sub-phases 0 law and KKT rows, 1 start LP (no hint), 2 facet-pair certificate bound, 3 warm Chebyshev LP, 4 cold Chebyshev LP, 5 unused, 6 certificate fired (events only)
// thin-build diagnosis: 5 candidate law (pivot), 7 tightness guard and QP verdict, 8 clip attempt (nt <= 5 only), 9 post-Chebyshev setup (primal law, slack, sort), 10 box propagation and live rows,
// 11 box chain, 12 per-row tests (all), 13 lp_row_binds inside them (nested in 12), 14 assembly after the flags, 15 margin checks
pub const NSUB: usize = 16;
pub const SUB_NAMES: [&str; NSUB] = ["law_kkt", "start_lp", "cert_bound", "warm_cheb", "cold_cheb", "cand_law", "cert_fired", "tight_qp", "clip_try", "post_cheb", "box_prep", "box_chain", "row_tests", "row_lp", "assembly", "margin"];
static BSUB: [AtomicU64; NB * NSUB * 3] = [Z; NB * NSUB * 3];
// thin-build diagnosis: builds by final radius bucket (0 below 1e-6, 1 [1e-6,1e-4), 2 [1e-4,1e-2), 3 1e-2 and above, 4 failed builds, 5 built without a radius).
// Per bucket: builds, cycles, instructions, then NSUB x (events, cycles, instructions) of the sub-phases, then the NC counters of the build.
pub const NBK: usize = 6;
pub const NC: usize = 85;
pub const BK_STRIDE: usize = 3 + 3 * NSUB + NC;
pub const C_NAMES: [&str; NC] = ["rows_in", "live_rows", "rej_outer", "rej_chain", "tight_pt", "proj", "lp_rows", "steps", "engine_lps", "fallbacks", "init_fail", "rebuilt", "skipped", "kept", "facets", "box_objs", "region_calls", "chain_skip", "lp_start", "it_start", "lp_warm", "it_warm", "lp_cold", "it_cold", "lp_row", "it_row", "lp_box", "it_box", "piv_start", "short9_start", "short12_start", "bland_sw_start", "bland_it_start", "degen_it_start", "piv_warm", "short9_warm", "short12_warm", "bland_sw_warm", "bland_it_warm", "degen_it_warm", "piv_cold", "short9_cold", "short12_cold", "bland_sw_cold", "bland_it_cold", "degen_it_cold", "piv_row", "short9_row", "short12_row", "bland_sw_row", "bland_it_row", "degen_it_row", "piv_box", "short9_box", "short12_box", "bland_sw_box", "bland_it_box", "degen_it_box", "fb_slack", "fb_gap", "fb_reb_sing", "fb_reb_inf", "fb_noblock", "fb_sing", "fb_guard", "cf_slack", "cf_gap", "if_few_s", "if_sing_s", "if_few_e", "if_sing_e", "if_def_s", "if_def_e", "start_rep", "gap_acc", "tight_proj", "aud_rej_keeps", "aud_tight_drops", "aud_lp_cyc", "aud_lp_ins", "aud_rej_undec", "aud_tight_dup", "lt_3.667", "lt_4.5", "lt_6"];
static BKT: [AtomicU64; NBK * BK_STRIDE] = [Z; NBK * BK_STRIDE];

thread_local! {
    static EXIT: Cell<u8> = const { Cell::new(255) };
    static EARLY: Cell<bool> = const { Cell::new(false) };
    static LOOK: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    static TEST: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    static BCODE: Cell<u8> = const { Cell::new(255) };
    static MARKS: Cell<[Tk; 5]> = const { Cell::new([Tk { c: 0, i: 0 }; 5]) };
    static SAT: Cell<bool> = const { Cell::new(false) };
    static SUBACC: Cell<[(u64, u64, u64); NSUB]> = const { Cell::new([(0, 0, 0); NSUB]) };
    static CNT: Cell<[u64; NC]> = const { Cell::new([0; NC]) };
    static LPC: Cell<u64> = const { Cell::new(0) };
    static ITER: Cell<u64> = const { Cell::new(0) };
    static PIV: Cell<[u64; 6]> = const { Cell::new([0; 6]) };
    /// reason of the last failure inside boxlp (certify: 1 slack, 2 gap; rebuild_state: 3 singular, 4 infeasible; init_state: 5 too few independent tight rows, 6 singular)
    static CFR: Cell<u8> = const { Cell::new(0) };
    static LASTGAP: Cell<f64> = const { Cell::new(0.0) };
    static INITD: Cell<u64> = const { Cell::new(0) };
    static GAPALL: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) };
    static GAPEXIT: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) };
    static LOG: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

pub fn set_sat(b: bool) {
    SAT.with(|c| c.set(b));
}
/// Charges a whole expand_candidates call (started at `t0`) to the region class (saturated or not).
pub fn region_commit(sat: bool, t0: Tk, aset: &[usize]) {
    let d = since(t0);
    add3(&RG, sat as usize, d);
    log_line(|| format!("X\t{}\t{}\t{}", fmt_set(aset), d.0, d.1));
}
fn fmt_set(a: &[usize]) -> String {
    let mut v = a.to_vec();
    v.sort_unstable();
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}
/// Per-region log (one extra solve, off in the timed repetitions): lines X (expand cost of a region), B (built region), F (failed build), P (parametric_daqp region iteration).
pub fn log_start() {
    LOG.with(|l| *l.borrow_mut() = Some(vec![]));
    REGCH.with(|r| r.borrow_mut().clear());
    PARENTCH.with(|c| c.set((0, 0, 2)));
}
pub fn log_take() -> Vec<String> {
    LOG.with(|l| l.borrow_mut().take().unwrap_or_default())
}
fn log_line(f: impl FnOnce() -> String) {
    LOG.with(|l| {
        if let Some(v) = l.borrow_mut().as_mut() {
            v.push(f());
        }
    });
}
// chain-pays measurement: per-build trace of the box chain (cost after each objective, rows decided after each objective), the chain outcome
// of the parent region, and the number of rows the chain decided that the projection test would also decide. Only filled while the region log is on.
thread_local! {
    static TR0: Cell<Tk> = const { Cell::new(Tk { c: 0, i: 0 }) };
    static TRACE: std::cell::RefCell<Vec<(usize, u64, u64)>> = const { std::cell::RefCell::new(Vec::new()) };
    static TRC: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// (rows the chain decided, live rows, chain ran) of the last committed build
    static LASTCH: Cell<(u32, u32, u8)> = const { Cell::new((0, 0, 0)) };
    static PARENTCH: Cell<(u32, u32, u8)> = const { Cell::new((0, 0, 2)) };
    static REGCH: std::cell::RefCell<Vec<(u32, u32, u8)>> = const { std::cell::RefCell::new(Vec::new()) };
}
pub fn log_on() -> bool {
    LOG.with(|l| l.borrow().is_some())
}
/// Start of a box chain call: the trace is cleared and the clock set.
pub fn trace_begin() {
    if log_on() {
        TRACE.with(|t| t.borrow_mut().clear());
        TR0.with(|c| c.set(tick()));
    }
}
/// Objective `j` of the chain is done: cost since the start of the call.
pub fn trace_step(j: usize) {
    if log_on() {
        let d = since(TR0.with(|c| c.get()));
        TRACE.with(|t| t.borrow_mut().push((j, d.0, d.1)));
    }
}
pub fn trace_take() -> Vec<(usize, u64, u64)> {
    TRACE.with(|t| std::mem::take(&mut *t.borrow_mut()))
}
/// Prefix summary of this build's chain, "step:objective:cycles:instructions:decided;..."
pub fn set_trc(s: String) {
    TRC.with(|c| *c.borrow_mut() = s);
}
/// The chain outcome of the build just committed, stored for the region it created (see `note_region`).
pub fn note_region(idx: usize) {
    let v = LASTCH.with(|c| c.get());
    REGCH.with(|r| {
        let mut r = r.borrow_mut();
        if r.len() <= idx {
            r.resize(idx + 1, (0, 0, 2));
        }
        r[idx] = v;
    });
}
/// The region `idx` is being expanded: its children's builds log its chain outcome as the parent's.
pub fn set_parent(idx: usize) {
    let v = REGCH.with(|r| r.borrow().get(idx).copied().unwrap_or((0, 0, 2)));
    PARENTCH.with(|c| c.set(v));
}
pub fn pd_region_log(aset: &[usize], t0: Tk) {
    let d = since(t0);
    log_line(|| format!("P\t{}\t{}\t{}", fmt_set(aset), d.0, d.1));
}

/// Sub-phase timer inside a build: charged to the thread's accumulator on `end` or on drop (so every return path counts).
pub struct SubTimer {
    sub: usize,
    t: Tk,
    done: bool,
}
impl SubTimer {
    pub fn new(sub: usize) -> SubTimer {
        SubTimer { sub, t: tick(), done: false }
    }
    pub fn end(&mut self) {
        if !self.done {
            self.done = true;
            let d = since(self.t);
            SUBACC.with(|c| {
                let mut a = c.get();
                a[self.sub].0 += 1;
                a[self.sub].1 += d.0;
                a[self.sub].2 += d.1;
                c.set(a);
            });
        }
    }
}
impl Drop for SubTimer {
    fn drop(&mut self) {
        self.end();
    }
}
pub fn sub_count(sub: usize) {
    SUBACC.with(|c| {
        let mut a = c.get();
        a[sub].0 += 1;
        c.set(a);
    });
}
pub fn sub_clear() {
    SUBACC.with(|c| c.set([(0, 0, 0); NSUB]));
    CNT.with(|c| c.set([0; NC]));
    GAPALL.with(|g| g.borrow_mut().clear());
    GAPEXIT.with(|g| g.borrow_mut().clear());
}
/// Pivot counters of this thread: 0 pivots (non-DEGEN), 1 step below 1e-9, 2 step below 1e-12, 3 Bland switches, 4 pivots made under Bland's rule, 5 pivots of DEGEN phases.
#[inline(always)]
pub fn piv(k: usize) {
    PIV.with(|c| {
        let mut a = c.get();
        a[k] += 1;
        c.set(a);
    });
}
pub fn set_cfr(r: u8) {
    CFR.with(|c| c.set(r));
}
pub fn cfr() -> u8 {
    CFR.with(|c| c.get())
}
pub fn set_initd(d: u64) {
    INITD.with(|c| c.set(d));
}
/// Records a failure of `certify` by the gap cap: g over the cap (> 1).
pub fn gap_fail(ratio: f64) {
    LASTGAP.with(|c| c.set(ratio));
    GAPALL.with(|g| g.borrow_mut().push(ratio));
}
pub fn last_gap() -> f64 {
    LASTGAP.with(|c| c.get())
}
pub fn gap_exit(ratio: f64) {
    GAPEXIT.with(|g| g.borrow_mut().push(ratio));
}
/// Called by `box_chain_cut` after a failed `init_state`; site 0 the chain's start, 1 an engine optimum.
pub fn note_init_fail(site: usize) {
    let r = cfr();
    let b = 67 + 2 * site; // if_few_s / if_few_e; if_sing = +1
    match r {
        5 => {
            cnt(b, 1);
            cnt(71 + site, INITD.with(|c| c.get()));
        }
        _ => cnt(b + 1, 1),
    }
}
/// A failure of `optimise` (exit codes 0 slack, 1 gap, 2 rebuild singular, 3 rebuild infeasible, 4 no blocking row, 5 singular pivot, 6 iteration guard).
pub fn note_exit(x: usize) {
    cnt(58 + x, 1);
}
fn ratios_str(v: &[f64]) -> String {
    if v.is_empty() {
        "-".to_string()
    } else {
        v.iter().map(|x| format!("{x:.3e}")).collect::<Vec<_>>().join(",")
    }
}
/// Per-build counter (see `C_NAMES`).
pub fn cnt(k: usize, v: u64) {
    CNT.with(|c| {
        let mut a = c.get();
        a[k] += v;
        c.set(a);
    });
}
/// LP entry points and simplex iterations of this thread (hooked in lp_core::solve_from and the simplex loops).
#[inline(always)]
pub fn lp_inc() {
    LPC.with(|c| c.set(c.get() + 1));
}
#[inline(always)]
pub fn iter_inc() {
    ITER.with(|c| c.set(c.get() + 1));
}
pub fn lp_now() -> u64 {
    LPC.with(|c| c.get())
}
pub fn iter_now() -> u64 {
    ITER.with(|c| c.get())
}
/// Span over one LP call site: LPs and iterations charged to counters `base` (LPs) and `base + 1` (iterations); the pivot counters of the class
/// (base 18, 20, 22, 24, 26 = start, warm, cold, row, box) to the block from 28 (6 per class).
pub struct LpSpan(usize, u64, u64, [u64; 6]);
impl LpSpan {
    pub fn new(base: usize) -> LpSpan {
        LpSpan(base, lp_now(), iter_now(), PIV.with(|c| c.get()))
    }
    pub fn end(self) {
        cnt(self.0, lp_now() - self.1);
        cnt(self.0 + 1, iter_now() - self.2);
        let now = PIV.with(|c| c.get());
        let b = 28 + 6 * ((self.0 - 18) / 2);
        for k in 0..6 {
            cnt(b + k, now[k] - self.3[k]);
        }
    }
}
fn bucket_of(ok: bool, radius: Option<f64>) -> usize {
    if !ok {
        return 4;
    }
    match radius {
        None => 5,
        Some(r) if r < 1e-6 => 0,
        Some(r) if r < 1e-4 => 1,
        Some(r) if r < 1e-2 => 2,
        Some(_) => 3,
    }
}
fn sub_commit(code: usize) {
    let a = SUBACC.with(|c| c.replace([(0, 0, 0); NSUB]));
    for (k, x) in a.iter().enumerate() {
        let b = (code * NSUB + k) * 3;
        BSUB[b].fetch_add(x.0, Relaxed);
        BSUB[b + 1].fetch_add(x.1, Relaxed);
        BSUB[b + 2].fetch_add(x.2, Relaxed);
    }
}

pub fn set_exit(x: u8) {
    EXIT.with(|c| c.set(x));
}
pub fn set_early() {
    EARLY.with(|c| c.set(true));
}
pub fn scratch_clear() {
    EXIT.with(|c| c.set(255));
    EARLY.with(|c| c.set(false));
    LOOK.with(|c| c.set((0, 0)));
    TEST.with(|c| c.set((0, 0)));
}
pub fn add_look(d: (u64, u64)) {
    LOOK.with(|c| {
        let v = c.get();
        c.set((v.0 + d.0, v.1 + d.1));
    });
}
pub fn add_test(d: (u64, u64)) {
    TEST.with(|c| {
        let v = c.get();
        c.set((v.0 + d.0, v.1 + d.1));
    });
}

/// facet class from how `adjacent` ended
pub fn classify(has_cands: bool) -> usize {
    let exit = EXIT.with(|c| c.get());
    let early = EARLY.with(|c| c.get());
    match (has_cands, exit) {
        (false, 1) => F_THETA,
        (false, 2) => F_NDKNOWN,
        (false, 3) => F_CERT,
        (false, 4) => F_R1PM,
        (false, 5) if early => F_R1EARLY,
        (false, 5) => F_R1KNOWN,
        (false, 6) => F_R1EMPTY,
        (false, 8) => F_TIEEMPTY,
        (false, _) => F_OTHER,
        (true, 0) => F_NDCAND,
        (true, 7) => F_R1FOUND,
        (true, 8) => F_TIECAND,
        (true, _) => F_PROBE,
    }
}

fn add3(a: &[AtomicU64], k: usize, d: (u64, u64)) {
    a[k * 3].fetch_add(1, Relaxed);
    a[k * 3 + 1].fetch_add(d.0, Relaxed);
    a[k * 3 + 2].fetch_add(d.1, Relaxed);
}
fn add2(a: &[AtomicU64], k: usize, d: (u64, u64)) {
    a[k * 2].fetch_add(d.0, Relaxed);
    a[k * 2 + 1].fetch_add(d.1, Relaxed);
}

/// Charges the facet-loop iteration that began at `t0` to class `dc`; `emit0` is the start of the candidate emission, when there was one.
pub fn fcommit(dc: usize, t0: Tk, emit0: Option<Tk>) {
    let now = tick();
    let d = (now.c.wrapping_sub(t0.c), idelta(now.i, t0.i));
    add3(&FT, dc, d);
    let look = LOOK.with(|c| c.replace((0, 0)));
    let test = TEST.with(|c| c.replace((0, 0)));
    add2(&FL, dc, look);
    add2(&FX, dc, test);
    let sat = SAT.with(|c| c.get());
    if sat {
        add3(&FTS, dc, d);
        add2(&FLS, dc, look);
        add2(&FXS, dc, test);
    }
    if let Some(e) = emit0 {
        let em = (now.c.wrapping_sub(e.c), idelta(now.i, e.i));
        add2(&FE, dc, em);
        if sat {
            add2(&FES, dc, em);
        }
    }
}
/// Charges a trivial facet iteration (entry skip, index-first) that began at `t0`.
pub fn fsimple(dc: usize, t0: Tk) {
    let d = since(t0);
    add3(&FT, dc, d);
    if SAT.with(|c| c.get()) {
        add3(&FTS, dc, d);
    }
}
pub fn slot(id: usize, t0: Tk) {
    add3(&SL, id, since(t0));
}
pub fn slot_d(id: usize, d: (u64, u64)) {
    add3(&SL, id, d);
}
/// Phase guard: `to(id)` closes the current phase and opens `id`; the drop closes the current one (so every return path is charged).
pub struct PhaseGuard {
    cur: usize,
    t: Tk,
}
impl PhaseGuard {
    pub fn new(id: usize) -> PhaseGuard {
        PhaseGuard { cur: id, t: tick() }
    }
    pub fn to(&mut self, id: usize) {
        let t = tick();
        add3(&SL, self.cur, (t.c.wrapping_sub(self.t.c), idelta(t.i, self.t.i)));
        self.cur = id;
        self.t = tick();
    }
}
impl Drop for PhaseGuard {
    fn drop(&mut self) {
        slot(self.cur, self.t);
    }
}
pub fn pd_result(k: usize) {
    PDR[k].fetch_add(1, Relaxed);
}
pub fn set_build_code(c: u8) {
    BCODE.with(|x| x.set(c));
}
pub fn take_build_code(ok: bool) -> u8 {
    let c = BCODE.with(|x| x.replace(255));
    if c == 255 { if ok { 0 } else { 2 } } else { c }
}
pub fn build_commit(code: usize, t0: Tk, radius: Option<f64>, aset: &[usize]) {
    let d = since(t0);
    add3(&BC, code, d);
    let sub = SUBACC.with(|c| c.get());
    let cn = CNT.with(|c| c.replace([0; NC]));
    sub_commit(code);
    let ok = code <= 1;
    let bk = bucket_of(ok, radius);
    let b = bk * BK_STRIDE;
    BKT[b].fetch_add(1, Relaxed);
    BKT[b + 1].fetch_add(d.0, Relaxed);
    BKT[b + 2].fetch_add(d.1, Relaxed);
    for (k, x) in sub.iter().enumerate() {
        BKT[b + 3 + 3 * k].fetch_add(x.0, Relaxed);
        BKT[b + 4 + 3 * k].fetch_add(x.1, Relaxed);
        BKT[b + 5 + 3 * k].fetch_add(x.2, Relaxed);
    }
    for (k, x) in cn.iter().enumerate() {
        BKT[b + 3 + 3 * NSUB + k].fetch_add(*x, Relaxed);
    }
    if ok && radius.is_some_and(|r| r < 1e-6) {
        add3(&BT, 0, d);
    }
    let (gall, gexit) = (GAPALL.with(|g| std::mem::take(&mut *g.borrow_mut())), GAPEXIT.with(|g| std::mem::take(&mut *g.borrow_mut())));
    LASTCH.with(|c| c.set(((cn[3] + cn[4]) as u32, cn[1] as u32, (cn[15] > 0) as u8)));
    let trc = TRC.with(|c| std::mem::take(&mut *c.borrow_mut()));
    let par = PARENTCH.with(|c| c.get());
    log_line(|| {
        let subs = sub.iter().map(|x| x.2.to_string()).collect::<Vec<_>>().join(",");
        let cns = cn.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
        let subc = sub.iter().map(|x| x.1.to_string()).collect::<Vec<_>>().join(",");
        format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{},{},{}\t{}", if ok { "B" } else { "F" }, fmt_set(aset), d.0, d.1, code, radius.map_or("nan".to_string(), |r| format!("{r:.3e}")), subs, cns, ratios_str(&gall), ratios_str(&gexit), subc, par.0, par.1, par.2, if trc.is_empty() { "-" } else { &trc })
    });
}
/// parametric_daqp: region build alone (kkt_region_from_law and gen_cr_from_kkt) of a built region: line Q with cycles, instructions, LPs and simplex iterations.
pub fn pd_build_log(aset: &[usize], d: (u64, u64), lps: u64, iters: u64) {
    log_line(|| format!("Q\t{}\t{}\t{}\t{}\t{}", fmt_set(aset), d.0, d.1, lps, iters));
}

/// parametric_daqp (which 0) and combinatorial (which 1): one region build (`d` = cycles and instructions of the build alone, taken by the caller).
/// A built region's Chebyshev radius is computed here, after the timed span, so the build slot does not contain it; builds of radius below 1e-6 are
/// added to BT2. Region log: line K (built: set, cycles, instructions, radius) or G (build returned nothing: set, cycles, instructions).
pub fn solver_build(which: usize, aset: &[usize], d: (u64, u64), cr: Option<&crate::critical_region::CriticalRegion>) {
    match cr {
        Some(cr) => {
            let r = cr.chebyshev().map_or(f64::NAN, |x| x.1);
            if r < 1e-6 {
                add3(&BT2, which, d);
            }
            log_line(|| format!("K\t{}\t{}\t{}\t{}\t{:.3e}", which, fmt_set(aset), d.0, d.1, r));
        }
        None => {
            add3(&BT2, 2 + which, d);
            log_line(|| format!("G\t{}\t{}\t{}\t{}", which, fmt_set(aset), d.0, d.1));
        }
    }
}

/// marks: 0 call, 1 solver entry, 2 loop start, 3 loop end, 4 return
pub fn mark(k: usize) {
    let t = tick();
    MARKS.with(|m| {
        let mut v = m.get();
        v[k] = t;
        m.set(v);
    });
}
/// adds the five marks of one solve to the slots pre, setup, loop, post, total
pub fn end_rep() {
    let m = MARKS.with(|m| m.get());
    let d = |a: usize, b: usize| (m[b].c.wrapping_sub(m[a].c), idelta(m[b].i, m[a].i));
    slot_d(S_PRE, d(0, 1));
    slot_d(S_SETUP, d(1, 2));
    slot_d(S_LOOP, d(2, 3));
    slot_d(S_POST, d(3, 4));
    slot_d(S_TOTAL, d(0, 4));
}

fn all() -> [&'static [AtomicU64]; 16] {
    [&FT, &FL, &FX, &FE, &SL, &BC, &PDR, &FTS, &FLS, &FXS, &FES, &RG, &BT, &BSUB, &BKT, &BT2]
}

pub fn reset() {
    for a in all() {
        for x in a {
            x.store(0, Relaxed);
        }
    }
}

/// All accumulators as one vector (the per-repetition delta when taken after `reset` and one solve).
pub fn snapshot() -> Vec<u64> {
    all().iter().flat_map(|a| a.iter().map(|x| x.load(Relaxed))).collect()
}

/// Stores the sum of the given snapshots into the accumulators.
pub fn load_sum(v: &[Vec<u64>]) {
    let mut k = 0;
    for a in all() {
        for x in a {
            x.store(v.iter().map(|s| s[k]).sum(), Relaxed);
            k += 1;
        }
    }
}

/// (cycles, instructions) of the solve total in a snapshot (slot S_TOTAL).
pub fn snapshot_total(s: &[u64]) -> (u64, u64) {
    let base: usize = all()[..4].iter().map(|a| a.len()).sum();
    (s[base + 3 * S_TOTAL + 1], s[base + 3 * S_TOTAL + 2])
}

/// (sum of the class and slot instructions that lie inside the solve, total instructions) of a snapshot: facet classes, the per-region and
/// pd and combinatorial slots, against the solve total. The sum may not exceed the total (up to rounding).
pub fn snapshot_class_sum(s: &[u64]) -> (u64, u64) {
    let a = all();
    let off = |k: usize| a[..k].iter().map(|x| x.len()).sum::<usize>();
    let ft = off(0);
    let mut sum: u64 = (0..NF).map(|f| s[ft + 3 * f + 2]).sum();
    let sl = off(4);
    for k in (S_EXPSETUP..=S_ENQ).chain(P_LICQ..=C_BOOK) {
        sum += s[sl + 3 * k + 2];
    }
    (sum, s[sl + 3 * S_TOTAL + 2])
}

/// JSON of all accumulators: arrays of [events, cycles, instructions] (L, X, E: [cycles, instructions])
pub fn dump() -> String {
    let g = |a: &[AtomicU64]| a.iter().map(|x| x.load(Relaxed).to_string()).collect::<Vec<_>>().join(",");
    let names = |n: &[&str]| n.iter().map(|s| format!("\"{s}\"")).collect::<Vec<_>>().join(",");
    format!(
        "{{\"tsc_per_ns\":{:.6},\"f_names\":[{}],\"f_total\":[{}],\"f_look\":[{}],\"f_test\":[{}],\"f_emit\":[{}],\"s_names\":[{}],\"slots\":[{}],\"builds\":[{}],\"pd_results\":[{}],\"f_total_sat\":[{}],\"f_look_sat\":[{}],\"f_test_sat\":[{}],\"f_emit_sat\":[{}],\"regions_sat\":[{}],\"built_thin\":[{}],\"built_thin_ext\":[{}],\"sub_names\":[{}],\"build_sub\":[{}],\"bk_stride\":{},\"c_names\":[{}],\"bk\":[{}]}}",
        tsc_per_ns(),
        names(&F_NAMES),
        g(&FT),
        g(&FL),
        g(&FX),
        g(&FE),
        names(&S_NAMES),
        g(&SL),
        g(&BC),
        g(&PDR),
        g(&FTS),
        g(&FLS),
        g(&FXS),
        g(&FES),
        g(&RG),
        g(&BT),
        g(&BT2),
        names(&SUB_NAMES),
        g(&BSUB),
        BK_STRIDE,
        names(&C_NAMES),
        g(&BKT)
    )
}
