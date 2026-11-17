//! Scaling-invariance gate: solves a processed program after a change of units that must not change the sorted active sets, and
//! compares with the stored base solve.
//!
//!   scale_variants <problem.json> base <base_out>
//!   scale_variants <problem.json> <variant> <diff_out> <base_out>   (variant `same`: the unscaled problem, to compare two builds)
//!
//! Variants (each leaves the partition unchanged as a set of active sets):
//!   `obj:<s>`      objective (Q, c, H, and the theta-only terms) times s
//!   `row:<f>:<s>`  one constraint row (A_i, b_i, F_i) times s; 0 < f < 1 picks row floor(f * rows)
//!   `allrows:<s>`  every row (A, b, F) times s
//!   `budget1`      the unscaled problem with a walk budget of 1 pivot
//!   `xs:<s>`       x = s x' (A columns, Q, c, H rescaled consistently)
//!   `theta:<s>`    theta' = s theta (F, H, A_t, c_t, Q_t rescaled; the regions are in theta')
//! `SV_DUMP=1` makes any variant write its own solve like `base`; `RPOPT_TOL=<group.abs=x,group.rel=x,...>` sets the tolerance groups (`rpopt::Tolerances`; `relative` = task #129's TOL_SCALE=1).
//! `base` writes one line `set<TAB>centre` per region. A variant writes `LOST`/`GAINED` lines with the QP verdict at the region
//! centre (taken in base theta units) and prints one `RESULT` line with the counters of `walk_scale`.
use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use rpopt::linalg::Mat;
use rpopt::program::MpProgram;
use std::collections::BTreeMap;
use std::sync::Arc;

#[path = "support/tol_env.rs"]
mod tol_env;

fn scaled(m: &Mat, k: f64) -> Mat {
    let mut m = m.clone();
    m.data.iter_mut().for_each(|v| *v *= k);
    m
}

