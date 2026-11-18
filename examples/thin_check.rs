//! Tasks #127 and #89 (feature `radius_split`): are candidate sets that mplcp misses or drops genuine regions, thin slivers or false positives?
//!
//!   thin_check a <problem.json> <outdir> [ref.rpsol]        (a) the C-only sets of the mix-ceiling measurement: one mplcp solve with the mix
//!                                                             instrumentation, every set that C calls nonempty, F did not emit and the final solution lacks
//!   thin_check b <problem.json> <variant> <outdir>          (b) the sets the facet-pair certificate drops: solve with FACET_PAIR=0, then with the default
//!                                                             (FACET_PAIR_FRAC from the environment), sets in the first and not the second; variants as in walk_scale
//!
//! Per set (original numbering of the program, equalities first): the builder's own rows (`region_rows`, filtered and normalised as in `gen_cr_from_kkt`),
//! signed Chebyshev radius, centre, LICQ (rank and singular values of the active rows), the QP at the centre, the regions of mplcp's solution (and of the
//! reference solution, if given) that contain the centre, and what the builder says. Output: <outdir>/<name>.jsonl, <outdir>/<name>.prog (exact doubles for
//! `bench/thin_exact.py`), a summary on stdout.
use rpopt::algorithms::{mplcp, solve_mpqp, MpqpAlgorithm};
use rpopt::bprof;
use rpopt::critical_region::CriticalRegion;
use rpopt::linalg::{dot, norm, Mat};
use rpopt::program::{ControlLaw, MpProgram};
use rpopt::solution::Solution;
use rpopt::solver::lp::lp_point;
use serde_json::json;
use std::collections::HashSet;
use std::io::Write;
use std::sync::Arc;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn sorted(v: &[usize]) -> Vec<usize> {
    let mut s = v.to_vec();
    s.sort_unstable();
    s.dedup();
    s
}

/// max t with A x + t <= b + F theta (inequality rows), equality rows exact (as in examples/extra_regions_sol.rs).
fn feasibility_margin(p: &MpProgram, th: &[f64]) -> Option<f64> {
    let (m, nx, nt) = (p.a.rows, p.num_x(), p.num_t());
    let mut a = Mat::zeros(m, nx + 1);
    let mut b = vec![0.0; m];
    for i in 0..m {
        a.row_mut(i)[..nx].copy_from_slice(p.a.row(i));
        let eq = p.equality_indices.contains(&i);
        a[(i, nx)] = if eq { 0.0 } else { 1.0 };
        b[i] = p.b[i] + (0..nt).map(|t| p.f[(i, t)] * th[t]).sum::<f64>();
    }
    let mut c = vec![0.0; nx + 1];
    c[nx] = -1.0;
    let mut cap = vec![0.0; nx + 1];
    cap[nx] = 1.0;
    a.push_row(&cap);
    b.push(1.0);
    lp_point(Some(&c), &a, &b, &p.equality_indices).map(|x| x[nx])
}

fn dump_prog(p: &MpProgram, path: &str) {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mat = |f: &mut std::io::BufWriter<std::fs::File>, name: &str, m: &Mat| {
        write!(f, "{name} {} {}", m.rows, m.cols).unwrap();
        for i in 0..m.rows {
            for v in m.row(i) {
                write!(f, " {:x}", v.to_bits()).unwrap();
            }
        }
        writeln!(f).unwrap();
    };
    let vecw = |f: &mut std::io::BufWriter<std::fs::File>, name: &str, v: &[f64]| {
        write!(f, "{name} {} 1", v.len()).unwrap();
        for x in v {
            write!(f, " {:x}", x.to_bits()).unwrap();
        }
        writeln!(f).unwrap();
    };
    mat(&mut f, "A", &p.a);
    vecw(&mut f, "b", &p.b);
    vecw(&mut f, "c", &p.c);
    mat(&mut f, "H", &p.h);
    mat(&mut f, "Q", p.q.as_ref().expect("QP"));
    mat(&mut f, "F", &p.f);
    mat(&mut f, "At", &p.a_t);
    vecw(&mut f, "bt", &p.b_t);
    writeln!(f, "eq {}", p.equality_indices.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" ")).unwrap();
}

