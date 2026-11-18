//! Prints, per problem, the region count and a hash of every region's active set and facet rows
//! (E, f rounded to 1e-9), sorted by active set. Used to check that a change to region building
//! leaves the regions identical. RPOPT_HASH_SCALE=1e6 hashes the rows coarser; `sets` hashes only the sorted active sets.
//!
//!   region_hash <algorithm> <problem.json>...
use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use rpopt::program::MpProgram;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

#[path = "support/tol_env.rs"]
mod tol_env;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // feature dup_census: the gate runs with the redundancy counters on (the results must not change)
    #[cfg(feature = "dup_census")]
    rpopt::dupcensus::set_on(true);
    // RPOPT_GUARD_FRAC=<x>: fallback fraction at which the box chain's guard switches it off (default inf: never; 0.2 before the default change): bench/results/mplcp_masses_build.md
    if let Some(x) = std::env::var("RPOPT_GUARD_FRAC").ok().and_then(|v| v.parse::<f64>().ok()) {
        rpopt::algorithms::mplcp::set_guard_frac(x);
    }
    // RPOPT_LPSTALL=<k>: gap of the revised simplex's stall rule in iterations (default 1000, 0 = rule off; see solver::lp::set_stall_k)
    if let Some(k) = std::env::var("RPOPT_LPSTALL").ok().and_then(|v| v.parse().ok()) {
        rpopt::solver::lp::set_stall_k(k);
    }
    // RPOPT_CLIP_BUDGET=<units>: work budget of mplcp's vertex clip (default 2^18, u64::MAX = none)
    if let Some(b) = std::env::var("RPOPT_CLIP_BUDGET").ok().and_then(|v| v.parse().ok()) {
        rpopt::algorithms::mplcp::set_clip_budget(b);
    }
    // RPOPT_BOXCUT=<mode>: box cut of the mplcp LP-path builder (default 0 = off; see boxlp::set_box_cut)
    if let Some(m) = std::env::var("RPOPT_BOXCUT").ok().and_then(|v| v.parse().ok()) {
        rpopt::boxlp::set_box_cut(m);
    }
    // RPOPT_ENGCERT=<0|1|2>: bound of an engine-solved box objective (boxlp::set_engine_cert); RPOPT_LPDUAL=<0|1|2>: lp_core exit check (solver::lp::set_dual_check_mode)
    if let Some(m) = std::env::var("RPOPT_ENGCERT").ok().and_then(|v| v.parse().ok()) {
        rpopt::boxlp::set_engine_cert(m);
    }
    if let Some(m) = std::env::var("RPOPT_LPDUAL").ok().and_then(|v| v.parse().ok()) {
        rpopt::solver::lp::set_dual_check_mode(m);
    }
    // RPOPT_BOXCHAIN=0: no chained bounding-box LPs in the mplcp LP-path builder (the shared builder instead)
    if let Ok(v) = std::env::var("RPOPT_BOXCHAIN") {
        rpopt::algorithms::mplcp::set_box_chain(v != "0");
    }
    if let Ok(m) = std::env::var("RPOPT_CERT") {
        rpopt::algorithms::mplcp::set_certificate(m.parse().unwrap());
    }
    if let Ok(v) = std::env::var("MPLP_LEX_MODE") {
        rpopt::algorithms::mplp_lex::set_mode(v.parse().unwrap());
    }
    if let Some(v) = std::env::var("RPOPT_FIX_OFF").ok().and_then(|v| v.parse::<u32>().ok()) {
        rpopt::algorithms::mplcp::set_fix_off(v);
    }
    if let Some(v) = std::env::var("RPOPT_WALK_NOISE").ok().and_then(|v| v.parse::<f64>().ok()) {
        rpopt::algorithms::mplcp::set_walk_noise(v);
    }
    // RETRY_MASK=<bits>: law retries only for the classes whose bit is set (class order of `build::RETRY_CLASSES`)
    if let Some(m) = std::env::var("RETRY_MASK").ok().and_then(|v| v.parse::<u32>().ok()) {
        rpopt::algorithms::mplcp::set_retry_mask(m);
    }
    // RELEASE_SKIP=1: no release for a set whose retry ended undecided at the cold LP
    if std::env::var("RELEASE_SKIP").map_or(false, |v| v == "1") {
        rpopt::algorithms::mplcp::set_release_skip(true);
    }
    // task lp-cert2: RPOPT_FARKAS=0 the old Farkas acceptance; RPOPT_REVDUAL=0 no multiplier check at the revised path's optimal exit
    if let Some(m) = std::env::var("RPOPT_FARKAS").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::solver::lp::set_farkas_mode(m);
    }
    // task lp-cert2-fix: RPOPT_LEXRETRY=0|1|2 retry level of mplp_lex's undecided Chebyshev balls (default 0, see `BALL_RETRY`)
    if let Some(m) = std::env::var("RPOPT_LEXRETRY").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::algorithms::mplp_lex::set_ball_retry(m);
    }
    // task audit-lp: RPOPT_LEXA3=<mask> A3 switches of mplp_lex (default 8, 0 = ed5a1e9 behaviour, see `mplp_lex::A3`)
    if let Some(m) = std::env::var("RPOPT_LEXA3").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::algorithms::mplp_lex::set_a3(m);
    }
    if std::env::var("RPOPT_REVDUAL").map_or(false, |v| v == "0") {
        rpopt::solver::lp::set_rev_dual_check(false);
    }
    // KEEP_ROWS=0: an undecided row LP reads as "does not bind" (as on main)
    if std::env::var("KEEP_ROWS").map_or(false, |v| v == "0") {
        rpopt::solver::lp::set_keep_rows(false);
    }
    // MEMO=1: skip the retry of a set whose retry already ended with the cold LP undecided
    if let Ok(v) = std::env::var("MEMO") {
        rpopt::algorithms::mplcp::set_memo(v != "0");
    }
    // UNDECIDED_LIMIT=<k>: later arrivals of an undecided set allowed
    if let Some(k) = std::env::var("UNDECIDED_LIMIT").ok().and_then(|v| v.parse::<usize>().ok()) {
        rpopt::algorithms::mplcp::set_undecided_limit(k);
    }
    // MARGIN_TEST=0: no margin test on retried regions
    if std::env::var("MARGIN_TEST").map_or(false, |v| v == "0") {
        rpopt::algorithms::mplcp::set_margin_test(false);
    }
    // LAW_RETRY=0: the stacked mplcp builder without the law retry (first attempts only)
    if std::env::var("LAW_RETRY").map_or(false, |v| v == "0") {
        rpopt::algorithms::mplcp::set_law_retry(false);
    }
    // RPOPT_GUARD_SINGULAR_RELEASE=0: a Singular refusal after a tightness-guard refusal is final (task 113 off)
    if std::env::var("RPOPT_GUARD_SINGULAR_RELEASE").map_or(false, |v| v == "0") {
        rpopt::algorithms::mplcp::set_guard_singular_release(false);
    }
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    // RPOPT_INDEX_FIRST=0|1|2: index-first lookup off, on (default), audit
    if let Ok(m) = std::env::var("RPOPT_INDEX_FIRST") {
        rpopt::algorithms::mplcp::set_index_first(m.parse().unwrap());
    }
    // MPLCP_NO_RANK1=1: the Case-2 walk only (the oracle of the region-set gates)
    if std::env::var("MPLCP_NO_RANK1").is_ok() {
        rpopt::algorithms::mplcp::set_rank1(false);
    }
    // MPLCP_REFINE=0: no recomputation of gap-band multipliers (they go to the walk); on by default
    if let Ok(v) = std::env::var("MPLCP_REFINE") {
        rpopt::algorithms::mplcp::set_refine_multipliers(v != "0");
    }
    if let Ok(v) = std::env::var("MPLCP_PIVDD") {
        rpopt::algorithms::mplcp::set_pivot_dd(v != "0");
    }
    rpopt::algorithms::mplcp::layer1_env_init();
    // FACET_PAIR=<0|1|2|3>: facet-pair certificate of the region builder
    if let Some(m) = std::env::var("FACET_PAIR").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::algorithms::mplcp::set_facet_pair(m);
    }
    if let Some(x) = std::env::var("FACET_PAIR_FRAC").ok().and_then(|v| v.parse::<f64>().ok()) {
        rpopt::algorithms::mplcp::set_facet_pair_frac(x);
    }
    if let Ok(v) = std::env::var("MPLCP_RHO_WIDE") {
        rpopt::algorithms::mplcp::set_rho_wide(v != "0");
    }
    rpopt::algorithms::mplcp::set_rank1_relaxations(std::env::var("MPLCP_ZCOL").map_or(true, |v| v != "0"), std::env::var("MPLCP_BANDREAL").map_or(true, |v| v != "0"));
    rpopt::algorithms::mplcp::set_trigger_extension(std::env::var("MPLCP_TRIGEXT").map_or(false, |v| v == "1"));
    rpopt::algorithms::mplcp::set_gap_nonzero(std::env::var("MPLCP_GAPNZ").map_or(true, |v| v != "0"));
    rpopt::algorithms::mplcp::set_rho_check(std::env::var("MPLCP_RHOCHECK").map_or(true, |v| v != "0"));
    // MPLCP_NO_DEDUPE=1: solve with the duplicated constraints (no removal)
    if std::env::var("MPLCP_NO_DEDUPE").is_ok() {
        rpopt::algorithms::mplcp::set_dedupe(false);
    }
    // MPLCP_NO_DAQP=1: answer every sub-facet nonemptiness test with the LP
    if std::env::var("MPLCP_NO_DAQP").is_ok() {
        rpopt::algorithms::mplcp::set_daqp_tests(false);
    }
    // MPLCP_TAB_BUDGET=<bytes>: limit on live parent tableaux (default 256 MiB, 0 = none)
    if let Some(b) = std::env::var("MPLCP_TAB_BUDGET").ok().and_then(|v| v.parse().ok()) {
        rpopt::algorithms::mplcp::set_tab_budget(b);
    }
    // RPOPT_TOL=<group.abs=x,group.rel=x,...>: tolerance groups (default: today's constants), see examples/support/tol_env.rs
    let tol = tol_env::from_env();
    // RPOPT_HASH_SCALE: rounding scale of E and f (default 1e9)
    let scale: f64 = std::env::var("RPOPT_HASH_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1e9);
    for f in &args[2..] {
        let p = Arc::new(tol_env::load(std::path::Path::new(f), tol));
        // RPOPT_CANON=1: active sets are mapped to the lowest-index row of each group of duplicated constraints (so that the
        // solve with and without MPLCP_NO_DEDUPE compare); RPOPT_SETS_OUT=<file>: the sorted sets are also written there
        // The preprocessing merge of duplicate rows (ported from RPOPT) renumbers the processed rows. Under RPOPT_CANON the
        // sets are therefore mapped to the lowest-index twin of the program built without the merge (the indexing of trees
        // that lack the merge), by matching each processed row of the merged program to the first equal row.
        let rep = if std::env::var("RPOPT_CANON").is_ok() {
            let u = MpProgram::from_json_file_opts(std::path::Path::new(f), false).unwrap();
            let urep = rpopt::algorithms::mplcp::duplicate_rows(&u);
            let row = |q: &MpProgram, i: usize| -> Vec<f64> {
                let mut v = q.a.row(i).to_vec();
                v.extend_from_slice(q.f.row(i));
                v.push(q.b[i]);
                v
            };
            let close = |x: &[f64], y: &[f64]| x.iter().zip(y).all(|(a, b)| (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs())));
            let urows: Vec<Vec<f64>> = (0..u.a.rows).map(|i| row(&u, i)).collect();
            let map: Vec<usize> = (0..p.a.rows)
                .map(|k| {
                    let r = row(&p, k);
                    let j = urows.iter().position(|x| close(&r, x)).unwrap_or_else(|| panic!("{f}: processed row {k} has no match in the unmerged program"));
                    urep[j]
                })
                .collect();
            println!("{} rows_unmerged {} rows_merged {}", std::path::Path::new(f).file_stem().unwrap().to_string_lossy(), u.a.rows, p.a.rows);
            Some(map)
        } else {
            None
        };
        rpopt::boxlp::reset_gap_hist();
        rpopt::algorithms::mplcp::layer1_reset_counts();
        let t0 = std::time::Instant::now();
        let sol = solve_mpqp_with(&p, alg, &SolveOptions { tolerances: Some(tol), ..Default::default() });
        let dt = t0.elapsed().as_secs_f64();
        // RPOPT_BOX_STATS=1: the fallback statistics of the box chain
        if std::env::var("RPOPT_BOX_STATS").is_ok() {
            let (creg, cfb, ceng, coff) = rpopt::algorithms::mplcp::box_chain_stats();
            let (cinit, creb, coff_at, cno) = rpopt::algorithms::mplcp::box_chain_detail();
            let (gn, gmed, g9, g7) = rpopt::boxlp::gap_summary();
            eprintln!("box_chain regions {creg} fallbacks_incl_init {cfb} engine_lps {ceng} init_failures {cinit} rebuild_resolved {creb} switched_off {coff} at_region {coff_at} no_outer_box {cno} gap_objectives {gn} gap_median<={gmed:.0e} gap_above_1e-9 {g9:.4} gap_above_1e-7 {g7:.4}");
        }
        // MPLCP_ROWLP set: the per-row LP counters of the solve (row LPs, reduced LPs, rows given, rows of the full set, verify comparisons, differing verdicts decided / with an undecided side)
        if std::env::var("MPLCP_ROWLP").is_ok() {
            eprintln!("rowlp counts {:?}", rpopt::algorithms::mplcp::rowlp_counts());
            rpopt::algorithms::mplcp::rowlp_reset();
        }
        if std::env::var("MPLCP_SATFAST").is_ok() {
            eprintln!("satfast offered/elided/refused_own/refused_mult/refused_b/audit_checks {:?}", rpopt::algorithms::mplcp::satfast_stats());
        }
        if std::env::var("RPOPT_INDEX_FIRST").is_ok() {
            eprintln!("index_first facets_skipped/audit_checks/audit_violations/regions_skipped/regions_would_skip/path_differs {:?}", rpopt::algorithms::mplcp::index_first_stats());
        }
        // RPOPT_SAVE=<file>: the solution is also written as RPOPTSOL binary (streamed in chunks), loaded back and
        // compared bit for bit with the in-memory solution; RPOPT_JSON_OUT=<file> gets a one-line record of the run
        let mut saved: Option<(u64, bool)> = None;
        if let Ok(path) = std::env::var("RPOPT_SAVE") {
            let tmp = format!("{path}.part");
            let bytes = sol.save_streaming(&tmp).expect("save_streaming");
            // a solution over 1 GB in memory is not loaded a second time (that would double the peak); its file is instead
            // compared chunk by chunk with a fresh encoding (the decoder is covered by the round-trip tests on small solutions)
            let big = sol.memory_bytes() > 1_000_000_000;
            let ok = if big {
                sol.file_matches(&tmp).expect("file_matches")
            } else {
                let back = rpopt::solution::Solution::load(&tmp).expect("load back");
                sol.bit_identical(&back, true)
            };
            println!("saved {path} bytes {bytes} roundtrip_bit_identical {ok} check {}", if big { "chunk_compare" } else { "load_back" });
            assert!(ok, "round trip differs");
            std::fs::rename(&tmp, &path).unwrap();
            saved = Some((bytes, ok));
        }
        // the regions are consumed here, so that each one is freed as its record is made (the peak is then about the
        // solution, not the solution plus all records)
        let mut sol = sol;
        let regions = std::mem::take(&mut sol.critical_regions);
        // RPOPT_ROWS_OUT=<file>: every region as "active set ; rows (E | f) in full precision", sorted by active set (for comparing two builds' rows)
        let rows_out = std::env::var("RPOPT_ROWS_OUT").ok().map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap()));
        let mut rows_lines: Vec<(Vec<usize>, String)> = vec![];
        // label-free partition key (task #123): per region the law (A, b) and the sorted, normalised, deduplicated facet rows (E_k, f_k)/|E_k|, rounded to 1e-6
        let mut lfree: Vec<Vec<i64>> = vec![];
        let mut recs: Vec<(Vec<usize>, Vec<i64>)> = regions
            .into_iter()
            .map(|r| {
                let mut a: Vec<usize> = match &rep {
                    Some(rep) => r.active_set.iter().map(|&i| rep[i]).collect(),
                    None => r.active_set.clone(),
                };
                a.sort_unstable();
                a.dedup();
                if rows_out.is_some() {
                    let mut s = format!("{:?} ;", a);
                    for k in 0..r.e.rows {
                        s.push_str(" |");
                        for x in r.e.row(k) {
                            s.push_str(&format!(" {:e}", x));
                        }
                        s.push_str(&format!(" ; {:e}", r.f[k]));
                    }
                    rows_lines.push((a.clone(), s));
                }
                {
                    let q = |x: f64| (x * 1e6).round() as i64;
                    let mut key: Vec<i64> = r.a.data.iter().map(|&x| q(x)).chain(r.b.iter().map(|&x| q(x))).collect();
                    let mut fr: Vec<Vec<i64>> = (0..r.e.rows)
                        .map(|k| {
                            let nrm = r.e.row(k).iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-300);
                            r.e.row(k).iter().map(|&x| q(x / nrm)).chain(std::iter::once(q(r.f[k] / nrm))).collect()
                        })
                        .collect();
                    fr.sort();
                    fr.dedup();
                    key.push(fr.len() as i64);
                    key.extend(fr.into_iter().flatten());
                    lfree.push(key);
                }
                let mut v = vec![r.e.rows as i64];
                for k in 0..r.e.rows {
                    v.extend(r.e.row(k).iter().map(|x| (x * scale).round() as i64));
                    v.push((r.f[k] * scale).round() as i64);
                }
                (a, v)
            })
            .collect();
        recs.sort();
        lfree.sort();
        {
            let mut hl = std::collections::hash_map::DefaultHasher::new();
            lfree.hash(&mut hl);
            println!("{} LFREE regions {} hash {:016x}", std::path::Path::new(f).file_stem().unwrap().to_string_lossy(), lfree.len(), hl.finish());
        }
        if let Some(mut w) = rows_out {
            use std::io::Write;
            rows_lines.sort();
            for (_, s) in &rows_lines {
                writeln!(w, "{s}").unwrap();
            }
        }
        if std::env::var("MPLCP_L1_REPORT").is_ok() {
            print!("{}", rpopt::algorithms::mplcp::layer1_report());
        }
        if let Ok(path) = std::env::var("RPOPT_SETS_OUT") {
            let text: String = recs.iter().map(|r| format!("{:?}\n", r.0)).collect();
            std::fs::write(path, text).unwrap();
        }
        {
            let (na, no, smin) = rpopt::algorithms::mplcp::added_rows_split();
            println!("ADDEDSPLIT alpha_rows {na} other_rows {no} other_smallest_scaled_ratio {smin:.3e}");
            let (hr, hs) = rpopt::algorithms::mplcp::added_rows_hist();
            println!("ADDEDHIST raw {:?} scaled {:?} joint {:?}", hr, hs, rpopt::algorithms::mplcp::added_rows_joint());
        }
        {
            let (raw, ratio, cnt) = rpopt::algorithms::mplcp::added_rows_stats();
            println!("{} added_rows {cnt} smallest_raw {raw:.3e} smallest_ratio_to_row_max {ratio:.3e} walk_stats {:?}", std::path::Path::new(f).file_stem().unwrap().to_string_lossy(), rpopt::algorithms::mplcp::walk_stats());
        }
        let rows: usize = recs.iter().map(|r| r.1[0] as usize).sum();
        let mut h = std::collections::hash_map::DefaultHasher::new();
        recs.hash(&mut h);
        // hash of the sorted active sets alone: stays the same when a rebuilt tableau changes the last digits of the rows
        let mut hs = std::collections::hash_map::DefaultHasher::new();
        recs.iter().map(|r| &r.0).collect::<Vec<_>>().hash(&mut hs);
        let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
        let (peak_parents, tab_bytes) = rpopt::algorithms::mplcp::tab_stats();
        let hwm_mb = std::fs::read_to_string("/proc/self/status").ok().and_then(|t| t.lines().find(|l| l.starts_with("VmHWM")).and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse::<f64>().ok()))).map_or(0.0, |kb| kb / 1024.0);
        let (seen_len, seen_bytes, qlen, qbytes) = rpopt::algorithms::mplcp::search_stats();
        let (creg, cfb, ceng, coff) = rpopt::algorithms::mplcp::box_chain_stats();
        println!("{name} box_chain regions {creg} fallbacks {cfb} engine {ceng} switched_off {coff}");
        println!("{name} seen_entries {seen_len} seen_mb {:.0} peak_queue {qlen} peak_queue_mb {:.0}", seen_bytes as f64 / 1048576.0, qbytes as f64 / 1048576.0);
        if let Ok(path) = std::env::var("RPOPT_JSON_OUT") {
            let host = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
            let (bytes, ok) = saved.unwrap_or((0, false));
            let line = format!(
                "{{\"problem\":\"{name}\",\"algorithm\":\"{}\",\"regions\":{},\"solve_s\":{dt:.3},\"bytes\":{bytes},\"hash\":\"{:016x}\",\"sets_hash\":\"{:016x}\",\"roundtrip_ok\":{ok},\"rss_peak_mb\":{hwm_mb:.0},\"host\":\"{}\"}}\n",
                args[1],
                recs.len(),
                h.finish(),
                hs.finish(),
                host.trim()
            );
            std::fs::write(path, line).unwrap();
        }
        println!("{name} {} regions {} facet_rows {rows} hash {:016x} sets {:016x} solve_s {dt:.3} peak_parents {peak_parents} tab_bytes {tab_bytes} peak_parent_mb {:.0} rss_peak_mb {hwm_mb:.0}", args[1], recs.len(), h.finish(), hs.finish(), (peak_parents * tab_bytes) as f64 / 1048576.0);
    }
    // events of the LP fixes (A and B) over all solves of this process
    {
        let (refused, undecided, qp_agrees, dec, infeasible) = rpopt::algorithms::mplcp::margin_counts();
        println!("margin_test refused_by_class {refused:?} margin_lp_undecided {undecided} margin_lp_infeasible {infeasible} refused_with_qp_agreeing {qp_agrees} refused_by_decade {dec:?}");
    }
    for (name, o) in rpopt::algorithms::mplcp::retry_outcomes() {
        let names = ["built", "empty", "thin", "undecided", "singular"];
        let s: Vec<String> = o.iter().zip(names).map(|((n, ns), nm)| format!("{nm} {n} ({:.0} ms)", *ns as f64 / 1e6)).collect();
        println!("retry_outcome {} | {}", name.replace(' ', "_"), s.join(" | "));
    }
    {
        let (rec, rep, skip) = rpopt::algorithms::mplcp::memo_counts();
        println!("memo recorded {rec} repeats {rep} skipped {skip}");
    }
    {
        let (qn, qns, rn, rns, an, ans) = rpopt::algorithms::mplcp::cost_counters();
        println!("cost qp_verdicts {qn} {:.0} ms | builds_of_released_sets {rn} {:.0} ms | all_builds {an} {:.0} ms | rows_kept_undecided {}", qns as f64 / 1e6, rns as f64 / 1e6, ans as f64 / 1e6, rpopt::solver::lp::kept_rows_undecided());
    }
    {
        let (r, a) = rpopt::algorithms::mplcp::release_refusals();
        println!("release_margin refused {r} refused_with_qp_agreeing {a}");
    }
    // the retry table by class and the rescued sets
    for (name, n, ns, resc) in rpopt::algorithms::mplcp::retry_table() {
        println!("retry_class {} | retries {n} | ms {:.0} | rescued {resc}", name.replace(' ', "_"), ns as f64 / 1e6);
    }
    if let Ok(p) = std::env::var("RESCUE_LOG") {
        let l: Vec<String> = rpopt::algorithms::mplcp::rescue_log().iter().map(|(c, s)| format!("{c} {s:?}")).collect();
        std::fs::write(p, l.join("\n") + "\n").unwrap();
    }
    println!("lpcert2 farkas_refused {} rows_kept_undecided {} rev_dual (checked, refused) {:?} walk_undecided {:?} filter_undecided {}", rpopt::solver::lp::FARKAS_REFUSED.load(std::sync::atomic::Ordering::Relaxed), rpopt::solver::lp::kept_rows_undecided(), rpopt::solver::lp::rev_dual_counts(), rpopt::algorithms::mplp_lex::walk_undecided(), rpopt::mpqp_utils::FILTER_UNDECIDED.load(std::sync::atomic::Ordering::Relaxed));
    println!("auditlp farkas (accepted, assumed_box, tight) {:?} lex_a3 {:?}", (rpopt::solver::lp::FARKAS_ACCEPTED.load(std::sync::atomic::Ordering::Relaxed), rpopt::solver::lp::FARKAS_ASSUMED.load(std::sync::atomic::Ordering::Relaxed), rpopt::solver::lp::FARKAS_TIGHT.load(std::sync::atomic::Ordering::Relaxed)), rpopt::algorithms::mplp_lex::lex_fail_counts());
    // the law retry and the undecided sets of mplcp (stacked builder fix)
    {
        let (fired, rescued) = rpopt::algorithms::mplcp::law_retries();
        let (rec, rel, built, left) = rpopt::algorithms::mplcp::undecided_sets();
        println!("mplcp_v3 law_retries={fired} rescued={rescued} retry_ms={:.0} undecided_recorded={rec} released={rel} built_after_release={built} left={left} rows_kept_undecided={} signed_depth_lps={} tight_undecided={}", rpopt::algorithms::mplcp::law_retry_nanos() as f64 / 1e6, rpopt::solver::lp::kept_rows_undecided(), rpopt::algorithms::mplcp::signed_depth_lps(), rpopt::algorithms::mplcp::tight_undecided());
        let (labels, counts) = (rpopt::algorithms::mplcp::undecided_source_labels(), rpopt::algorithms::mplcp::undecided_sources());
        let src: Vec<String> = labels.iter().zip(counts).map(|(l, c)| format!("{}={c}", l.replace(' ', "_"))).collect();
        println!("mplcp_v3_sources {}", src.join(" "));
        let fp = rpopt::algorithms::mplcp::facet_pair_stats();
        println!("facet_pair calls {} with_facet {} fired {} fired_active_law {} fired_tableau_law {} fired_and_built {} fired_lp_refused {} fired_lp_undecided {} fired_warm_above_thin {}", fp[0], fp[1], fp[2], fp[3], fp[4], fp[5], fp[6], fp[7], fp[8]);
        println!("mplcp_reject guard_singular_released={} dep_tests_certified={:?}", rpopt::algorithms::mplcp::guard_singular_released(), rpopt::algorithms::mplcp::guard_dependence_counts());
    }
}
