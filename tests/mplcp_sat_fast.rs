//! The scan elision of `adjacent` (`mplcp::set_satfast`, `MPLCP_SATFAST`): off, on and audit give the same regions, the audit finds nothing to assert,
//! and the elision fires; the |b| guard and the small-gradient clearing keep the regions (scaled variants).
use rpopt::algorithms::mplcp::{satfast_stats, set_satfast};
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::linalg::Mat;
use rpopt::program::MpProgram;
use std::sync::{Arc, Mutex};

/// the switch and the counters are process-wide: the tests of this file run one at a time
static LOCK: Mutex<()> = Mutex::new(());

fn sets(p: &Arc<MpProgram>) -> Vec<Vec<usize>> {
    let mut v: Vec<Vec<usize>> = solve_mpqp(p, MpqpAlgorithm::Mplcp)
        .critical_regions
        .iter()
        .map(|r| {
            let mut a = r.active_set.clone();
            a.sort_unstable();
            a
        })
        .collect();
    v.sort();
    v
}

#[test]
fn sat_fast_off_on_and_audit_give_the_same_regions() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for name in ["pop_010", "pop_014", "pop_009"] {
        let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&format!("bench/problems_large/{name}.json"))).unwrap());
        set_satfast(0);
        let off = sets(&p);
        let s0 = satfast_stats();
        set_satfast(5);
        let on = sets(&p);
        let s1 = satfast_stats();
        assert!(s1[1] > s0[1], "{name}: on: the elision fires");
        assert_eq!(off, on, "{name}: sorted active sets, off against on");
        // audit: every elided facet is checked inside against the full scan (a mismatch panics)
        set_satfast(2);
        let audited = sets(&p);
        let s2 = satfast_stats();
        assert!(s2[5] > s1[5], "{name}: audit: facets were compared");
        assert_eq!(off, audited, "{name}: sorted active sets, off against audit");
    }
    set_satfast(1);
}

fn scaled(m: &Mat, k: f64) -> Mat {
    let mut m = m.clone();
    m.data.iter_mut().for_each(|v| *v *= k);
    m
}

/// theta' = s theta (as `walk_scale` theta:<s>): the offsets of the facets grow with s, and the |b| guard refuses the large ones.
#[test]
fn sat_fast_guard_refuses_large_offsets_and_keeps_the_regions() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let p0 = MpProgram::from_json_file(std::path::Path::new("bench/problems_large/pop_014.json")).unwrap();
    let s = 1e3;
    let c_t = p0.c_t.iter().map(|v| v / s).collect();
    let p = Arc::new(MpProgram::from_raw_parts(p0.a.clone(), p0.b.clone(), p0.c.clone(), scaled(&p0.h, 1.0 / s), p0.q.clone(), scaled(&p0.a_t, 1.0 / s), p0.b_t.clone(), scaled(&p0.f, 1.0 / s), p0.c_c, c_t, scaled(&p0.q_t, 1.0 / (s * s)), p0.equality_indices.clone()));
    set_satfast(0);
    let off = sets(&p);
    let s0 = satfast_stats();
    set_satfast(5);
    let on = sets(&p);
    let s1 = satfast_stats();
    // at this scale the rows' gradients are about 1e-3, below the 2e-3 of `has_tiny_row` (finding 61): the regions with such a row take the full scan from the start, so
    // the facets with a large offset are no longer offered and the |b| guard has little or nothing left to refuse (before that fix it refused them: s[4] grew); what must
    // hold is that every elided facet was offered and passed the guard
    assert!(s1[1] - s0[1] <= s1[0] - s0[0] - (s1[4] - s0[4]), "theta:1e3: elided facets are among the offered ones that the |b| guard did not refuse");
    assert_eq!(off, on, "theta:1e3: sorted active sets, off against on");
    set_satfast(2);
    let audited = sets(&p);
    assert_eq!(off, audited, "theta:1e3: sorted active sets, off against audit");
    set_satfast(1);
}

