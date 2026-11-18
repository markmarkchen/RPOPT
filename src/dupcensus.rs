//! Redundancy census of mplcp (feature `dup_census`, off by default; examples/dup_census.rs).
//!
//! Two kinds of waste are counted, both per thread and per solve:
//!
//! 1. **Repeated work.** At the entry of a pure hot call (`enter`) the exact input bits are hashed with a 64-bit multiply-rotate hash; a per-solve set of
//!    hashes gives first calls and repeats. Two keys per call: the *strict* key holds every input that determines the output bits (a repeat is then a
//!    call whose result a cache would return unchanged), the *loose* key holds the problem data only (rows and right-hand sides, without the starting
//!    point or hint). A loose repeat that is not a strict repeat is a call whose answer is the same up to the solver's path. The call is timed from the
//!    end of the hashing to the guard's drop with `rdtsc`; the hashing is timed apart (`hash_cycles`).
//! 2. **Discarded work.** Cycles of build stages (`stage`) of a build attempt (`att_begin` .. `att_end`) are charged to the attempt's outcome; the stages
//!    of an attempt that ended refused are work whose result was thrown away. Further classes: zero rows (`zero_rows`), twin rows (`rows_end`),
//!    owned tableaux never read (`own_*`), facets whose candidates were all known (`facets_done`).
//!
//! A 64-bit hash can collide: a collision here can only inflate a repeat count (probability about n^2 / 2^65 for n distinct calls, below 1e-6 for the
//! 1e7 calls of the largest solve); no result is ever taken from the sets.
use crate::linalg::Mat;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default)]
pub struct IdHash(u64);
impl Hasher for IdHash {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!()
    }
    fn write_u64(&mut self, x: u64) {
        self.0 = x;
    }
}
type Set = HashSet<u64, BuildHasherDefault<IdHash>>;

#[inline(always)]
pub fn rdtsc() -> u64 {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::x86_64::_rdtsc()
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        use std::sync::OnceLock;
        static T0: OnceLock<std::time::Instant> = OnceLock::new();
        T0.get_or_init(std::time::Instant::now).elapsed().as_nanos() as u64
    }
}

/// Repeated-work classes
#[derive(Clone, Copy)]
#[repr(usize)]
pub enum C {
    RowLp = 0,
    ChebWarm,
    ChebCold,
    StartLp,
    BoxChain,
    Clip,
    LawActive,
    LawTableau,
    MemberDaqp,
    MemberLp,
    SeenKey,
    QpVerdict,
}
pub const NC: usize = 12;
pub const C_NAMES: [&str; NC] = ["row_lp", "cheb_warm", "cheb_cold", "start_lp", "box_chain", "clip", "law_active", "law_tableau", "member_daqp", "member_lp", "seen_key", "qp_verdict"];

/// Build stages
pub const S_LAWTAB: usize = 0; // tableau law of the candidate (build_cand)
pub const S_KKT: usize = 1; // active-set law and kkt_region_from_law
pub const S_START: usize = 2; // start LP (no hint)
pub const S_CERT: usize = 3; // facet-pair bound
pub const S_WARM: usize = 4; // warm Chebyshev LP
pub const S_COLD: usize = 5; // cold Chebyshev LP
pub const S_PRIMAL: usize = 6; // complete_primal_law
pub const S_CLIP: usize = 7; // vertex clip (with ordering)
pub const S_BOX: usize = 8; // shared_start + box chain
pub const S_ROWS: usize = 9; // per-row tests after the chain
pub const S_TIGHT: usize = 10; // tightness residual and QP verdicts of build_checked
pub const NS: usize = 11;
pub const S_NAMES: [&str; NS] = ["law_tableau", "kkt_law", "start_lp", "facet_pair", "cheb_warm", "cheb_cold", "primal_law", "clip", "box_chain", "row_tests", "tight_qp"];
/// outcomes of an attempt
pub const O_NAMES: [&str; 5] = ["built", "empty", "thin", "undecided", "singular"];