struct Ctx<'a> {
    p: &'a MpProgram,
    sol: &'a [CriticalRegion],
    refsol: Option<&'a [CriticalRegion]>,
}

fn decade(v: f64) -> String {
    if v <= 0.0 {
        "0".into()
    } else {
        format!("1e{}", v.log10().floor() as i32)
    }
}

/// One set: all measurements, as a JSON object.
fn analyze(c: &Ctx, set_in: &[usize], centre_override: Option<Vec<f64>>) -> serde_json::Value {
    let p = c.p;
    let (nx, nt) = (p.num_x(), p.num_t());
    let neq = p.num_equality_constraints();
    // equalities first, then the rest sorted
    let mut aset: Vec<usize> = p.equality_indices.clone();
    aset.extend(sorted(set_in).into_iter().filter(|i| !p.equality_indices.contains(i)));
    let k = aset.len();
    // LICQ
    let mut am = nalgebra::DMatrix::<f64>::zeros(k, nx);
    for (r, &i) in aset.iter().enumerate() {
        for j in 0..nx {
            am[(r, j)] = p.a[(i, j)];
        }
    }
    let sv: Vec<f64> = am.svd(false, false).singular_values.iter().copied().collect();
    let smax = sv.iter().cloned().fold(0.0, f64::max);
    let smin = if k > nx { 0.0 } else { sv.iter().cloned().fold(f64::INFINITY, f64::min) };
    let rank = sv.iter().filter(|&&s| s > 1e-9 * smax.max(1e-300)).count();
    let law = p.optimal_control_law(&aset);
    let build = rpopt::mpqp_utils::gen_cr_from_active_set(p, &aset, true).map(|cr| rpopt::utils::chebyshev_ball(&cr.e, &cr.f, &[]).map_or(0.0, |s| s.x[nt]));
    let mut v = json!({
        "set": sorted(&aset), "k": k, "neq": neq, "licq_rank": rank, "licq_sigma_min": smin, "licq_sigma_max": smax,
        "law": law.is_some(), "builder_full_dim": build.is_some(), "builder_radius_full": build,
    });
    let (centre, rad, xl_law): (Vec<f64>, f64, Option<ControlLaw>) = if let Some(cen) = centre_override {
        // the centre of the exact LP (bench/thin_exact.py): the QP and the coverage are evaluated there
        v["centre_exact"] = json!(cen);
        (cen, f64::NAN, law)
    } else {
        let Some(law) = law else {
            // the Schur complement is singular: no law, no region by this route
            v["radius_signed"] = json!(null);
            return v;
        };
        let (e_all, f_all, _nl, _inactive) = p.region_rows(&aset, &law);
        let mut e = Mat::zeros(0, nt);
        let mut f: Vec<f64> = vec![];
        let mut zero_row_neg = false;
        for i in 0..e_all.rows {
            let r = e_all.row(i);
            if r.iter().all(|x| x.abs() <= 1e-8) {
                if f_all[i] < -1e-8 {
                    zero_row_neg = true;
                }
                continue;
            }
            let nr = norm(r);
            let row: Vec<f64> = r.iter().map(|x| x / nr).collect();
            e.push_row(&row);
            f.push(f_all[i] / nr);
        }
        v["zero_row_negative"] = json!(zero_row_neg);
        let (ball, st) = rpopt::utils::chebyshev_signed(&e, &f);
        v["lp_status"] = json!(format!("{st:?}"));
        let Some(ball) = ball else {
            v["radius_signed"] = json!(null);
            return v;
        };
        let rad = ball.x[nt];
        let centre: Vec<f64> = ball.x[..nt].to_vec();
        v["radius_signed"] = json!(rad);
        v["centre"] = json!(centre);
        if rad <= 1e-12 {
            return v;
        }
        (centre, rad, Some(law))
    };
    let _ = rad;
    // theta margin
    let pm = (0..p.a_t.rows).map(|i| p.b_t[i] - dot(p.a_t.row(i), &centre)).fold(f64::INFINITY, f64::min);
    v["theta_margin"] = json!(pm);
    v["x_margin"] = json!(feasibility_margin(p, &centre));
    // the QP at the centre
    let xl: Option<Vec<f64>> = xl_law.as_ref().map(|law| (0..nx).map(|r| dot(law.a_x.row(r), &centre) + law.b_x[r]).collect());
    match p.solve_theta(&centre) {
        None => v["qp"] = json!({"verdict": "none"}),
        Some(out) => {
            let qa = sorted(&out.active_set);
            let d = xl.as_ref().map_or(f64::INFINITY, |xl| xl.iter().zip(&out.sol).map(|(a, b)| (a - b).abs() / (1.0 + b.abs())).fold(0.0f64, f64::max));
            let same = qa == sorted(&aset);
            let verdict = if same || d <= 1e-6 { "agree" } else { "other" };
            v["qp"] = json!({"verdict": verdict, "active_set_equal": same, "xdiff": d, "qp_active_set": qa});
        }
    }
    // coverage
    let cov = |regs: &[CriticalRegion], tol: f64| -> Vec<Vec<usize>> { regs.iter().filter(|r| r.is_inside(&centre, tol)).map(|r| sorted(&r.active_set)).collect() };
    let strict = cov(c.sol, 0.0);
    let loose = cov(c.sol, 1e-9);
    v["covered_mplcp_strict"] = json!(strict.len());
    v["covered_mplcp_loose"] = json!(loose.len());
    if let Some(first) = loose.first() {
        v["covering_set"] = json!(first);
    }
    if let Some(rs) = c.refsol {
        let s = cov(rs, 0.0);
        let l = cov(rs, 1e-9);
        v["covered_ref_strict"] = json!(s.len());
        v["covered_ref_loose"] = json!(l.len());
        if let Some(first) = l.first() {
            v["ref_covering_set"] = json!(first);
        }
    }
    let _ = decade(rad);
    v
}

