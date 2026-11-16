//! Diagnostic trace of the mplcp search for chosen active sets (feature `mplcp_trace`, off by default; not part of the solver).
//!
//! A target is an active set (numbered as in the program given to `solve`) with its region's rows and Chebyshev centre. The hooks in
//! `mplcp.rs` log, as text lines:
//!   FACET    a known region has a facet on a facet hyperplane of a target and contains the target's facet point (the centre projected onto
//!            the row): which row, whether the entry skip or the certificate skipped it, which path of `adjacent` answered, the sets it returned,
//!            and what a build of the target from the hint of that facet gives (warm and cold radius);
//!   GEN      a watched set (a target, or a set returned by a FACET search) was generated as a candidate: parent, row, kind;
//!   CAND     what `pivot_solve` did with it: already in `Seen` (built, or rejected for a recorded reason), or built / rejected and why;
//!   BUILD    the stages of `build_region` for such a candidate (the law, the zero-row test, the warm and cold Chebyshev radius).
use crate::critical_region::CriticalRegion;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Mutex;

pub struct Target {
    pub orig: Vec<usize>,
    pub reduced: Vec<usize>,
    /// unit rows (normal, offset) of the target region
    pub rows: Vec<(Vec<f64>, f64)>,
    /// the Chebyshev centre projected onto each row
    pub pts: Vec<Vec<f64>>,
    pub radius: f64,
    pub probes: usize,
}

#[derive(Default)]
pub struct State {
    pub kept: Vec<usize>,
    pub targets: Vec<Target>,
    pub log: Vec<String>,
    /// sets returned by a FACET search, to be followed in `pivot_solve`
    pub pending: HashMap<Vec<usize>, String>,
    /// reason a watched or pending set was rejected the first time
    pub rejected: HashMap<Vec<usize>, String>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

thread_local! {
    static PATH: Cell<&'static str> = const { Cell::new("?") };
    static NOTE: RefCell<String> = const { RefCell::new(String::new()) };
}

fn unit(a: &[f64], f: f64) -> (Vec<f64>, f64) {
    let n = a.iter().map(|v| v * v).sum::<f64>().sqrt();
    (a.iter().map(|v| v / n).collect(), f / n)
}

/// Starts a trace. `targets`: (active set in the numbering of the solved program, region rows E and f, Chebyshev centre, radius).
pub fn start(targets: Vec<(Vec<usize>, crate::linalg::Mat, Vec<f64>, Vec<f64>, f64)>) {
    let ts = targets
        .into_iter()
        .map(|(orig, e, f, c, r)| {
            let rows: Vec<(Vec<f64>, f64)> = (0..e.rows).map(|k| unit(e.row(k), f[k])).collect();
            let pts = rows.iter().map(|(a, b)| {
                let sft = b - a.iter().zip(&c).map(|(x, y)| x * y).sum::<f64>();
                c.iter().zip(a).map(|(ci, ai)| ci + sft * ai).collect()
            });
            Target { orig, reduced: vec![], rows: rows.clone(), pts: pts.collect(), radius: r, probes: 0 }
        })
        .collect();
    *STATE.lock().unwrap() = Some(State { targets: ts, ..Default::default() });
}

pub fn take_log() -> Vec<String> {
    STATE.lock().unwrap().as_mut().map(|s| std::mem::take(&mut s.log)).unwrap_or_default()
}

pub fn active() -> bool {
    STATE.lock().unwrap().is_some()
}

/// `kept[k]` = index (in the full program) of row k of the deduplicated program; empty for a solve without deduplication.
pub(super) fn set_kept(kept: &[usize]) {
    if let Some(s) = STATE.lock().unwrap().as_mut() {
        s.kept = kept.to_vec();
        let kc = s.kept.clone();
        for t in s.targets.iter_mut() {
            t.reduced = t.orig.iter().map(|&i| if kc.is_empty() { i } else { kc.iter().position(|&k| k == i).unwrap_or(usize::MAX) }).collect();
            t.reduced.sort_unstable();
        }
    }
}

fn orig(s: &State, set: &[usize]) -> Vec<usize> {
    if s.kept.is_empty() {
        set.to_vec()
    } else {
        set.iter().map(|&i| s.kept[i]).collect()
    }
}

pub(super) fn path(p: &'static str) {
    PATH.with(|c| c.set(p));
}

pub(super) fn last_path() -> &'static str {
    PATH.with(|c| c.get())
}