#[derive(Default, Clone)]
struct Acc {
    calls: u64,
    rep_s: u64,
    rep_l: u64,
    cyc: u64,
    cyc_rep_s: u64,
    cyc_rep_l: u64,
    /// bytes of the inputs of the first calls (a cache holding every distinct call would hold at least these)
    bytes_first: u64,
    /// bytes of one input, largest seen
    bytes_max: u64,
}

#[derive(Default, Clone)]
struct Att {
    n: u64,
    cyc: u64,
    stage: [u64; NS],
}

struct St {
    acc: [Acc; NC],
    sset: Vec<Set>,
    lset: Vec<Set>,
    hash_cyc: u64,
    att: [[Att; 2]; 5],
    cur_stage: [u64; NS],
    cur_t0: u64,
    cur_tl: bool,
    pend_law: u64,
    last_total: u64,
    first_tl_refused: u64,
    rescued_n: u64,
    rescued_cyc: u64,
    late_n: u64,
    late_cyc: u64,
    last_dt: u64,
    rl_bind_n: u64,
    rl_bind_cyc: u64,
    rl_red_n: u64,
    rl_red_cyc: u64,
    zr_total_rows: u64,
    zr_dropped_rows: u64,
    zr_est_cyc: u64,
    kkt_cyc: u64,
    twin_rows: u64,
    twin_cyc: u64,
    rowtest_cyc: u64,
    rowtest_n: u64,
    dedupe_dropped_rows: u64,
    dedupe_dropped_cyc: u64,
    rowc: Vec<u64>,
    own_made: u64,
    own_made_cyc: u64,
    own_dropped: u64,
    fac: Vec<(u64, usize, usize)>,
    fac_n: u64,
    fac_cyc: u64,
    fac_dup_n: u64,
    fac_dup_cyc: u64,
    fac_empty_n: u64,
    fac_empty_cyc: u64,
    cand_n: u64,
    cand_fresh: u64,
    shared_calls: u64,
    shared_some: u64,
    chain_regions: u64,
    expand_cyc: u64,
    nregions: u64,
}

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static ST: RefCell<Option<Box<St>>> = const { RefCell::new(None) };
}

fn new_st() -> Box<St> {
    Box::new(St {
        acc: Default::default(),
        sset: (0..NC).map(|_| Set::default()).collect(),
        lset: (0..NC).map(|_| Set::default()).collect(),
        hash_cyc: 0,
        att: Default::default(),
        cur_stage: [0; NS],
        cur_t0: 0,
        cur_tl: false,
        pend_law: 0,
        last_total: 0,
        first_tl_refused: 0,
        rescued_n: 0,
        rescued_cyc: 0,
        late_n: 0,
        late_cyc: 0,
        last_dt: 0,
        rl_bind_n: 0,
        rl_bind_cyc: 0,
        rl_red_n: 0,
        rl_red_cyc: 0,
        zr_total_rows: 0,
        zr_dropped_rows: 0,
        zr_est_cyc: 0,
        kkt_cyc: 0,
        twin_rows: 0,
        twin_cyc: 0,
        rowtest_cyc: 0,
        rowtest_n: 0,
        dedupe_dropped_rows: 0,
        dedupe_dropped_cyc: 0,
        rowc: vec![],
        own_made: 0,
        own_made_cyc: 0,
        own_dropped: 0,
        fac: vec![],
        fac_n: 0,
        fac_cyc: 0,
        fac_dup_n: 0,
        fac_dup_cyc: 0,
        fac_empty_n: 0,
        fac_empty_cyc: 0,
        cand_n: 0,
        cand_fresh: 0,
        shared_calls: 0,
        shared_some: 0,
        chain_regions: 0,
        expand_cyc: 0,
        nregions: 0,
    })
}

#[inline(always)]
fn on() -> bool {
    ON.with(|c| c.get())
}

fn with<R>(f: impl FnOnce(&mut St) -> R) -> R {
    ST.with(|s| {
        let mut b = s.borrow_mut();
        f(b.get_or_insert_with(new_st))
    })
}

/// Switches counting on this thread on or off. Turning it on starts a fresh solve record.
pub fn set_on(v: bool) {
    if v {
        ST.with(|s| *s.borrow_mut() = Some(new_st()));
    }
    ON.with(|c| c.set(v));
}