fn variant_program(p: MpProgram, variant: &str) -> MpProgram {
    let parts: Vec<&str> = variant.split(':').collect();
    let rebuilt = |p: &MpProgram, a: Mat, b: Vec<f64>, h: Mat, a_t: Mat, f: Mat, c_t: Vec<f64>, q_t: Mat| MpProgram::from_raw_parts(a, b, p.c.clone(), h, p.q.clone(), a_t, p.b_t.clone(), f, p.c_c, c_t, q_t, p.equality_indices.clone());
    let scaled = |m: &Mat, k: f64| {
        let mut m = m.clone();
        m.data.iter_mut().for_each(|v| *v *= k);
        m
    };
    match parts[0] {
        "base" => p,
        "row" => {
            let rows = p.a.rows;
            let i = if parts[1].contains('.') { (parts[1].parse::<f64>().unwrap() * rows as f64) as usize } else { parts[1].parse().unwrap() };
            let s: f64 = parts[2].parse().unwrap();
            let (mut a, mut b, mut f) = (p.a.clone(), p.b.clone(), p.f.clone());
            for j in 0..a.cols {
                a.data[i * a.cols + j] *= s;
            }
            for j in 0..f.cols {
                f.data[i * f.cols + j] *= s;
            }
            b[i] *= s;
            rebuilt(&p, a, b, p.h.clone(), p.a_t.clone(), f, p.c_t.clone(), p.q_t.clone())
        }
        "theta" => {
            let s: f64 = parts[1].parse().unwrap();
            let c_t = p.c_t.iter().map(|v| v / s).collect();
            rebuilt(&p, p.a.clone(), p.b.clone(), scaled(&p.h, 1.0 / s), scaled(&p.a_t, 1.0 / s), scaled(&p.f, 1.0 / s), c_t, scaled(&p.q_t, 1.0 / (s * s)))
        }
        v => panic!("variant {v}"),
    }
}

