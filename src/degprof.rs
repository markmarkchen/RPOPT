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
    (t.c.wrapping_sub(t0.c), t.i.wrapping_sub(t0.i) & MASK48)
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
pub const NS: usize = 22;
pub const S_NAMES: [&str; NS] = ["exp_setup", "pop_check", "resolve_lazy", "resolve_other", "seen_claim", "enqueue", "pre", "setup", "loop", "post", "total", "retry", "cand_rest", "pd_licq_gram", "pd_law", "pd_daqp1", "pd_prep", "pd_daqp2", "pd_lp", "pd_build", "pd_pop", "pd_push"];
static SL: [AtomicU64; NS * 3] = [Z; NS * 3];

// build outcomes (codes as radius_split): 0 built, 1 built by retry, 2 Empty, 3 Singular, 4 Thin, 5 Undecided, 6 margin, 7 forced, 8 release margin, 9 memo
pub const NB: usize = 10;
static BC: [AtomicU64; NB * 3] = [Z; NB * 3];
// pd tests by result: 0 licq, 1 empty, 2 region
static PDR: [AtomicU64; 3] = [Z; 3];

thread_local! {
    static EXIT: Cell<u8> = const { Cell::new(255) };
    static EARLY: Cell<bool> = const { Cell::new(false) };
    static LOOK: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    static TEST: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    static BCODE: Cell<u8> = const { Cell::new(255) };
    static MARKS: Cell<[Tk; 5]> = const { Cell::new([Tk { c: 0, i: 0 }; 5]) };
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
    let d = (now.c.wrapping_sub(t0.c), now.i.wrapping_sub(t0.i) & MASK48);
    add3(&FT, dc, d);
    let look = LOOK.with(|c| c.replace((0, 0)));
    let test = TEST.with(|c| c.replace((0, 0)));
    add2(&FL, dc, look);
    add2(&FX, dc, test);
    if let Some(e) = emit0 {
        add2(&FE, dc, (now.c.wrapping_sub(e.c), now.i.wrapping_sub(e.i) & MASK48));
    }
}
/// Charges a trivial facet iteration (entry skip, index-first) that began at `t0`.
pub fn fsimple(dc: usize, t0: Tk) {
    add3(&FT, dc, since(t0));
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
        add3(&SL, self.cur, (t.c.wrapping_sub(self.t.c), t.i.wrapping_sub(self.t.i) & MASK48));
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
pub fn build_commit(code: usize, t0: Tk) {
    add3(&BC, code, since(t0));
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
    let d = |a: usize, b: usize| (m[b].c.wrapping_sub(m[a].c), m[b].i.wrapping_sub(m[a].i) & MASK48);
    slot_d(S_PRE, d(0, 1));
    slot_d(S_SETUP, d(1, 2));
    slot_d(S_LOOP, d(2, 3));
    slot_d(S_POST, d(3, 4));
    slot_d(S_TOTAL, d(0, 4));
}

pub fn reset() {
    for a in FT.iter().chain(FL.iter()).chain(FX.iter()).chain(FE.iter()).chain(SL.iter()).chain(BC.iter()).chain(PDR.iter()) {
        a.store(0, Relaxed);
    }
}

/// JSON of all accumulators: arrays of [events, cycles, instructions] (L, X, E: [cycles, instructions])
pub fn dump() -> String {
    let g = |a: &[AtomicU64]| a.iter().map(|x| x.load(Relaxed).to_string()).collect::<Vec<_>>().join(",");
    let names = |n: &[&str]| n.iter().map(|s| format!("\"{s}\"")).collect::<Vec<_>>().join(",");
    format!(
        "{{\"tsc_per_ns\":{:.6},\"f_names\":[{}],\"f_total\":[{}],\"f_look\":[{}],\"f_test\":[{}],\"f_emit\":[{}],\"s_names\":[{}],\"slots\":[{}],\"builds\":[{}],\"pd_results\":[{}]}}",
        tsc_per_ns(),
        names(&F_NAMES),
        g(&FT),
        g(&FL),
        g(&FX),
        g(&FE),
        names(&S_NAMES),
        g(&SL),
        g(&BC),
        g(&PDR)
    )
}