// ------------------------------------------------------------------ hashing

pub struct K {
    s: u64,
    l: u64,
    bytes: u64,
}
#[inline(always)]
fn mix(h: &mut u64, w: u64) {
    *h = (*h ^ w).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    *h ^= *h >> 32;
}
impl K {
    fn new(c: usize) -> K {
        K { s: 0x1234_5678_9ABC_DEF0 ^ c as u64, l: 0x0FED_CBA9_8765_4321 ^ c as u64, bytes: 0 }
    }
    /// a word in both keys
    pub fn both_u(&mut self, w: u64) {
        mix(&mut self.s, w);
        mix(&mut self.l, w);
        self.bytes += 8;
    }
    /// a word in the strict key only
    pub fn strict_u(&mut self, w: u64) {
        mix(&mut self.s, w);
        self.bytes += 8;
    }
    pub fn both_f(&mut self, v: &[f64]) {
        self.both_u(v.len() as u64);
        for x in v {
            mix(&mut self.s, x.to_bits());
            mix(&mut self.l, x.to_bits());
        }
        self.bytes += 8 * v.len() as u64;
    }
    pub fn strict_f(&mut self, v: &[f64]) {
        self.strict_u(v.len() as u64);
        for x in v {
            mix(&mut self.s, x.to_bits());
        }
        self.bytes += 8 * v.len() as u64;
    }
    pub fn strict_idx(&mut self, v: &[usize]) {
        self.strict_u(v.len() as u64);
        for x in v {
            mix(&mut self.s, *x as u64);
        }
        self.bytes += 8 * v.len() as u64;
    }
    pub fn both_idx(&mut self, v: &[usize]) {
        self.both_u(v.len() as u64);
        for x in v {
            mix(&mut self.s, *x as u64);
            mix(&mut self.l, *x as u64);
        }
        self.bytes += 8 * v.len() as u64;
    }
    pub fn both_mat(&mut self, m: &Mat) {
        self.both_u(((m.rows as u64) << 32) | m.cols as u64);
        self.both_f(&m.data);
    }
    /// folds an already computed hash (see `hash_f`) into both keys
    pub fn both_hash(&mut self, h: u64, bytes: u64) {
        mix(&mut self.s, h);
        mix(&mut self.l, h);
        self.bytes += bytes;
    }
}

/// A hash of a slice of floats and a matrix, for a key that several calls of one build share (computed once per build).
pub fn hash_rows(e: &Mat, f: &[f64], lo: &[f64], hi: &[f64]) -> u64 {
    if !on() {
        return 0;
    }
    let t0 = rdtsc();
    let mut h = 0x5151_5151_5151_5151u64;
    mix(&mut h, ((e.rows as u64) << 32) | e.cols as u64);
    for x in e.data.iter().chain(f).chain(lo).chain(hi) {
        mix(&mut h, x.to_bits());
    }
    with(|s| s.hash_cyc += rdtsc() - t0);
    h
}

pub struct Guard {
    c: usize,
    t0: u64,
    rep_s: bool,
    rep_l: bool,
}

impl Drop for Guard {
    fn drop(&mut self) {
        if self.t0 == 0 {
            return;
        }
        let dt = rdtsc().wrapping_sub(self.t0);
        let (c, rs, rl) = (self.c, self.rep_s, self.rep_l);
        with(|s| {
            s.last_dt = dt;
            let a = &mut s.acc[c];
            a.cyc += dt;
            if rs {
                a.cyc_rep_s += dt;
            }
            if rl {
                a.cyc_rep_l += dt;
            }
        });
    }
}