/// Index of the target whose (reduced) active set is `aset`.
pub(super) fn watched(aset: &[usize]) -> Option<usize> {
    let g = STATE.lock().unwrap();
    let s = g.as_ref()?;
    let mut a = aset.to_vec();
    a.sort_unstable();
    s.targets.iter().position(|t| t.reduced == a)
}

pub(super) fn reduced_of(ti: usize) -> Vec<usize> {
    STATE.lock().unwrap().as_ref().map(|s| s.targets[ti].reduced.clone()).unwrap_or_default()
}

pub(super) fn log(line: String) {
    if let Some(s) = STATE.lock().unwrap().as_mut() {
        s.log.push(line);
    }
}

pub(super) fn fmt_set(set: &[usize]) -> String {
    let g = STATE.lock().unwrap();
    match g.as_ref() {
        Some(s) => format!("{:?}", orig(s, set)),
        None => format!("{set:?}"),
    }
}

/// (target index, target row) pairs whose hyperplane is the negation of row `k` of `cur` and whose facet point lies in `cur`.
pub(super) fn facet_hits(cur: &CriticalRegion, k: usize) -> Vec<(usize, usize)> {
    let g = STATE.lock().unwrap();
    let Some(s) = g.as_ref() else { return vec![] };
    let (a, fk) = unit(cur.e.row(k), cur.f[k]);
    let mut hits = vec![];
    for (ti, t) in s.targets.iter().enumerate() {
        for (j, (aj, fj)) in t.rows.iter().enumerate() {
            if a.iter().zip(aj).all(|(x, y)| (x + y).abs() <= 1e-7) && (fk + fj).abs() <= 1e-7 * (1.0 + fk.abs()) {
                let p = &t.pts[j];
                let tol = t.radius.max(1e-9);
                let inside = (0..cur.e.rows).all(|i| {
                    let (ai, fi) = unit(cur.e.row(i), cur.f[i]);
                    ai.iter().zip(p).map(|(x, y)| x * y).sum::<f64>() <= fi + tol
                });
                if inside {
                    hits.push((ti, j));
                }
            }
        }
    }
    hits
}

/// A FACET event; `probe` builds the target from the hint of this facet (at most 4 probes per target) and returns the BUILD notes.
pub(super) fn facet_event(cur_set: &[usize], ti: usize, j: usize, k: usize, rows: usize, what: &str, returned: &[(String, Vec<usize>)], want_probe: bool) -> bool {
    let mut g = STATE.lock().unwrap();
    let s = g.as_mut().unwrap();
    let t = &mut s.targets[ti];
    let probe = want_probe && t.probes < 4;
    if probe {
        t.probes += 1;
    }
    let o = orig(s, cur_set);
    let ret: Vec<String> = returned.iter().map(|(kind, z)| format!("{kind} {:?}", orig(s, z))).collect();
    let line = format!("FACET target {:?} facet {j}: parent {:?} row {k} of {rows}: {what}; returned [{}]", s.targets[ti].orig, o, ret.join("; "));
    s.log.push(line);
    for (_, z) in returned {
        s.pending.insert(z.clone(), format!("target {:?} facet {j} parent {:?} row {k}", s.targets[ti].orig, o));
    }
    probe
}

pub(super) fn note_clear() {
    NOTE.with(|n| n.borrow_mut().clear());
}

pub(super) fn note(s: &str) {
    NOTE.with(|n| {
        let mut n = n.borrow_mut();
        if !n.is_empty() {
            n.push_str(" | ");
        }
        n.push_str(s);
    });
}

