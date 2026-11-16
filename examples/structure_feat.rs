//! Structure features of one problem and of its mplcp partition (task "structure"), one cold serial mplcp solve with the `radius_split`
//! timers. Prints one JSON line. With `STRUCT_REGIONS=<file>` also writes one TSV row per region (search and build cost joined to the region).
//!   structure_feat <problem.json> [gram_sample]
#![recursion_limit = "1024"]
use rpopt::algorithms::{mplcp, solve_mpqp, MpqpAlgorithm};
use rpopt::linalg::Mat;
use rpopt::program::MpProgram;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn cond(m: &Mat) -> f64 {
    if m.rows == 0 {
        return f64::NAN;
    }
    let sv = m.to_nalgebra().svd(false, false).singular_values;
    let (mx, mn) = (sv.max(), sv.min());
    if mn <= 0.0 { f64::INFINITY } else { mx / mn }
}

fn quant(v: &mut Vec<f64>, q: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f64 * q).round() as usize]
}

fn fin(x: f64) -> serde_json::Value {
    if x.is_finite() { json!(x) } else if x.is_nan() { serde_json::Value::Null } else { json!(1e300) }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let f = &args[1];
    let gram_sample: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(400);
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(f)).unwrap());
    let t = Instant::now();
    let s = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let regs = &s.critical_regions;
    let nreg = regs.len();
    let (slog, blog) = mplcp::radius_split::take_logs();

    // ---- problem size
    let (nx, nt, m, neq, mt) = (p.num_x(), p.num_t(), p.a.rows, p.equality_indices.len(), p.a_t.rows);
    let qcond = p.q.as_ref().map(cond).unwrap_or(f64::NAN);

    // ---- twin and parallel rows of the constraint system A x <= b + F theta
    let mut twin_rows = vec![false; m];
    let mut par_rows = vec![false; m];
    {
        let rows: Vec<(Vec<f64>, Vec<f64>)> = (0..m)
            .map(|i| {
                let mut full: Vec<f64> = p.a.row(i).to_vec();
                full.extend(p.f.row(i).iter().map(|v| -v));
                full.push(-p.b[i]);
                let na = rpopt::linalg::norm(p.a.row(i)).max(1e-300);
                let nf = rpopt::linalg::norm(&full).max(1e-300);
                (p.a.row(i).iter().map(|v| v / na).collect(), full.iter().map(|v| v / nf).collect())
            })
            .collect();
        for i in 0..m {
            for j in (i + 1)..m {
                let ca = rpopt::linalg::dot(&rows[i].0, &rows[j].0);
                if ca.abs() > 1.0 - 1e-9 {
                    par_rows[i] = true;
                    par_rows[j] = true;
                    if rpopt::linalg::dot(&rows[i].1, &rows[j].1) > 1.0 - 1e-9 {
                        twin_rows[i] = true;
                        twin_rows[j] = true;
                    }
                }
            }
        }
    }
    let (bbox_min_w, bbox_max_w) = match p.theta_bbox() {
        Some((lo, hi)) => {
            let w: Vec<f64> = lo.iter().zip(hi).map(|(a, b)| b - a).collect();
            (w.iter().cloned().fold(f64::INFINITY, f64::min), w.iter().cloned().fold(0.0, f64::max))
        }
        None => (f64::NAN, f64::NAN),
    };

    // ---- search and build logs joined to regions by sorted active set
    let key = |a: &[usize]| {
        let mut v = a.to_vec();
        v.sort_unstable();
        v
    };
    let mut sidx: HashMap<Vec<usize>, usize> = HashMap::new();
    for (i, r) in slog.iter().enumerate() {
        sidx.insert(key(&r.aset), i);
    }
    let mut bidx: HashMap<Vec<usize>, usize> = HashMap::new();
    for (i, r) in blog.iter().enumerate() {
        if r.ok {
            bidx.insert(key(&r.aset), i);
        }
    }

    // ---- region statistics
    let (mut facets, mut aset_sz, mut rad, mut kept, mut lam, mut reg, mut omg) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
    let (mut nonsingle, mut weak_regions, mut weak_rows, mut norad) = (0usize, 0usize, 0usize, 0usize);
    let mut grams: Vec<f64> = vec![];
    let stride = (nreg / gram_sample.max(1)).max(1);
    let want_regions = std::env::var("STRUCT_REGIONS").ok();
    let mut tsv = String::new();
    if want_regions.is_some() {
        tsv.push_str("idx\taset\tfacets\tlam\treg\tomg\tnonsingle\tweak\tradius\tdepth\tsearch_ns\tcands\tfresh\tr1_ok_n\tr1_ref_n\twalk_n\tr1_ok_ns\tr1_ref_ns\twalk_ns\tr1_members\tbuild_ns\tretried\tretry_ns\tgram_cond\n");
    }
    for (i, r) in regs.iter().enumerate() {
        facets.push(r.e.rows as f64);
        aset_sz.push(r.active_set.len() as f64);
        lam.push(r.lambda_set.len() as f64);
        reg.push(r.regular_set.1.len() as f64);
        omg.push(r.omega_set.len() as f64);
        kept.push(r.e.rows as f64);
        match r.cheb_radius {
            Some(x) => rad.push(x),
            None => norad += 1,
        }
        let ns = r.facet_single.iter().filter(|b| !**b).count();
        nonsingle += ns;
        // multipliers that vanish identically on the region
        let mut w = 0;
        for k in 0..r.c.rows {
            let mx = r.c.row(k).iter().fold(r.d[k].abs(), |a, b| a.max(b.abs()));
            if mx < 1e-9 {
                w += 1;
            }
        }
        weak_rows += w;
        if w > 0 {
            weak_regions += 1;
        }
        let gram = if let Some(q) = p.q.as_ref() {
            if want_regions.is_some() || i % stride == 0 {
                let aa = p.a.select_rows(&r.active_set);
                match rpopt::linalg::Cholesky::new(q) {
                    Some(ch) => {
                        let qinv_at = ch.solve_mat(&aa.transpose());
                        let g = aa.matmul(&qinv_at);
                        cond(&g)
                    }
                    None => f64::NAN,
                }
            } else {
                f64::NAN
            }
        } else {
            f64::NAN
        };
        if gram.is_finite() && i % stride == 0 {
            grams.push(gram);
        }
        if want_regions.is_some() {
            let k = key(&r.active_set);
            let sr = sidx.get(&k).map(|&j| &slog[j]);
            let br = bidx.get(&k).map(|&j| &blog[j]);
            let a = sr.map(|x| x.acc).unwrap_or([0; 7]);
            tsv.push_str(&format!(
                "{i}\t{}\t{}\t{}\t{}\t{}\t{ns}\t{w}\t{:e}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:e}\n",
                r.active_set.len(), r.e.rows, r.lambda_set.len(), r.regular_set.1.len(), r.omega_set.len(),
                r.cheb_radius.unwrap_or(f64::NAN),
                sr.map(|x| x.depth).unwrap_or(0), sr.map(|x| x.ns).unwrap_or(0), sr.map(|x| x.cands).unwrap_or(0), sr.map(|x| x.fresh).unwrap_or(0),
                a[0], a[1], a[2], a[3], a[4], a[5], a[6],
                br.map(|x| x.ns).unwrap_or(0), br.map(|x| x.retried as u8).unwrap_or(0), br.map(|x| x.retry_ns).unwrap_or(0), gram
            ));
        }
    }
    if let Some(path) = want_regions {
        std::fs::write(path, tsv).unwrap();
    }
    let share = |th: f64| rad.iter().filter(|&&x| x < th).count() as f64 / rad.len().max(1) as f64;
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let mx = |v: &[f64]| v.iter().cloned().fold(0.0, f64::max);
    let mut radq = rad.clone();
    let rad_med = quant(&mut radq, 0.5);
    let rad_p10 = quant(&mut radq, 0.1);
    let gram_med = quant(&mut grams.clone(), 0.5);
    let gram_max = grams.iter().cloned().fold(f64::NAN, f64::max);
    let gram_big = grams.iter().filter(|&&g| g > 1e8).count() as f64 / grams.len().max(1) as f64;
    let total_facets: f64 = facets.iter().sum();

    // ---- logs aggregated
    let depth_max = slog.iter().map(|r| r.depth).max().unwrap_or(0);
    let depth_mean = slog.iter().map(|r| r.depth as f64).sum::<f64>() / slog.len().max(1) as f64;
    let cands_mean = slog.iter().map(|r| r.cands as f64).sum::<f64>() / slog.len().max(1) as f64;
    let fresh_mean = slog.iter().map(|r| r.fresh as f64).sum::<f64>() / slog.len().max(1) as f64;
    let (mut r1ok, mut r1ref, mut walk, mut members) = (0u64, 0u64, 0u64, 0u64);
    for r in &slog {
        r1ok += r.acc[0];
        r1ref += r.acc[1];
        walk += r.acc[2];
        members += r.acc[6];
    }
    let (n, ns, tab) = mplcp::radius_split::get();
    let (bn, bns, br, _brn, _cn, _cns) = mplcp::radius_split::get_builds();
    let (wn, wns) = mplcp::radius_split::get_walk();
    let nb_all: u64 = bn[0].iter().chain(bn[1].iter()).sum();
    let ns_build: u64 = bns[0].iter().chain(bns[1].iter()).sum();
    // failed builds: codes other than 0 and 1
    let (mut nfail, mut nsfail) = (0u64, 0u64);
    for r in 0..2 {
        for c in 2..bn[r].len() {
            nfail += bn[r][c];
            nsfail += bns[r][c];
        }
    }
    let nretry: u64 = br[0].iter().chain(br[1].iter()).sum();
    let nsearch: u64 = n[0].iter().sum();
    let ns_search: u64 = ns[0].iter().sum();
    let u = mplcp::undecided_sets();
    let (creg, cfb, ceng, coff) = mplcp::box_chain_stats();
    let ws = mplcp::walk_stats();
    let out = json!({
        "problem": std::path::Path::new(f).file_stem().unwrap().to_string_lossy(),
        "solve_ms": ms, "regions": nreg,
        "nx": nx, "nt": nt, "m": m, "neq": neq, "mt": mt, "q_cond": fin(qcond),
        "twin_rows": twin_rows.iter().filter(|b| **b).count(), "parallel_rows": par_rows.iter().filter(|b| **b).count(),
        "theta_w_min": fin(bbox_min_w), "theta_w_max": fin(bbox_max_w),
        "facets_mean": mean(&facets), "facets_max": mx(&facets), "aset_mean": mean(&aset_sz), "aset_max": mx(&aset_sz),
        "lam_mean": mean(&lam), "reg_mean": mean(&reg), "omg_mean": mean(&omg),
        "rows_total": m + mt, "rows_kept_share": mean(&kept) / (m + mt) as f64,
        "nonsingle_share": nonsingle as f64 / total_facets.max(1.0),
        "weak_region_share": weak_regions as f64 / nreg.max(1) as f64, "weak_rows_mean": weak_rows as f64 / nreg.max(1) as f64,
        "rad_lt1e8": share(1e-8), "rad_lt1e6": share(1e-6), "rad_lt1e4": share(1e-4), "rad_med": fin(rad_med), "rad_p10": fin(rad_p10), "rad_none": norad,
        "gram_med": fin(gram_med), "gram_max": fin(gram_max), "gram_gt1e8": fin(gram_big), "gram_n": grams.len(),
        "depth_max": depth_max, "depth_mean": depth_mean, "cands_mean": cands_mean, "fresh_mean": fresh_mean,
        "case2_n": r1ok + r1ref, "r1_ok": r1ok, "r1_ref": r1ref, "walks": walk, "r1_members": members,
        "case2_share": (r1ok + r1ref) as f64 / total_facets.max(1.0),
        "r1_share_of_case2": r1ok as f64 / ((r1ok + r1ref) as f64).max(1.0),
        "members_per_r1": members as f64 / (r1ok as f64).max(1.0),
        "builds_all": nb_all, "builds_fail": nfail, "builds_singular": bn[0][3] + bn[1][3], "builds_thin": bn[0][4] + bn[1][4], "builds_empty": bn[0][2] + bn[1][2],
        "builds_undecided": bn[0][5] + bn[1][5], "builds_retried_ns": nretry,
        "search_n": nsearch, "search_ms": ns_search as f64 / 1e6, "build_ms": ns_build as f64 / 1e6, "fail_build_ms": nsfail as f64 / 1e6,
        "tab_ms": tab as f64 / 1e6, "r1_ok_ms": wns[0] as f64 / 1e6, "r1_ref_ms": wns[1] as f64 / 1e6, "walk_ms": wns[2] as f64 / 1e6,
        "wn": wn, "undecided": [u.0, u.1, u.2, u.3], "box_regions": creg, "box_fallbacks": cfb, "box_engine": ceng, "box_off": coff,
        "resolve_fallbacks": mplcp::resolve_fallbacks(), "walk_stats": ws.to_vec(), "gap_band_entries": ws[11],
    });
    println!("{out}");
}