fn parse_set(s: &str) -> Vec<usize> {
    s.trim_matches(|c| c == '[' || c == ']').split(',').filter(|t| !t.trim().is_empty()).map(|t| t.trim().parse().unwrap()).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    rpopt::algorithms::mplcp::layer1_env_init();
    if let Some(m) = std::env::var("RPOPT_A2").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::algorithms::mplcp::set_prov_a2(m);
    }
    let tol = tol_env::from_env();
    let p = MpProgram::from_json_file_tol(std::path::Path::new(&args[1]), true, tol).unwrap();
    let variant = args[2].as_str();
    let parts: Vec<&str> = variant.split(':').collect();
    let mut theta_div = 1.0; // theta' = s theta, so base theta = variant theta / s
    #[allow(clippy::too_many_arguments)]
    let mk = |a: Mat, b: Vec<f64>, c: Vec<f64>, h: Mat, q: Option<Mat>, a_t: Mat, f: Mat, c_c: f64, c_t: Vec<f64>, q_t: Mat| {
        MpProgram::from_raw_parts(a, b, c, h, q, a_t, p.b_t.clone(), f, c_c, c_t, q_t, p.equality_indices.clone())
    };
    let sv = |v: &[f64], k: f64| v.iter().map(|x| x * k).collect::<Vec<f64>>();
    let q = match parts[0] {
        "budget1" => {
            // a walk budget of 1 pivot (as walk_scale): the variant that the facet-pair gate lists with the scaled ones
            rpopt::algorithms::mplcp::set_walk_budget(1);
            mk(p.a.clone(), p.b.clone(), p.c.clone(), p.h.clone(), p.q.clone(), p.a_t.clone(), p.f.clone(), p.c_c, p.c_t.clone(), p.q_t.clone())
        }
        "base" | "same" => mk(p.a.clone(), p.b.clone(), p.c.clone(), p.h.clone(), p.q.clone(), p.a_t.clone(), p.f.clone(), p.c_c, p.c_t.clone(), p.q_t.clone()),
        "obj" => {
            let s: f64 = parts[1].parse().unwrap();
            mk(p.a.clone(), p.b.clone(), sv(&p.c, s), scaled(&p.h, s), p.q.as_ref().map(|q| scaled(q, s)), p.a_t.clone(), p.f.clone(), p.c_c * s, sv(&p.c_t, s), scaled(&p.q_t, s))
        }
        "row" => {
            let rows = p.a.rows;
            let i = (parts[1].parse::<f64>().unwrap() * rows as f64) as usize;
            let s: f64 = parts[2].parse().unwrap();
            let (mut a, mut b, mut f) = (p.a.clone(), p.b.clone(), p.f.clone());
            for j in 0..a.cols {
                a.data[i * a.cols + j] *= s;
            }
            for j in 0..f.cols {
                f.data[i * f.cols + j] *= s;
            }
            b[i] *= s;
            println!("row {i} of {rows} scaled by {s:e}");
            mk(a, b, p.c.clone(), p.h.clone(), p.q.clone(), p.a_t.clone(), f, p.c_c, p.c_t.clone(), p.q_t.clone())
        }
        "allrows" => {
            let s: f64 = parts[1].parse().unwrap();
            mk(scaled(&p.a, s), sv(&p.b, s), p.c.clone(), p.h.clone(), p.q.clone(), p.a_t.clone(), scaled(&p.f, s), p.c_c, p.c_t.clone(), p.q_t.clone())
        }
        "xs" => {
            let s: f64 = parts[1].parse().unwrap();
            mk(scaled(&p.a, s), p.b.clone(), sv(&p.c, s), scaled(&p.h, s), p.q.as_ref().map(|q| scaled(q, s * s)), p.a_t.clone(), p.f.clone(), p.c_c, p.c_t.clone(), p.q_t.clone())
        }
        "theta" => {
            let s: f64 = parts[1].parse().unwrap();
            theta_div = s;
            mk(p.a.clone(), p.b.clone(), p.c.clone(), scaled(&p.h, 1.0 / s), p.q.clone(), scaled(&p.a_t, 1.0 / s), scaled(&p.f, 1.0 / s), p.c_c, sv(&p.c_t, 1.0 / s), scaled(&p.q_t, 1.0 / (s * s)))
        }
        v => panic!("variant {v}"),
    };
    let qa = Arc::new(q);
    let t0 = std::time::Instant::now();
    let sol = solve_mpqp_with(&qa, MpqpAlgorithm::Mplcp, &SolveOptions { tolerances: Some(tol), ..Default::default() });
    let dt = t0.elapsed().as_secs_f64();
    // SV_DUMP=1: a variant solve is written like a base solve (sets and centres in base theta units), so that a solve with other tolerances (`RPOPT_TOL`) can be compared with it
    let dump = std::env::var("SV_DUMP").map_or(false, |v| v == "1");
    let is_base = variant == "base" || dump;
    let mut crs: Vec<(Vec<usize>, &rpopt::critical_region::CriticalRegion)> = sol
        .critical_regions
        .iter()
        .map(|r| {
            let mut a = r.active_set.clone();
            a.sort_unstable();
            a.dedup();
            (a, r)
        })
        .collect();
    crs.sort_by(|x, y| x.0.cmp(&y.0));
    let nsets = crs.len();
    let name = std::path::Path::new(&args[1]).file_stem().unwrap().to_string_lossy().to_string();
    let ps = rpopt::algorithms::mplcp::prov_stats();
    let ws = rpopt::algorithms::mplcp::walk_stats();
    let wsstr = format!(
        "empty_exit {} budget {} cycle {} probe_fail {} probe_capped {} facet_lp_fail {} lemke_none {} tab_refused {} lex_infeas {} tab_refuse {} tab_rescued {} gap_entry {} band_probe {} vanish_gap {} cycle_carried {} lp_none {} lexcmp_diff {} resolve_fallbacks {} prov_known {} prov_probe {} prov_new {}",
        ws[0], ws[1], ws[2], ws[3], ws[4], ws[5], ws[6], ws[7], ws[8], ws[9], ws[10], ws[11], ws[12], ws[13], ws[14], ws[15], ws[16], rpopt::algorithms::mplcp::resolve_fallbacks(), ws[17], ws[18], ws[19]
    );
    if is_base {
        let mut out = String::new();
        for (a, r) in &crs {
            let cs = r.chebyshev().map(|(c, _)| c.iter().map(|x| format!("{:.17e}", x / theta_div)).collect::<Vec<_>>().join(",")).unwrap_or_default();
            out.push_str(&format!("{a:?}\t{cs}\n"));
        }
        std::fs::write(&args[3], out).unwrap();
        println!("PROV probe_ns {} basis_ok {} basis_none {} cands {}", ps[0], ps[1], ps[2], ps[3]);
        println!("RESULT {name} base regions {nsets} solve_s {dt:.2} {wsstr}");
        return;
    }
    let mut regs: BTreeMap<Vec<usize>, Option<Vec<f64>>> = BTreeMap::new();
    for (a, r) in &crs {
        let c = r.chebyshev().map(|(c, _)| c.iter().map(|x| x / theta_div).collect::<Vec<f64>>());
        regs.insert(a.clone(), c);
    }
    let base_txt = std::fs::read_to_string(&args[4]).unwrap();
    let mut base: BTreeMap<Vec<usize>, Option<Vec<f64>>> = BTreeMap::new();
    for l in base_txt.lines() {
        let mut it = l.split('\t');
        let s = parse_set(it.next().unwrap());
        let c = it.next().unwrap_or("");
        base.insert(s, if c.is_empty() { None } else { Some(c.split(',').map(|x| x.parse().unwrap()).collect()) });
    }
    let verdict = |set: &Vec<usize>, c: &Option<Vec<f64>>| -> String {
        match c {
            None => "no_centre".into(),
            Some(c) => match p.active_set_at(c) {
                None => "qp_none".into(),
                Some(mut a) => {
                    a.sort_unstable();
                    a.dedup();
                    if &a == set {
                        "qp_equal".into()
                    } else {
                        format!("qp_other{a:?}")
                    }
                }
            },
        }
    };
    let (mut lost, mut gained, mut out) = (0, 0, String::new());
    let (mut l_gen, mut g_gen) = (0, 0);
    for (s, c) in &base {
        if !regs.contains_key(s) {
            lost += 1;
            let v = verdict(s, c);
            if v == "qp_equal" {
                l_gen += 1;
            }
            out.push_str(&format!("LOST {s:?} {v}\n"));
        }
    }
    for (s, c) in &regs {
        if !base.contains_key(s) {
            gained += 1;
            let v = verdict(s, c);
            if v == "qp_equal" {
                g_gen += 1;
            }
            out.push_str(&format!("GAINED {s:?} {v}\n"));
        }
    }
    std::fs::write(&args[3], out).unwrap();
    println!("PROV probe_ns {} basis_ok {} basis_none {} cands {}", ps[0], ps[1], ps[2], ps[3]);
    println!("RESULT {name} {variant} base {} sets {} lost {lost} gained {gained} lost_qp_genuine {l_gen} gained_qp_genuine {g_gen} solve_s {dt:.2} {wsstr}", base.len(), nsets);
}