pub(super) fn note_take() -> String {
    NOTE.with(|n| std::mem::take(&mut *n.borrow_mut()))
}

/// True when `aset` is a target or was returned by a FACET search.
pub(super) fn interesting(aset: &[usize]) -> Option<String> {
    let g = STATE.lock().unwrap();
    let s = g.as_ref()?;
    let mut a = aset.to_vec();
    a.sort_unstable();
    if let Some(t) = s.targets.iter().find(|t| t.reduced == a) {
        return Some(format!("TARGET {:?}", t.orig));
    }
    s.pending.get(aset).map(|x| format!("returned by FACET search of {x}"))
}

pub(super) fn remember_rejection(aset: &[usize], why: &str) {
    if let Some(s) = STATE.lock().unwrap().as_mut() {
        s.rejected.entry(aset.to_vec()).or_insert_with(|| why.to_string());
    }
}

pub(super) fn rejection_of(aset: &[usize]) -> Option<String> {
    STATE.lock().unwrap().as_ref().and_then(|s| s.rejected.get(aset).cloned())
}

// ---------------------------------------------------------------------------------------------------------------------------------- census

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Bins of the signed Chebyshev radius r*: <-1e-4, [-1e-4,-1e-6), [-1e-6,-1e-7), [-1e-7,-1e-8), [-1e-8,0), [0,1e-8], >1e-8, undecided.
pub const RBINS: usize = 12;
pub const RLABELS: [&str; RBINS] = ["< -1e-4", "-1e-4 .. -1e-6", "-1e-6 .. -1e-7", "-1e-7 .. -1e-8", "-1e-8 .. -1e-10", "-1e-10 .. 0", "0 .. 1e-12", "1e-12 .. 1e-10", "1e-10 .. 1e-9", "1e-9 .. 1e-8", "> 1e-8", "undecided"];
/// r* under the tableau law of the candidates that the retry rescued.
pub static RESCUED: [AtomicU64; RBINS] = [const { AtomicU64::new(0) }; RBINS];
/// r* of candidates the builder refused at the radius stage, by the law of the attempt (0 tableau, 1 active set).
pub static RSTAR: [[AtomicU64; RBINS]; 2] = [[const { AtomicU64::new(0) }; RBINS], [const { AtomicU64::new(0) }; RBINS]];
/// Tableau-law candidates: total, the two laws on different sides of 1e-8, active-set law with |rho| <= 1e-7 (the grey zone), both radii undefined.
pub static SIDES: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];
pub const SIDE_LABELS: [&str; 5] = ["tableau-law candidates compared", "laws on different sides of 1e-8", "active-set rho in [-1e-7, 1e-7]", "tableau rho in [-1e-7, 1e-7]", "no rho under one of the laws"];
/// log10(|pivot| / min(M_vv, 1)) of the Case-1 pivots: bins <-12, -12..-9, -9..-8, -8..-7, -7..-6, -6..-5, -5..-4, -4..-3, -3..-2, >= -2; accepted, refused.
pub const PBINS: usize = 10;
pub const PLABELS: [&str; PBINS] = ["< -12", "-12 .. -9", "-9 .. -8", "-8 .. -7", "-7 .. -6", "-6 .. -5", "-5 .. -4", "-4 .. -3", "-3 .. -2", ">= -2"];
pub static PIVOT: [[AtomicU64; PBINS]; 2] = [[const { AtomicU64::new(0) }; PBINS], [const { AtomicU64::new(0) }; PBINS]];
/// Rows cut by `numerically_nonzero_rows` (all entries within 1e-8 of zero): norm in [1e-14, 1e-8] and the hyperplane can cut the parameter box,
/// the same and cannot cut it, norm below 1e-14, regions with at least one such row.
pub static DROPPED: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
pub const DROPPED_LABELS: [&str; 4] = ["dropped rows, norm 1e-14..1e-8, cut the box", "dropped rows, norm 1e-14..1e-8, do not cut the box", "dropped rows, norm < 1e-14", "builds with a cutting dropped row"];

