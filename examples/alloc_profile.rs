//! Allocation profile of one solve (feature `alloc_count`, off by default): calls and bytes of the global allocator, peak live bytes, peak RSS.
//!
//!   alloc_profile <algorithm> <problem.json>
//! The counting allocator wraps the system allocator of this example only; the library and the default build are unchanged. One warm-up solve, then
//! one counted solve. Prints one JSON line.
use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[path = "support/tol_env.rs"]
mod tol_env;

static NA: AtomicU64 = AtomicU64::new(0); // alloc and alloc_zeroed calls
static NR: AtomicU64 = AtomicU64::new(0); // realloc calls
static NF: AtomicU64 = AtomicU64::new(0); // dealloc calls
static BY: AtomicU64 = AtomicU64::new(0); // bytes requested: alloc sizes plus the new size of every realloc
static LIVE: AtomicU64 = AtomicU64::new(0);
static PEAK: AtomicU64 = AtomicU64::new(0);
static SZ: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)]; // allocs by size: <=64, <=512, <=4096, more

struct Counting;
#[inline(always)]
fn grow(n: u64) {
    let l = LIVE.fetch_add(n, Relaxed) + n;
    PEAK.fetch_max(l, Relaxed);
}
#[inline(always)]
fn shrink(n: u64) {
    LIVE.fetch_sub(n, Relaxed);
}
#[inline(always)]
fn size_class(n: usize) {
    let c = if n <= 64 { 0 } else if n <= 512 { 1 } else if n <= 4096 { 2 } else { 3 };
    SZ[c].fetch_add(1, Relaxed);
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        NA.fetch_add(1, Relaxed);
        BY.fetch_add(l.size() as u64, Relaxed);
        size_class(l.size());
        grow(l.size() as u64);
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        NA.fetch_add(1, Relaxed);
        BY.fetch_add(l.size() as u64, Relaxed);
        size_class(l.size());
        grow(l.size() as u64);
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        NF.fetch_add(1, Relaxed);
        shrink(l.size() as u64);
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        NR.fetch_add(1, Relaxed);
        BY.fetch_add(new as u64, Relaxed);
        if new >= l.size() {
            grow((new - l.size()) as u64);
        } else {
            shrink((l.size() - new) as u64);
        }
        unsafe { System.realloc(p, l, new) }
    }
}
#[global_allocator]
static A: Counting = Counting;

fn vm_kb(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1).and_then(|x| x.parse().ok())))
        .unwrap_or(0)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tol = tol_env::from_env();
    let opts = SolveOptions { tolerances: Some(tol), ..Default::default() };
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let f = &args[2];
    let p = Arc::new(tol_env::load(std::path::Path::new(f), tol));
    let n = solve_mpqp_with(&p, alg, &opts).critical_regions.len();
    let rss_before = vm_kb("VmHWM:");
    let live0 = LIVE.load(Relaxed);
    for a in [&NA, &NR, &NF, &BY, &SZ[0], &SZ[1], &SZ[2], &SZ[3]] {
        a.store(0, Relaxed);
    }
    PEAK.store(live0, Relaxed);
    let t = std::time::Instant::now();
    let res = solve_mpqp_with(&p, alg, &opts);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let held = LIVE.load(Relaxed).saturating_sub(live0);
    let (na, nr, nf, by) = (NA.load(Relaxed), NR.load(Relaxed), NF.load(Relaxed), BY.load(Relaxed));
    let peak = PEAK.load(Relaxed).saturating_sub(live0);
    let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
    println!(
        "{{\"problem\":\"{name}\",\"alg\":\"{}\",\"regions\":{n},\"allocs\":{na},\"reallocs\":{nr},\"frees\":{nf},\"bytes\":{by},\"peak_live_bytes\":{peak},\"result_bytes_held\":{held},\"le64\":{},\"le512\":{},\"le4096\":{},\"gt4096\":{},\"vmhwm_kb_before\":{rss_before},\"vmhwm_kb_after\":{},\"solve_ms_counting\":{ms:.3},\"regions_check\":{}}}",
        args[1],
        SZ[0].load(Relaxed),
        SZ[1].load(Relaxed),
        SZ[2].load(Relaxed),
        SZ[3].load(Relaxed),
        vm_kb("VmHWM:"),
        res.critical_regions.len()
    );
}