/// Registers a call of class `c` whose inputs `f` feeds into the keys; returns a guard that times the call.
#[inline]
pub fn enter(c: C, f: impl FnOnce(&mut K)) -> Guard {
    let ci = c as usize;
    if !on() {
        return Guard { c: ci, t0: 0, rep_s: false, rep_l: false };
    }
    let h0 = rdtsc();
    let mut k = K::new(ci);
    f(&mut k);
    let (rs, rl) = with(|s| {
        let rs = !s.sset[ci].insert(k.s);
        let rl = !s.lset[ci].insert(k.l);
        let a = &mut s.acc[ci];
        a.calls += 1;
        a.rep_s += rs as u64;
        a.rep_l += rl as u64;
        if !rs {
            a.bytes_first += k.bytes;
        }
        a.bytes_max = a.bytes_max.max(k.bytes);
        (rs, rl)
    });
    let t0 = rdtsc();
    with(|s| s.hash_cyc += t0 - h0);
    Guard { c: ci, t0: t0.max(1), rep_s: rs, rep_l: rl }
}

// ------------------------------------------------------------------ build stages and attempts

pub struct Stage {
    i: usize,
    t0: u64,
}
impl Drop for Stage {
    fn drop(&mut self) {
        if self.t0 != 0 {
            let dt = rdtsc().wrapping_sub(self.t0);
            with(|s| s.cur_stage[self.i] += dt);
        }
    }
}
#[inline]
pub fn stage(i: usize) -> Stage {
    Stage { i, t0: if on() { rdtsc().max(1) } else { 0 } }
}
/// Adds cycles to a stage directly (for code that cannot hold a guard).
pub fn stage_add(i: usize, cyc: u64) {
    if on() {
        with(|s| s.cur_stage[i] += cyc);
    }
}

/// Cycles of the tableau law of the next attempt (measured in build_cand before build_checked).
pub fn pend_law(cyc: u64) {
    if on() {
        with(|s| s.pend_law += cyc);
    }
}

pub fn att_begin(tableau_law: bool) {
    if !on() {
        return;
    }
    with(|s| {
        s.cur_stage = [0; NS];
        s.cur_stage[S_LAWTAB] = std::mem::take(&mut s.pend_law);
        s.cur_tl = tableau_law;
        s.cur_t0 = rdtsc();
    });
}

/// outcome: 0 built, 1 empty, 2 thin, 3 undecided, 4 singular
pub fn att_end(outcome: usize) {
    if !on() {
        return;
    }
    with(|s| {
        let total = rdtsc() - s.cur_t0 + s.cur_stage[S_LAWTAB];
        let tl = s.cur_tl as usize;
        let a = &mut s.att[outcome][tl];
        a.n += 1;
        a.cyc += total;
        for i in 0..NS {
            a.stage[i] += s.cur_stage[i];
        }
        s.last_total = total;
        s.first_tl_refused = if tl == 1 && (outcome == 2 || outcome == 3) { total } else { 0 };
    });
}

/// The attempt with the active-set law rescued a set whose tableau-law attempt was refused as thin or undecided: that first attempt was replaced.
pub fn rescue() {
    if on() {
        with(|s| {
            s.rescued_n += 1;
            s.rescued_cyc += s.first_tl_refused;
        });
    }
}

/// An attempt that ended built was refused afterwards (margin check).
pub fn late_reject() {
    if on() {
        with(|s| {
            s.late_n += 1;
            s.late_cyc += s.last_total;
        });
    }
}

/// build_region: rows of the unreduced system, rows dropped as zero, cycles of the law + kkt step (estimate of the cycles spent on the dropped rows:
/// kkt cycles times the dropped share of rows).
pub fn zero_rows(total: usize, dropped: usize, kkt_cyc: u64) {
    if on() {
        with(|s| {
            s.zr_total_rows += total as u64;
            s.zr_dropped_rows += dropped as u64;
            s.kkt_cyc += kkt_cyc;
            if total > 0 {
                s.zr_est_cyc += kkt_cyc * dropped as u64 / total as u64;
            }
        });
    }
}

// ------------------------------------------------------------------ rows

/// The result of the row LP just finished (its guard has dropped): rows that bind (kept) against rows proved redundant.
pub fn row_lp_result(binds: bool) {
    if on() {
        with(|s| {
            let dt = s.last_dt;
            if binds {
                s.rl_bind_n += 1;
                s.rl_bind_cyc += dt;
            } else {
                s.rl_red_n += 1;
                s.rl_red_cyc += dt;
            }
        });
    }
}

