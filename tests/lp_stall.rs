//! The revised simplex's stall rule (task lp-stall, `bench/results/lp_stall.md`): on an LP whose revised iteration cycles on a plateau the rule ends the
//! attempt at once and the tableau answers, with the bits it gave after the iteration limit; on an LP that finishes the rule is silent.
//!
//! `tests/data/lp_stall_{a,b}.txt` are two Chebyshev LPs captured from `masses4_N3` (n = 9 variables, 68 and 69 rows) on which the revised path ran into its
//! iteration limit (about 6,000 iterations); every float is the hex of its bits (written by `examples/lp_stall_probe.rs` with `LS_EMIT`).
//! The rule is a process-wide switch, so everything is one test function.
use rpopt::linalg::Mat;
use rpopt::solver::lp::{farkas_box, rev_stalled, set_stall_k, STALL_K_DEFAULT, farkas_margin, last_status, lp_point, lp_point_from, LpStatus};

struct Case {
    call: u8,
    margin: f64,
    fbox: Vec<f64>,
    c: Vec<f64>,
    x0: Vec<f64>,
    b: Vec<f64>,
    a: Mat,
}

fn floats(t: &[&str]) -> Vec<f64> {
    t.iter().map(|h| f64::from_bits(u64::from_str_radix(h, 16).unwrap())).collect()
}

fn parse(text: &str) -> Case {
    let mut l = text.lines();
    let mut field = |name: &str| -> Vec<String> {
        let line = l.next().unwrap();
        let mut t = line.split_whitespace();
        assert_eq!(t.next(), Some(name));
        t.map(String::from).collect()
    };
    let call: u8 = field("call")[0].parse().unwrap();
    let margin = floats(&[field("margin")[0].as_str()])[0];
    let vec = |t: Vec<String>| floats(&t[1..].iter().map(|s| s.as_str()).collect::<Vec<_>>());
    let fbox = vec(field("fbox"));
    let c = vec(field("c"));
    let x0 = vec(field("x0"));
    assert_eq!(field("eq")[0], "0");
    let b = vec(field("b"));
    let dims = field("a");
    let (m, n): (usize, usize) = (dims[0].parse().unwrap(), dims[1].parse().unwrap());
    let mut data = vec![];
    for _ in 0..m {
        data.extend(floats(&l.next().unwrap().split_whitespace().collect::<Vec<_>>()));
    }
    Case { call, margin, fbox, c, x0, b, a: Mat::from_vec(m, n, data) }
}

fn bits(v: &Option<Vec<f64>>) -> Option<Vec<u64>> {
    v.as_ref().map(|x| x.iter().map(|f| f.to_bits()).collect())
}

fn solve(k: &Case) -> (Option<Vec<f64>>, LpStatus) {
    let _g = (farkas_margin(k.margin), farkas_box(k.fbox.clone()));
    let x = match k.call {
        5 => lp_point_from(Some(&k.c), &k.a, &k.b, &[], &k.x0),
        6 => lp_point(Some(&k.c), &k.a, &k.b, &[]),
        c => panic!("call {c}"),
    };
    (x, last_status())
}

#[test]
fn stalled_lp_goes_to_the_tableau_early_with_the_same_answer() {
    for text in [include_str!("data/lp_stall_a.txt"), include_str!("data/lp_stall_b.txt")] {
        let k = parse(text);
        // rule off: the revised path runs to its iteration limit, the tableau answers; the rule never fires
        set_stall_k(0);
        let before = rev_stalled();
        let (x_off, s_off) = solve(&k);
        assert_eq!(rev_stalled(), before, "rule off must not count a stall");
        assert!(x_off.is_some(), "the captured LP has an optimum");
        // rule on: the attempt ends by the rule (one stall counted) and the answer is the same bits
        set_stall_k(STALL_K_DEFAULT);
        let (x_on, s_on) = solve(&k);
        assert_eq!(rev_stalled(), before + 1, "the stalled LP must end by the rule, not the iteration limit");
        assert_eq!(bits(&x_on), bits(&x_off), "the tableau answer must not depend on how the revised attempt ended");
        assert_eq!(s_on, s_off);
    }
    // an LP the revised path finishes: the rule is silent and the bits do not change
    let n = 9;
    let mut a = Mat::zeros(0, n);
    let mut b = vec![];
    for i in 0..n {
        for sgn in [1.0, -1.0] {
            let mut r = vec![0.0; n];
            r[i] = sgn;
            a.push_row(&r);
            b.push(1.0 + i as f64);
        }
    }
    let c: Vec<f64> = (0..n).map(|i| (i as f64) - 4.0).collect();
    set_stall_k(0);
    let x_off = lp_point(Some(&c), &a, &b, &[]);
    let before = rev_stalled();
    set_stall_k(STALL_K_DEFAULT);
    let x_on = lp_point(Some(&c), &a, &b, &[]);
    assert_eq!(rev_stalled(), before);
    assert_eq!(bits(&x_on), bits(&x_off));
    assert!(x_on.is_some());
}