thread_local! {
    static LAST_RSTAR: Cell<Option<f64>> = const { Cell::new(None) };
    static LAST_UNDECIDED_R: Cell<bool> = const { Cell::new(false) };
}

pub fn rbin(r: Option<f64>) -> usize {
    match r {
        None => 11,
        Some(r) if r > 1e-8 => 10,
        Some(r) if r > 1e-9 => 9,
        Some(r) if r > 1e-10 => 8,
        Some(r) if r > 1e-12 => 7,
        Some(r) if r >= 0.0 => 6,
        Some(r) if r >= -1e-10 => 5,
        Some(r) if r >= -1e-8 => 4,
        Some(r) if r >= -1e-7 => 3,
        Some(r) if r >= -1e-6 => 2,
        Some(r) if r >= -1e-4 => 1,
        Some(_) => 0,
    }
}

pub(super) fn count_rescued(r: Option<f64>) {
    RESCUED[rbin(r)].fetch_add(1, Relaxed);
}

/// Records r* of the rows (e, f) the builder just refused at the radius stage; read by `take_rstar`.
pub(super) fn set_rstar(e: &crate::linalg::Mat, f: &[f64]) {
    let (sol, _) = crate::utils::chebyshev_signed(e, f);
    LAST_RSTAR.with(|c| c.set(sol.map(|s| s.x[e.cols])));
    LAST_UNDECIDED_R.with(|c| c.set(false));
}

pub(super) fn clear_rstar() {
    LAST_RSTAR.with(|c| c.set(None));
}

pub(super) fn take_rstar() -> Option<f64> {
    LAST_RSTAR.with(|c| c.replace(None))
}

pub(super) fn count_rstar(kind: usize, r: Option<f64>) {
    RSTAR[kind][rbin(r)].fetch_add(1, Relaxed);
}

pub(super) fn count_sides(rho_tab: Option<f64>, rho_act: Option<f64>) {
    SIDES[0].fetch_add(1, Relaxed);
    match (rho_tab, rho_act) {
        (Some(a), Some(b)) => {
            if (a > 1e-8) != (b > 1e-8) {
                SIDES[1].fetch_add(1, Relaxed);
            }
            if b.abs() <= 1e-7 {
                SIDES[2].fetch_add(1, Relaxed);
            }
            if a.abs() <= 1e-7 {
                SIDES[3].fetch_add(1, Relaxed);
            }
        }
        _ => {
            SIDES[4].fetch_add(1, Relaxed);
        }
    }
}

pub(super) fn count_pivot(rel: f64, accepted: bool) {
    let l = if rel > 0.0 { rel.log10() } else { -99.0 };
    let b = if l < -12.0 { 0 } else if l < -9.0 { 1 } else if l < -8.0 { 2 } else if l < -7.0 { 3 } else if l < -6.0 { 4 } else if l < -5.0 { 5 } else if l < -4.0 { 6 } else if l < -3.0 { 7 } else if l < -2.0 { 8 } else { 9 };
    PIVOT[if accepted { 0 } else { 1 }][b].fetch_add(1, Relaxed);
}

/// Rows of E (before the normalisation) that `numerically_nonzero_rows` cut: classify by norm and by whether the hyperplane can cut the parameter box.
pub(super) fn count_dropped(e_all: &crate::linalg::Mat, f_all: &[f64], kept: &[usize], bbox: Option<(&Vec<f64>, &Vec<f64>)>) {
    let mut is_kept = vec![false; e_all.rows];
    for &k in kept {
        is_kept[k] = true;
    }
    let mut any = false;
    for r in 0..e_all.rows {
        if is_kept[r] {
            continue;
        }
        let row = e_all.row(r);
        let nrm = row.iter().map(|v| v * v).sum::<f64>().sqrt();
        if nrm < 1e-14 {
            DROPPED[2].fetch_add(1, Relaxed);
            continue;
        }
        // the largest value of (row / nrm) . theta over the box against f / nrm: the row cuts the box iff f / nrm is below it
        let cuts = match bbox {
            Some((lo, hi)) => {
                let mx: f64 = row.iter().zip(lo.iter().zip(hi.iter())).map(|(a, (l, h))| (a / nrm * l).max(a / nrm * h)).sum();
                f_all[r] / nrm < mx
            }
            None => true,
        };
        if cuts {
            DROPPED[0].fetch_add(1, Relaxed);
            any = true;
        } else {
            DROPPED[1].fetch_add(1, Relaxed);
        }
    }
    if any {
        DROPPED[3].fetch_add(1, Relaxed);
    }
}