pub fn rows_begin(n: usize) {
    if on() {
        with(|s| {
            s.rowc.clear();
            s.rowc.resize(n, 0);
        });
    }
}
pub fn row_cost(p: usize, cyc: u64) {
    if on() {
        with(|s| {
            if p < s.rowc.len() {
                s.rowc[p] += cyc;
            }
            s.rowtest_cyc += cyc;
            s.rowtest_n += 1;
        });
    }
}

/// After the flags of the rows of one lp_path build: rows with an exact twin (same bits of row and offset) earlier in the system, and the rows that
/// `remove_duplicate_rows` drops from the non-redundant ones, with the cycles their tests cost.
pub fn rows_end(e: &Mat, f: &[f64], non_redundant: &[usize]) {
    if !on() {
        return;
    }
    let bits = |p: usize| -> (Vec<u64>, u64) { (e.row(p).iter().map(|x| if *x == 0.0 { 0 } else { x.to_bits() }).collect(), if f[p] == 0.0 { 0 } else { f[p].to_bits() }) };
    let mut first: std::collections::HashMap<u64, Vec<usize>, BuildHasherDefault<IdHash>> = Default::default();
    let key = |p: usize| -> u64 {
        let mut h = 0u64;
        for x in e.row(p) {
            mix(&mut h, if *x == 0.0 { 0 } else { x.to_bits() });
        }
        mix(&mut h, if f[p] == 0.0 { 0 } else { f[p].to_bits() });
        h
    };
    let mut twin = vec![false; e.rows];
    for p in 0..e.rows {
        let k = key(p);
        let v = first.entry(k).or_default();
        if v.iter().any(|&q| bits(q) == bits(p)) {
            twin[p] = true;
        } else {
            v.push(p);
        }
    }
    let nr: std::collections::HashSet<usize> = non_redundant.iter().copied().collect();
    with(|s| {
        for p in 0..e.rows {
            if twin[p] {
                s.twin_rows += 1;
                s.twin_cyc += s.rowc.get(p).copied().unwrap_or(0);
                if nr.contains(&p) {
                    s.dedupe_dropped_rows += 1;
                    s.dedupe_dropped_cyc += s.rowc.get(p).copied().unwrap_or(0);
                }
            }
        }
    });
}

// ------------------------------------------------------------------ tableaux, facets, candidates

pub fn own_made(cyc: u64) {
    if on() {
        with(|s| {
            s.own_made += 1;
            s.own_made_cyc += cyc;
        });
    }
}
pub fn own_dropped(n: u64) {
    if on() {
        with(|s| s.own_dropped += n);
    }
}

pub fn facets_begin() {
    if on() {
        with(|s| s.fac.clear());
    }
}
/// one facet of `expand_candidates`: cycles, and the range of candidates (`c0..c1`) it added
pub fn facet(cyc: u64, c0: usize, c1: usize) {
    if on() {
        with(|s| {
            s.fac_n += 1;
            s.fac_cyc += cyc;
            if c0 == c1 {
                s.fac_empty_n += 1;
                s.fac_empty_cyc += cyc;
            }
            s.fac.push((cyc, c0, c1));
        });
    }
}
/// after the claim loop: `fresh[i]` per candidate of the region. Facets that added candidates, all already seen.
pub fn facets_done(fresh: &[bool]) {
    if on() {
        with(|s| {
            let fac = std::mem::take(&mut s.fac);
            for (cyc, c0, c1) in fac {
                if c1 > c0 {
                    s.cand_n += (c1 - c0) as u64;
                    let nf = fresh[c0..c1].iter().filter(|x| **x).count();
                    s.cand_fresh += nf as u64;
                    if nf == 0 {
                        s.fac_dup_n += 1;
                        s.fac_dup_cyc += cyc;
                    }
                }
            }
        });
    }
}
pub fn expand(cyc: u64) {
    if on() {
        with(|s| {
            s.expand_cyc += cyc;
            s.nregions += 1;
        });
    }
}
pub fn shared_start(some: bool) {
    if on() {
        with(|s| {
            s.shared_calls += 1;
            s.shared_some += some as u64;
        });
    }
}
pub fn chain_region() {
    if on() {
        with(|s| s.chain_regions += 1);
    }
}

