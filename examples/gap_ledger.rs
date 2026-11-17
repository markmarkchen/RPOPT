//! Counters of one cold solve for the gap ledger (feature `radius_split`): everything `build_profile` prints, the mplcp getters
//! (walks, fallbacks, retries, box chain, tableau budget), and the structure of the output partition. Counts only; timing comes from `gap_pair`.
//!   gap_ledger <algorithm> <problem.json> [save.rpsol]
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::bprof;
use rpopt::program::MpProgram;
use std::sync::Arc;
use std::time::Instant;

#[path = "support/tol_env.rs"]
mod tol_env;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn arr(v: &[u64]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}
fn dbg<T: std::fmt::Debug>(v: T) -> String {
    format!("{v:?}").replace('(', "[").replace(')', "]")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let f = &args[2];
    let p = Arc::new(tol_env::load(std::path::Path::new(f), rpopt::Tolerances::default()));
    bprof::reset();
    rpopt::boxdiag::reset();
    let lp0 = rpopt::solver::lp::LP_CALLS.load();
    let t = Instant::now();
    let s = solve_mpqp(&p, alg);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let lps = rpopt::solver::lp::LP_CALLS.load() - lp0;
    let rows: Vec<usize> = s.critical_regions.iter().map(|c| c.e.rows).collect();
    let thin = s.critical_regions.iter().filter(|c| c.cheb_radius.map_or(false, |r| r < 1e-6)).count();
    let nofacet = rows.iter().filter(|&&r| r == 0).count();
    let mut out = format!(
        "{{\"problem\":\"{}\",\"alg\":\"{}\",\"solve_ms\":{ms:.3},\"regions\":{},\"lp_calls\":{lps},\"num_x\":{},\"num_t\":{},\"constraints\":{},\"facets_total\":{},\"facets_max\":{},\"facets_min\":{},\"thin_regions\":{thin},\"no_facet_regions\":{nofacet}",
        std::path::Path::new(f).file_stem().unwrap().to_string_lossy(),
        args[1],
        s.critical_regions.len(),
        p.num_x(),
        p.num_t(),
        p.a.rows,
        rows.iter().sum::<usize>(),
        rows.iter().max().unwrap_or(&0),
        rows.iter().min().unwrap_or(&0)
    );
    for o in 0..bprof::NOUT {
        let (n, ns, lp, ct, tot) = bprof::get(o);
        out += &format!(",\"o{o}\":{{\"n\":{n},\"total_ns\":{tot},\"ns\":[{}],\"lp\":[{}],\"ct\":[{}]}}", arr(&ns), arr(&lp), arr(&ct));
    }
    out += &format!(",\"x\":[{}],\"gl\":[{}]", arr(&bprof::xget()), arr(&bprof::glget()));
    let (sn, sns) = bprof::sget();
    out += &format!(",\"sc_n\":[{}],\"sc_ns\":[{}],\"ov_ns\":[{}]", arr(&sn), arr(&sns), arr(&bprof::ovget()));
    let r1: Vec<String> = bprof::r1get().iter().map(|r| format!("[{}]", arr(r))).collect();
    out += &format!(",\"r1\":[{}]", r1.join(","));
    if alg == MpqpAlgorithm::Mplcp {
        use rpopt::algorithms::mplcp as m;
        let (n, nsr, tab) = m::radius_split::get();
        out += &format!(",\"split_n\":{},\"split_ns\":{},\"tab_ns\":{tab}", dbg(n), dbg(nsr));
        let (bn, bns, br, brn, cn, cns) = m::radius_split::get_builds();
        out += &format!(",\"b_n\":{},\"b_ns\":{},\"b_retry_ns\":{},\"b_retry_n\":{},\"cls_n\":{},\"cls_ns\":{}", dbg(bn), dbg(bns), dbg(br), dbg(brn), dbg(cn), dbg(cns));
        let (wn, wns) = m::radius_split::get_walk();
        out += &format!(",\"walk_n\":{},\"walk_ns\":{}", dbg(wn), dbg(wns));
        out += &format!(",\"walk_stats\":{},\"resolve_fallbacks\":{},\"undecided\":{}", dbg(m::walk_stats()), m::resolve_fallbacks(), dbg(m::undecided_sets()));
        out += &format!(",\"box_chain\":{},\"box_detail\":{},\"cost\":{}", dbg(m::box_chain_stats()), dbg(m::box_chain_detail()), dbg(m::cost_counters()));
        out += &format!(",\"law_retries\":{},\"law_retry_ns\":{},\"memo\":{},\"release_refusals\":{}", dbg(m::law_retries()), m::law_retry_nanos(), dbg(m::memo_counts()), dbg(m::release_refusals()));
        out += &format!(",\"retry_outcomes\":{},\"index_first\":{},\"tab_stats\":{},\"search_stats\":{}", dbg(m::retry_outcomes()), dbg(m::index_first_stats()), dbg(m::tab_stats()), dbg(m::search_stats()));
        out += &format!(",\"margin\":{},\"cert_audit\":{}", dbg(m::margin_counts()), dbg(m::certificate_audit()));
    }
    out += "}";
    println!("{out}");
    if let Some(path) = args.get(3) {
        s.save(path, rpopt::solution_io::Format::Binary).unwrap();
    }
}
