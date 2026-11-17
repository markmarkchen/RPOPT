import sys, re
root = sys.argv[1]
p = root + '/ppopt_rs/src/algorithms/mplcp.rs'
s = open(p).read()
old = 'fn lex_lemke(p: &Plcp, th: &[f64]) -> Option<Vec<usize>> {\n'
assert s.count(old) == 1
new = '''pub static LEMKE_CNT: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];
fn lex_lemke(p: &Plcp, th: &[f64]) -> Option<Vec<usize>> {
    use std::sync::atomic::Ordering::Relaxed;
    let t = std::time::Instant::now();
    let r = lex_lemke_inner(p, th);
    LEMKE_CNT[0].fetch_add(t.elapsed().as_nanos() as u64, Relaxed);
    LEMKE_CNT[1].fetch_add(1, Relaxed);
    if r.is_some() {
        LEMKE_CNT[2].fetch_add(1, Relaxed);
    }
    r
}

fn lex_lemke_inner(p: &Plcp, th: &[f64]) -> Option<Vec<usize>> {
'''
s = s.replace(old, new)
open(p, 'w').write(s)
ex = '''use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
fn main() {
    let f = std::env::args().nth(1).unwrap();
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&f)).unwrap());
    let t = std::time::Instant::now();
    let n = solve_mpqp(&p, MpqpAlgorithm::Mplcp).critical_regions.len();
    let ns = t.elapsed().as_nanos() as f64;
    let w = rpopt::algorithms::mplcp::walk_stats();
    let l = &rpopt::algorithms::mplcp::LEMKE_CNT;
    println!("regions {n} solve_s {:.2} lemke_calls {} lemke_some {} lemke_s {:.2} lemke_share {:.3} cycle_stop {} probe_failed {}", ns / 1e9, l[1].load(Relaxed), l[2].load(Relaxed), l[0].load(Relaxed) as f64 / 1e9, l[0].load(Relaxed) as f64 / ns, w[2], w[3]);
}
'''
open(root + '/ppopt_rs/examples/lemke_count.rs', 'w').write(ex)
