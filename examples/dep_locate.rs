//! Point-location check of the removal of implied rows (task #123, review F4): solve a problem with mplcp as loaded and with `remove_implied_rows`,
//! take interior points of the original regions (Chebyshev centre and 2 nt points at half the radius on the axes) and locate them in the reduced solution.
//! Reports: points not found in any reduced region, original regions whose points fall in more than one reduced region, points whose x* differs
//! (1e-6 relative) between the two laws, and how many original regions share a reduced region.
//!
//!   dep_locate <problem.json> <max regions sampled> [algorithm, default mplcp]
//! The original solve is the program built with `Presolve::off()`, the reduced one the default (presolve on); both report labels of the program before the removal.
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use rpopt::{Presolve, Tolerances};
use std::collections::HashMap;
use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = std::path::Path::new(&args[1]);
    let maxn: usize = args[2].parse().unwrap();
    let alg = args.get(3).map_or(MpqpAlgorithm::Mplcp, |a| MpqpAlgorithm::from_name(a).unwrap_or_else(|| panic!("unknown algorithm {a}")));
    let orig = Arc::new(MpProgram::from_json_file_pre(path, true, Tolerances::default(), Presolve::off()).unwrap());
    let red = Arc::new(MpProgram::from_json_file(path).unwrap());
    let rem = red.removal().expect("presolve on");
    println!("algorithm {} removed {:?} undecided {} uncertified {} guarded {}", alg.name(), rem.removed.iter().map(|r| r.k).collect::<Vec<_>>(), rem.undecided, rem.uncertified, rem.guarded.len());
    let so = solve_mpqp(&orig, alg);
    let sr = solve_mpqp(&red, alg);
    println!("regions original {} reduced {}", so.critical_regions.len(), sr.critical_regions.len());
    let n = so.critical_regions.len();
    let stride = (n / maxn).max(1);
    let mut missing = 0usize;
    let mut split = 0usize;
    let mut xdiff = 0usize;
    let mut thin = 0usize;
    let mut sampled = 0usize;
    let mut points = 0usize;
    let mut hits: HashMap<usize, usize> = HashMap::new();
    for (ri, r) in so.critical_regions.iter().enumerate().step_by(stride) {
        let Some((c, rad)) = r.chebyshev() else { continue };
        if rad < 1e-7 {
            thin += 1;
            continue;
        }
        sampled += 1;
        let mut pts = vec![c.clone()];
        for k in 0..c.len() {
            for s in [-0.5, 0.5] {
                let mut q = c.clone();
                q[k] += s * rad;
                if r.is_inside(&q, 0.0) {
                    pts.push(q);
                }
            }
        }
        let mut found: Vec<usize> = vec![];
        for q in &pts {
            points += 1;
            match sr.critical_regions.iter().position(|g| g.is_inside(q, 1e-9)) {
                None => missing += 1,
                Some(g) => {
                    found.push(g);
                    let xo = r.evaluate(q);
                    let xr = sr.critical_regions[g].evaluate(q);
                    if xo.iter().zip(&xr).any(|(a, b)| (a - b).abs() > 1e-6 * (1.0 + a.abs())) {
                        xdiff += 1;
                    }
                }
            }
        }
        found.sort();
        found.dedup();
        if found.len() > 1 {
            split += 1;
            if split <= 5 {
                println!("original region {ri} {:?} lies in reduced regions {:?}", r.active_set, found.iter().map(|&g| sr.critical_regions[g].active_set.clone()).collect::<Vec<_>>());
            }
        }
        if let Some(&g) = found.first() {
            *hits.entry(g).or_insert(0) += 1;
        }
    }
    let shared = hits.values().filter(|&&v| v > 1).count();
    println!("sampled {sampled} original regions (stride {stride}, {thin} thin skipped), {points} points: not found {missing}, original regions split over several reduced regions {split}, x* differs {xdiff}, reduced regions holding more than one sampled original region {shared}");
}