fn set_env_config() {
    if let Some(m) = std::env::var("FACET_PAIR").ok().and_then(|v| v.parse::<u8>().ok()) {
        mplcp::set_facet_pair(m);
    }
    if let Some(x) = std::env::var("FACET_PAIR_FRAC").ok().and_then(|v| v.parse::<f64>().ok()) {
        mplcp::set_facet_pair_frac(x);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    mplcp::layer1_env_init();
    let mode = args[1].as_str();
    if mode == "a" {
        panic!("mode a needs the mix instrumentation of the thin-check branch; not on this tree");
    } else if mode == "d" {
        // d: <problem.json> <algorithm A> <algorithm B> <outdir> <sets file> (task masses-thin-split): solve with A and with B; for every listed set that is the
        // active set of a region of A, the Chebyshev centre and radius of that region (its own rows), the QP at the centre (same active set, or the same x as the
        // region's law within 1e-6) and the number of regions of B that contain the centre (tolerance 1e-9 and 0). Sets that A does not return have n_regions_a 0.
        let (f, alg_a, alg_b, out) = (&args[2], &args[3], &args[4], &args[5]);
        let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
        let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(f)).unwrap());
        let sa = solve_mpqp(&p, MpqpAlgorithm::from_name(alg_a).expect("algorithm A"));
        let sb = solve_mpqp(&p, MpqpAlgorithm::from_name(alg_b).expect("algorithm B"));
        eprintln!("solved: {} regions (A), {} (B)", sa.critical_regions.len(), sb.critical_regions.len());
        let mut w = std::io::BufWriter::new(std::fs::File::create(format!("{out}/{name}.jsonl")).unwrap());
        for l in std::fs::read_to_string(&args[6]).unwrap().lines().filter(|l| !l.trim().is_empty()) {
            let set: Vec<usize> = sorted(&l.split(|c: char| !c.is_ascii_digit()).filter(|t| !t.is_empty()).map(|t| t.parse().unwrap()).collect::<Vec<usize>>());
            let mut v = json!({"problem": name, "set": set});
            let hits: Vec<&CriticalRegion> = sa.critical_regions.iter().filter(|r| sorted(&r.active_set) == set).collect();
            v["n_regions_a"] = json!(hits.len());
            if let Some(cr) = hits.first() {
                match cr.chebyshev() {
                    None => v["radius"] = json!(null),
                    Some((centre, rad)) => {
                        v["radius"] = json!(rad);
                        v["centre"] = json!(centre);
                        let cov = |regs: &[CriticalRegion], tol: f64| regs.iter().filter(|r| r.is_inside(&centre, tol)).count();
                        v["covered_b_loose"] = json!(cov(&sb.critical_regions, 1e-9));
                        v["covered_b_strict"] = json!(cov(&sb.critical_regions, 0.0));
                        match p.solve_theta(&centre) {
                            None => v["qp"] = json!({"verdict": "none"}),
                            Some(o) => {
                                let xr = cr.evaluate(&centre);
                                let nx = o.sol.len().min(xr.len());
                                let d = (0..nx).map(|i| (xr[i] - o.sol[i]).abs() / (1.0 + o.sol[i].abs())).fold(0.0f64, f64::max);
                                let same = sorted(&o.active_set) == set;
                                v["qp"] = json!({"verdict": if same || d <= 1e-6 { "agree" } else { "other" }, "active_set_equal": same, "xdiff": d, "qp_active_set": sorted(&o.active_set)});
                            }
                        }
                    }
                }
            }
            writeln!(w, "{v}").unwrap();
        }
        w.flush().unwrap();
    } else if mode == "c" {
        // c: <problem.json> <algorithm> <outdir> <sets file>: solve with the algorithm (stall gap from RPOPT_LPSTALL), analyse the listed sets
        // (one per line, numbers separated by spaces, original numbering) against that solution (task lp-stall)
        let (f, alg, out) = (&args[2], &args[3], &args[4]);
        if let Some(k) = std::env::var("RPOPT_LPSTALL").ok().and_then(|v| v.parse().ok()) {
            rpopt::solver::lp::set_stall_k(k);
        }
        let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
        let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(f)).unwrap());
        let s = solve_mpqp(&p, MpqpAlgorithm::from_name(alg).expect("algorithm"));
        eprintln!("solved: {} regions", s.critical_regions.len());
        dump_prog(&p, &format!("{out}/{name}.prog"));
        let ctx = Ctx { p: &p, sol: &s.critical_regions, refsol: None };
        let mut w = std::io::BufWriter::new(std::fs::File::create(format!("{out}/{name}.jsonl")).unwrap());
        for l in std::fs::read_to_string(&args[5]).unwrap().lines().filter(|l| !l.trim().is_empty()) {
            let set: Vec<usize> = l.split(|c: char| !c.is_ascii_digit()).filter(|t| !t.is_empty()).map(|t| t.parse().unwrap()).collect();
            let mut v = analyze(&ctx, &set, None);
            v["problem"] = json!(name);
            // optional <exact.jsonl> (argument 6, from bench/thin_exact.py): the same set again at the centre of the exact LP
            if let Some(path) = args.get(6) {
                for l in std::fs::read_to_string(path).unwrap_or_default().lines() {
                    let e: serde_json::Value = serde_json::from_str(l).unwrap();
                    let es: Vec<usize> = e["set"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
                    if sorted(&es) == sorted(&set) {
                        if let Some(c) = e["centre"].as_array() {
                            let cen: Vec<f64> = c.iter().map(|x| x.as_f64().unwrap()).collect();
                            v["at_exact_centre"] = analyze(&ctx, &set, Some(cen));
                        }
                    }
                }
            }
            writeln!(w, "{v}").unwrap();
        }
        w.flush().unwrap();
    } else {
        // b: <problem.json> <variant> <outdir>
        let f = &args[2];
        let variant = &args[3];
        let out = &args[4];
        let name = format!("{}.{}", std::path::Path::new(f).file_stem().unwrap().to_string_lossy(), variant.replace(':', "_"));
        let p0 = MpProgram::from_json_file(std::path::Path::new(f)).unwrap();
        let p = Arc::new(variant_program(p0, variant));
        // baseline: certificate off
        mplcp::set_facet_pair(0);
        let base = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
        eprintln!("baseline solved: {} regions", base.critical_regions.len());
        // default (or FACET_PAIR / FACET_PAIR_FRAC from the environment)
        mplcp::set_facet_pair(1);
        set_env_config();
        let new = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
        eprintln!("certificate-on solved: {} regions", new.critical_regions.len());
        let sb: HashSet<Vec<usize>> = base.critical_regions.iter().map(|r| sorted(&r.active_set)).collect();
        let sn: HashSet<Vec<usize>> = new.critical_regions.iter().map(|r| sorted(&r.active_set)).collect();
        let lost: Vec<Vec<usize>> = { let mut v: Vec<_> = sb.difference(&sn).cloned().collect(); v.sort(); v };
        let gained: Vec<Vec<usize>> = { let mut v: Vec<_> = sn.difference(&sb).cloned().collect(); v.sort(); v };
        dump_prog(&p, &format!("{out}/{name}.prog"));
        let ctx = Ctx { p: &p, sol: &new.critical_regions, refsol: Some(&base.critical_regions) };
        let mut w = std::io::BufWriter::new(std::fs::File::create(format!("{out}/{name}.jsonl")).unwrap());
        for (tag, list) in [("lost", &lost), ("gained", &gained)] {
            for s in list {
                eprintln!("analysing {tag} {s:?}");
                let mut v = analyze(&ctx, s, None);
                v["problem"] = json!(name);
                v["tag"] = json!(tag);
                // optional <exact.jsonl> (argument 5): the same set again at the centre of the exact LP
                if let Some(path) = args.get(5) {
                    for l in std::fs::read_to_string(path).unwrap_or_default().lines() {
                        let e: serde_json::Value = serde_json::from_str(l).unwrap();
                        let es: Vec<usize> = e["set"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
                        if &es == s {
                            if let Some(c) = e["centre"].as_array() {
                                let cen: Vec<f64> = c.iter().map(|x| x.as_f64().unwrap()).collect();
                                v["at_exact_centre"] = analyze(&ctx, s, Some(cen));
                            }
                        }
                    }
                }
                writeln!(w, "{v}").unwrap();
            }
        }
        w.flush().unwrap();
        println!("{}", json!({"problem": name, "frac": std::env::var("FACET_PAIR_FRAC").ok(), "regions_base": sb.len(), "regions_new": sn.len(), "lost": lost.len(), "gained": gained.len()}));
    }
}