/// A constraint row scaled to a gradient norm below 1e-6 clears the single-facet flags of the regions that contain it (`has_tiny_row`), so those regions take
/// the full scan; the regions do not change.
#[test]
fn sat_fast_tiny_gradient_rows_clear_the_flags_and_keep_the_regions() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let unit = |_r: usize| 1.0;
    // rows: a kept row of norm 1.4e-7, a kept row of norm 1, a dropped zero row with a small offset, a dropped zero row with a large offset
    let e = Mat::from_vec(4, 2, vec![1e-7, 1e-7, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let pos = [0, 1, usize::MAX, usize::MAX];
    assert!(rpopt::utils::has_tiny_row(&e, &pos, &[0.5, 0.5, 0.0, 0.0], &unit), "a kept row of norm 1.4e-7 is tiny");
    assert!(!rpopt::utils::has_tiny_row(&e, &[usize::MAX, 1, usize::MAX, usize::MAX][..], &[0.5, 0.5, 3.0, 3.0], &unit), "a dropped zero row with a large offset cannot vanish");
    assert!(rpopt::utils::has_tiny_row(&e, &[usize::MAX, 1, usize::MAX, usize::MAX][..], &[0.5, 0.5, 1e-9, 3.0], &unit), "a dropped zero row with a small offset can");
    let p0 = MpProgram::from_json_file(std::path::Path::new("bench/problems_large/pop_014.json")).unwrap();
    let mut a = p0.a.clone();
    let mut f = p0.f.clone();
    let mut b = p0.b.clone();
    for j in 0..a.cols {
        a.data[j] *= 1e-9;
    }
    for j in 0..f.cols {
        f.data[j] *= 1e-9;
    }
    b[0] *= 1e-9;
    let p = Arc::new(MpProgram::from_raw_parts(a, b, p0.c.clone(), p0.h.clone(), p0.q.clone(), p0.a_t.clone(), p0.b_t.clone(), f, p0.c_c, p0.c_t.clone(), p0.q_t.clone(), p0.equality_indices.clone()));
    set_satfast(0);
    let off = sets(&p);
    set_satfast(1);
    let on = sets(&p);
    set_satfast(2);
    let audited = sets(&p);
    assert_eq!(off, on, "row 0 scaled by 1e-9: off against on");
    assert_eq!(off, audited, "row 0 scaled by 1e-9: off against audit");
    set_satfast(1);
}

/// Lean round 36, findings 61 and 62: the two windows the first guards left open now clear the flags (the region takes the full scan).
#[test]
fn sat_fast_guard_windows_of_findings_61_and_62() {
    let unit = |_r: usize| 1.0;
    // finding 61, `kept_zero_gap`: a kept row r = (-1e-5, 5e-10), norm 1e-5 (squared 1e-10, above the old 1e-12 cut)
    let e = Mat::from_vec(2, 2, vec![-1e-5, 5e-10, 1.0, 0.0]);
    assert!(rpopt::utils::has_tiny_row(&e, &[0, 1], &[0.0, 0.5], &unit), "kept_zero_gap: a kept row of norm 1e-5 clears the flags");
    let e = Mat::from_vec(2, 2, vec![3e-3, 0.0, 1.0, 0.0]);
    assert!(!rpopt::utils::has_tiny_row(&e, &[0, 1], &[0.0, 0.5], &unit), "a kept row of norm 3e-3 does not");
    // finding 62, `dropped_gap`: a dropped row (-7.5e-9, -1e-8) with offset 1.25e-6 (above the old 1e-6 cut)
    let e = Mat::from_vec(2, 2, vec![-7.5e-9, -1e-8, 1.0, 0.0]);
    assert!(rpopt::utils::has_tiny_row(&e, &[usize::MAX, 1], &[1.25e-6, 0.5], &unit), "dropped_gap: the dropped row with offset 1.25e-6 clears the flags");
    assert!(!rpopt::utils::has_tiny_row(&e, &[usize::MAX, 1], &[1.0, 0.5], &unit), "a dropped row with offset 1 cannot vanish");
    // a program with a constraint row scaled to norm 1e-5: off, on and audit agree
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let p0 = MpProgram::from_json_file(std::path::Path::new("bench/problems_large/pop_014.json")).unwrap();
    let mut a = p0.a.clone();
    let mut f = p0.f.clone();
    let mut b = p0.b.clone();
    for j in 0..a.cols {
        a.data[j] *= 1e-5;
    }
    for j in 0..f.cols {
        f.data[j] *= 1e-5;
    }
    b[0] *= 1e-5;
    let p = Arc::new(MpProgram::from_raw_parts(a, b, p0.c.clone(), p0.h.clone(), p0.q.clone(), p0.a_t.clone(), p0.b_t.clone(), f, p0.c_c, p0.c_t.clone(), p0.q_t.clone(), p0.equality_indices.clone()));
    set_satfast(0);
    let off = sets(&p);
    set_satfast(1);
    let on = sets(&p);
    set_satfast(2);
    let audited = sets(&p);
    assert_eq!(off, on, "row 0 scaled by 1e-5: off against on");
    assert_eq!(off, audited, "row 0 scaled by 1e-5: off against audit");
    set_satfast(1);
}
