//! Measures the revised simplex's iterations on captured LPs (task lp-stall, `bench/results/lp_stall.md`).
//!
//!   lp_stall_probe <file.kd> [--tableau-only]  > per-record TSV
//!
//! Reads the LP records of a `kdump` capture (build-analysis-b, format in `src/kdump.rs` on tag build-analysis-b-518e82e: only kernels 1 to 3, the
//! LP entry points, are read here), replays each through the public entry point with the Farkas state of the capture, and prints one line per
//! record: size, the outcome of the revised attempt, its iteration counts per phase, no-progress streaks of the objective, basis revisits, the
//! dense tableau's pivots, and whether the answer is bit-identical to the captured one (`ok`). Build with `--features stall_probe`.
use rpopt::linalg::Mat;
use rpopt::solver::lp::bench::{probe, DENSE_PIVOTS};
use rpopt::solver::lp::*;
use std::collections::HashSet;
use std::io::Read;
use std::sync::atomic::Ordering;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

struct Rd<'a> {
    b: &'a [u8],
    p: usize,
}
impl Rd<'_> {
    fn u8(&mut self) -> u8 {
        self.p += 1;
        self.b[self.p - 1]
    }
    fn u32(&mut self) -> u32 {
        let v = u32::from_le_bytes(self.b[self.p..self.p + 4].try_into().unwrap());
        self.p += 4;
        v
    }
    fn f64(&mut self) -> f64 {
        let v = f64::from_le_bytes(self.b[self.p..self.p + 8].try_into().unwrap());
        self.p += 8;
        v
    }
    fn vec(&mut self) -> Vec<f64> {
        let n = self.u32() as usize;
        (0..n).map(|_| self.f64()).collect()
    }
    fn optvec(&mut self) -> Option<Vec<f64>> {
        (self.u8() == 1).then(|| self.vec())
    }
    fn mat(&mut self) -> Mat {
        let (r, c) = (self.u32() as usize, self.u32() as usize);
        Mat::from_vec(r, c, (0..r * c).map(|_| self.f64()).collect())
    }
    fn eq(&mut self) -> Vec<usize> {
        let n = self.u32() as usize;
        (0..n).map(|_| self.u32() as usize).collect()
    }
}

struct Rec {
    call: u8,
    site: u8,
    margin: f64,
    fbox: Vec<f64>,
    c: Option<Vec<f64>>,
    a: Mat,
    b: Vec<f64>,
    eq: Vec<usize>,
    x0: Option<Vec<f64>>,
    want: Vec<u64>,
}

fn parse(p: &[u8]) -> Rec {
    let mut r = Rd { b: p, p: 0 };
    let call = r.u8();
    let site = r.u8();
    let _path = r.u8();
    let status = r.u8();
    let margin = r.f64();
    let fbox = r.vec();
    let c = r.optvec();
    let a = r.mat();
    let b = r.vec();
    let eq = r.eq();
    let x0 = r.optvec();
    let present = r.u8();
    let x = r.vec();
    let d = r.vec();
    let mut want = vec![status as u64, present as u64, x.len() as u64];
    want.extend(x.iter().map(|v| v.to_bits()));
    want.push(d.len() as u64);
    want.extend(d.iter().map(|v| v.to_bits()));
    Rec { call, site, margin, fbox, c, a, b, eq, x0, want }
}