/// The census as text lines.
pub fn census_report() -> Vec<String> {
    let mut out = vec![];
    for (k, name) in ["tableau law", "active-set law"].iter().enumerate() {
        out.push(format!("RSTAR candidates refused at the radius stage, first attempt under the {name}:"));
        for b in 0..RBINS {
            out.push(format!("  r* {:>16} : {}", RLABELS[b], RSTAR[k][b].load(Relaxed)));
        }
    }
    out.push("RESCUED r* under the tableau law of the candidates that the retry rescued:".to_string());
    for b in 0..RBINS {
        out.push(format!("  r* {:>16} : {}", RLABELS[b], RESCUED[b].load(Relaxed)));
    }
    for (i, l) in SIDE_LABELS.iter().enumerate() {
        out.push(format!("SIDES {l}: {}", SIDES[i].load(Relaxed)));
    }
    for (k, name) in ["accepted", "refused"].iter().enumerate() {
        out.push(format!("PIVOT log10(|pivot| / min(M_vv, 1)) of Case-1 pivots, {name}:"));
        for b in 0..PBINS {
            out.push(format!("  {:>11} : {}", PLABELS[b], PIVOT[k][b].load(Relaxed)));
        }
    }
    for (i, l) in DROPPED_LABELS.iter().enumerate() {
        out.push(format!("DROPPED {l}: {}", DROPPED[i].load(Relaxed)));
    }
    out
}

// ------------------------------------------------------------------------------------------------ pivot chain of rescued candidates

thread_local! {
    static PARENT: RefCell<Vec<usize>> = const { RefCell::new(vec![]) };
    static LAST_PIVOT: Cell<Option<f64>> = const { Cell::new(None) };
}

static CHAIN: Mutex<Option<HashMap<Vec<usize>, f64>>> = Mutex::new(None);
static RESCUE_ROWS: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub(super) fn set_parent(set: &[usize]) {
    PARENT.with(|p| *p.borrow_mut() = set.to_vec());
}

pub(super) fn note_pivot(rel: f64) {
    LAST_PIVOT.with(|c| c.set(Some(rel)));
}

pub(super) fn clear_pivot() {
    LAST_PIVOT.with(|c| c.set(None));
}

pub(super) fn own_pivot() -> Option<f64> {
    LAST_PIVOT.with(|c| c.get())
}

/// Smallest pivot ratio on the chain of lazy pivots behind the current parent (infinity if the parent has a fresh tableau).
pub(super) fn parent_chain() -> f64 {
    let p = PARENT.with(|p| p.borrow().clone());
    CHAIN.lock().unwrap().as_ref().and_then(|m| m.get(&p).copied()).unwrap_or(f64::INFINITY)
}

pub(super) fn set_chain(child: &[usize], v: f64) {
    CHAIN.lock().unwrap().get_or_insert_with(HashMap::new).insert(child.to_vec(), v);
}

pub(super) fn rescue_row(set: &[usize], source: &str, own: Option<f64>, chain: f64) {
    let line = format!("RESCUE {} law from {source}, own pivot ratio {}, smallest ratio on the chain of lazy pivots {}", fmt_set(set), own.map_or("none".to_string(), |v| format!("{v:.2e}")), if chain.is_finite() { format!("{chain:.2e}") } else { "none (fresh tableau)".to_string() });
    RESCUE_ROWS.lock().unwrap().push(line);
}

pub fn rescue_report() -> Vec<String> {
    RESCUE_ROWS.lock().unwrap().clone()
}