// ------------------------------------------------------------------ output

/// One JSON object with every accumulator (cycles are TSC ticks; divide by `tsc_per_ns` for ns).
pub fn dump() -> String {
    with(|s| {
        let mut o = String::from("{");
        o += "\"classes\":{";
        for i in 0..NC {
            let a = &s.acc[i];
            if i > 0 {
                o += ",";
            }
            o += &format!(
                "\"{}\":{{\"calls\":{},\"rep_strict\":{},\"rep_loose\":{},\"cyc\":{},\"cyc_rep_strict\":{},\"cyc_rep_loose\":{},\"distinct_strict\":{},\"bytes_first\":{},\"bytes_max\":{}}}",
                C_NAMES[i], a.calls, a.rep_s, a.rep_l, a.cyc, a.cyc_rep_s, a.cyc_rep_l, s.sset[i].len(), a.bytes_first, a.bytes_max
            );
        }
        o += &format!("}},\"hash_cycles\":{},\"attempts\":{{", s.hash_cyc);
        let mut first = true;
        for oc in 0..5 {
            for tl in 0..2 {
                let a = &s.att[oc][tl];
                if a.n == 0 {
                    continue;
                }
                if !first {
                    o += ",";
                }
                first = false;
                o += &format!("\"{}_{}\":{{\"n\":{},\"cyc\":{},\"stages\":{{", O_NAMES[oc], if tl == 1 { "tableau" } else { "active" }, a.n, a.cyc);
                for i in 0..NS {
                    if i > 0 {
                        o += ",";
                    }
                    o += &format!("\"{}\":{}", S_NAMES[i], a.stage[i]);
                }
                o += "}}";
            }
        }
        o += &format!(
            "}},\"rescued_n\":{},\"rescued_first_cyc\":{},\"late_n\":{},\"late_cyc\":{},\"zero_rows\":{{\"rows\":{},\"dropped\":{},\"kkt_cyc\":{},\"est_cyc\":{}}},\"rows\":{{\"lp_bind_n\":{},\"lp_bind_cyc\":{},\"lp_red_n\":{},\"lp_red_cyc\":{},\"tests\":{},\"cyc\":{},\"twin_rows\":{},\"twin_cyc\":{},\"dedupe_dropped\":{},\"dedupe_dropped_cyc\":{}}},\"own_tab\":{{\"made\":{},\"made_cyc\":{},\"dropped\":{}}},\"facets\":{{\"n\":{},\"cyc\":{},\"empty_n\":{},\"empty_cyc\":{},\"all_known_n\":{},\"all_known_cyc\":{},\"cands\":{},\"cands_fresh\":{},\"expand_cyc\":{},\"regions_expanded\":{}}},\"box\":{{\"chain_regions\":{},\"shared_calls\":{},\"shared_some\":{}}}}}",
            s.rescued_n, s.rescued_cyc, s.late_n, s.late_cyc, s.zr_total_rows, s.zr_dropped_rows, s.kkt_cyc, s.zr_est_cyc, s.rl_bind_n, s.rl_bind_cyc, s.rl_red_n, s.rl_red_cyc, s.rowtest_n, s.rowtest_cyc, s.twin_rows, s.twin_cyc, s.dedupe_dropped_rows, s.dedupe_dropped_cyc, s.own_made, s.own_made_cyc, s.own_dropped, s.fac_n, s.fac_cyc, s.fac_empty_n, s.fac_empty_cyc, s.fac_dup_n, s.fac_dup_cyc, s.cand_n, s.cand_fresh, s.expand_cyc, s.nregions, s.chain_regions, s.shared_calls, s.shared_some
        );
        o
    })
}

/// TSC ticks per nanosecond
pub fn tsc_per_ns() -> f64 {
    let t0 = std::time::Instant::now();
    let c0 = rdtsc();
    while t0.elapsed().as_millis() < 30 {}
    (rdtsc() - c0) as f64 / t0.elapsed().as_nanos() as f64
}