fn run(r: &Rec) -> Vec<u64> {
    let (c, x0) = (r.c.as_deref(), r.x0.as_deref());
    let (a, b, eq) = (&r.a, &r.b[..], &r.eq[..]);
    let (present, x, d): (bool, Vec<f64>, Vec<f64>) = match r.call {
        0 => match solve_lp(c, a, b, eq) {
            Some(s) => (true, s.x, s.dual),
            None => (false, vec![], vec![]),
        },
        1 => (lp_feasible(a, b, eq), vec![], vec![]),
        2 => (lp_feasible_from(a, b, eq, x0.unwrap()), vec![], vec![]),
        3 => lp_feasible_point(a, b, eq, x0).map_or((false, vec![], vec![]), |x| (true, x, vec![])),
        4 => lp_feasible_point_shifted(a, b, eq, x0.unwrap()).map_or((false, vec![], vec![]), |x| (true, x, vec![])),
        5 => lp_point_from(c, a, b, eq, x0.unwrap()).map_or((false, vec![], vec![]), |x| (true, x, vec![])),
        6 => lp_point(c, a, b, eq).map_or((false, vec![], vec![]), |x| (true, x, vec![])),
        7 => lp_point_dual_from(c, a, b, x0.unwrap()).map_or((false, vec![], vec![]), |(x, d)| (true, x, d)),
        k => panic!("call {k}"),
    };
    let mut o = vec![last_status() as u64, present as u64, x.len() as u64];
    o.extend(x.iter().map(|v| v.to_bits()));
    o.push(d.len() as u64);
    o.extend(d.iter().map(|v| v.to_bits()));
    o
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = &args[1];
    // the measurement runs with the stall rule off (the main behaviour); `--rule` runs it on, which must stay bit-identical
    rpopt::solver::lp::set_stall_k(if args.iter().any(|a| a == "--rule") { rpopt::solver::lp::STALL_K_DEFAULT } else { 0 });
    if args.iter().any(|a| a == "--tableau-only") {
        rpopt::solver::lp::bench::set_tableau_only(true);
    }
    let mut f = std::io::BufReader::new(std::fs::File::open(path).unwrap());
    let mut head = [0u8; 7];
    f.read_exact(&mut head).unwrap();
    assert_eq!(&head[..6], b"KDMP1\n");
    println!("idx\tcall\tsite\tm\tn\tneq\thas_c\tran_rev\trev_done\tcapped\tit1\tit2\tit3\tbland_its\tstreak_e12\tstreak_e9\tstreak_exact\tlast_prog\trepeats\tfirst_repeat\tdistinct\tmaxvisit\tstate_rep\tfirst_state_rep\tgap12\tgap9\tgap6\tt9_250\tt9_500\tt9_1000\tt9_2000\tt12_500\tt6_500\tdense_piv\tstatus\tok\tok_cmp");
    let mut idx = 0usize;
    let mut dumped = 0usize;
    let mut emitted = 0usize;
    loop {
        let mut l = [0u8; 4];
        if f.read_exact(&mut l).is_err() {
            break;
        }
        let mut buf = vec![0u8; u32::from_le_bytes(l) as usize];
        f.read_exact(&mut buf).unwrap();
        if buf.is_empty() {
            continue;
        }
        let r = parse(&buf);
        let _g = (farkas_margin(r.margin), farkas_box(r.fbox.clone()));
        let _ = probe::take();
        let p0 = DENSE_PIVOTS.load(Ordering::Relaxed);
        let got = run(&r);
        let dp = DENSE_PIVOTS.load(Ordering::Relaxed) - p0;
        let t = probe::take();
        let ok = got == r.want;
        let ran = !t.its.is_empty() || t.max_iter > 0;
        let (mut it, mut bl) = ([0usize; 4], 0usize);
        for i in &t.its {
            it[i.phase as usize] += 1;
            bl += i.bland as usize;
        }
        // no-progress streaks within a phase; "last_prog": index of the last iteration whose objective differs by more than 1e-12 relative from its predecessor
        let (mut s12, mut s9, mut s0) = (0usize, 0usize, 0usize);
        let (mut c12, mut c9, mut c0) = (0usize, 0usize, 0usize);
        let mut last = 0usize;
        for k in 1..t.its.len() {
            let (p, q) = (t.its[k - 1], t.its[k]);
            if p.phase != q.phase {
                c12 = 0;
                c9 = 0;
                c0 = 0;
                continue;
            }
            let d = (q.obj - p.obj).abs() / (1.0 + p.obj.abs());
            if d > 1e-12 {
                c12 = 0;
                last = k;
            } else {
                c12 += 1;
            }
            c9 = if d > 1e-9 { 0 } else { c9 + 1 };
            c0 = if q.obj != p.obj { 0 } else { c0 + 1 };
            s12 = s12.max(c12);
            s9 = s9.max(c9);
            s0 = s0.max(c0);
        }
        if t.capped && dumped < 6 {
            if let Ok(dir) = std::env::var("LS_TRACE") {
                dumped += 1;
                let mut o = String::from("k\tphase\tobj\thash\tbland\n");
                for (k, i) in t.its.iter().enumerate() {
                    o += &format!("{k}\t{}\t{:e}\t{:x}\t{}\n", i.phase, i.obj, i.hash, i.bland as u8);
                }
                let _ = std::fs::write(format!("{dir}/{}.{idx}.tsv", std::path::Path::new(path).file_name().unwrap().to_string_lossy()), o);
            }
        }
        if t.capped && emitted < 3 {
            if let Ok(dir) = std::env::var("LS_EMIT") {
                // the LP as text, every float as the hex of its bits (tests/data/lp_stall_case.txt is one of these)
                emitted += 1;
                let h = |v: &[f64]| v.iter().map(|x| format!("{:x}", x.to_bits())).collect::<Vec<_>>().join(" ");
                let mut o = format!("call {}\nmargin {:x}\nfbox {} {}\n", r.call, r.margin.to_bits(), r.fbox.len(), h(&r.fbox));
                o += &format!("c {} {}\n", r.c.as_ref().map_or(0, |c| c.len()), r.c.as_ref().map_or(String::new(), |c| h(c)));
                o += &format!("x0 {} {}\n", r.x0.as_ref().map_or(0, |c| c.len()), r.x0.as_ref().map_or(String::new(), |c| h(c)));
                o += &format!("eq {} {}\n", r.eq.len(), r.eq.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(" "));
                o += &format!("b {} {}\n", r.b.len(), h(&r.b));
                o += &format!("a {} {}\n", r.a.rows, r.a.cols);
                for i in 0..r.a.rows {
                    o += &h(r.a.row(i));
                    o += "\n";
                }
                let _ = std::fs::write(format!("{dir}/{}.{idx}.lp", std::path::Path::new(path).file_name().unwrap().to_string_lossy()), o);
            }
        }
        let mut seen = HashSet::new();
        let (mut rep, mut first) = (0usize, usize::MAX);
        let mut visits: std::collections::HashMap<(u8, u64), usize> = Default::default();
        let mut sseen = HashSet::new();
        let (mut srep, mut sfirst) = (0usize, usize::MAX);
        for (k, i) in t.its.iter().enumerate() {
            if !seen.insert((i.phase, i.hash)) {
                rep += 1;
                first = first.min(k);
            }
            *visits.entry((i.phase, i.hash)).or_default() += 1;
            if !sseen.insert((i.phase, i.state)) {
                srep += 1;
                sfirst = sfirst.min(k);
            }
        }
        let ks = [250usize, 500, 1000, 2000];
        let (g12, f12) = probe::gap_stats(&t.its, 1e-12, &ks);
        let (g9, f9) = probe::gap_stats(&t.its, 1e-9, &ks);
        let (g6, f6) = probe::gap_stats(&t.its, 1e-6, &ks);
        let maxvisit = visits.values().copied().max().unwrap_or(0);
        println!(
            "{idx}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{bl}\t{s12}\t{s9}\t{s0}\t{last}\t{rep}\t{}\t{}\t{maxvisit}\t{srep}\t{}\t{g12}\t{g9}\t{g6}\t{}\t{}\t{}\t{}\t{}\t{}\t{dp}\t{}\t{}\t{}",
            r.call,
            r.site,
            r.a.rows,
            r.a.cols,
            r.eq.len(),
            r.c.is_some() as u8,
            ran as u8,
            t.done as u8,
            t.capped as u8,
            it[1],
            it[2],
            it[3],
            if first == usize::MAX { -1 } else { first as i64 },
            seen.len(),
            if sfirst == usize::MAX { -1 } else { sfirst as i64 },
            f9[0],
            f9[1],
            f9[2],
            f9[3],
            f12[1],
            f6[1],
            got[0],
            ok as u8,
            (got == r.want) as u8
        );
        idx += 1;
    }
}
