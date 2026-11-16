//! One cold mplcp solve: wall time, regions, `resolve_fallbacks()`, `undecided_sets()`, and with `--features radius_split` the
//! neighbour-search / region-build / tableau-resolve time split by region radius (below 1e-6 and above).
//!   profile_split <problem.json>
//! Prints one JSON line. Built without the feature it is the plain release solve time.
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;
use std::time::Instant;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let f = std::env::args().nth(1).unwrap();
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&f)).unwrap());
    let t = Instant::now();
    let s = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let u = rpopt::algorithms::mplcp::undecided_sets();
    #[allow(unused_mut)]
    let mut out = format!(
        "{{\"solve_ms\":{ms:.1},\"regions\":{},\"resolve_fallbacks\":{},\"undecided\":[{},{},{},{}]",
        s.critical_regions.len(),
        rpopt::algorithms::mplcp::resolve_fallbacks(),
        u.0,
        u.1,
        u.2,
        u.3
    );
    #[cfg(feature = "radius_split")]
    {
        let (n, ns, tab) = rpopt::algorithms::mplcp::radius_split::get();
        out += &format!(
            ",\"search_n\":{:?},\"search_ms\":[{:.1},{:.1},{:.1}],\"build_n\":{:?},\"build_ms\":[{:.1},{:.1},{:.1}],\"tab_ms\":{:.1}",
            n[0], ns[0][0] as f64 / 1e6, ns[0][1] as f64 / 1e6, ns[0][2] as f64 / 1e6,
            n[1], ns[1][0] as f64 / 1e6, ns[1][1] as f64 / 1e6, ns[1][2] as f64 / 1e6, tab as f64 / 1e6
        );
        let (bn, bns, br, brn, cn, cns) = rpopt::algorithms::mplcp::radius_split::get_builds();
        let ms = |v: &[u64]| v.iter().map(|x| format!("{:.1}", *x as f64 / 1e6)).collect::<Vec<_>>().join(",");
        out += &format!(
            ",\"b_n\":[{:?},{:?}],\"b_ms\":[[{}],[{}]],\"b_retry_ms\":[[{}],[{}]],\"b_retry_n\":[{:?},{:?}],\"cls_n\":{:?},\"cls_ms\":[{}]",
            bn[0], bn[1], ms(&bns[0]), ms(&bns[1]), ms(&br[0]), ms(&br[1]), brn[0], brn[1], cn, ms(&cns)
        );
        let (creg, cfb, ceng, coff) = rpopt::algorithms::mplcp::box_chain_stats();
        out += &format!(",\"box_regions\":{creg},\"box_fallbacks\":{cfb},\"box_engine\":{ceng},\"box_off\":{coff}");
        let (wn, wns) = rpopt::algorithms::mplcp::radius_split::get_walk();
        out += &format!(",\"walk_n\":{:?},\"walk_ms\":[{}]", wn, ms(&wns));
        let w = rpopt::algorithms::mplcp::walk_stats();
        out += &format!(",\"walk_stats\":\"{w:?}\"");
    }
    out += "}";
    println!("{out}");
}
