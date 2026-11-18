//! Pins the default of `MPLCP_ROWLP` (reduced rows, Chebyshev start: value 1) and of the per-build gate `MPLCP_ROWLP_MIN` (40 live rows). Run without those variables set; this file
//! never calls the setters except to close the gate, so it sees the defaults. One test function, since the counters are process-wide.
use rpopt::algorithms::mplcp::{rowlp_counts, rowlp_reset, rowlp_settings, set_rowlp, set_rowlp_min};
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;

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
fn default_is_reduced_rows_with_a_forty_row_gate() {
    assert!(std::env::var("MPLCP_ROWLP").is_err() && std::env::var("MPLCP_ROWLP_MIN").is_err(), "run without the MPLCP_ROWLP variables");
    assert_eq!(rowlp_settings(), (1, 40), "the defaults: reduced rows with the Chebyshev start, gate at 40 live rows");
    // the counters need the stats bit (16); the reduced LPs below are those of the default setting plus the counting
    set_rowlp(17);
    // masses3_N3: about 47 live rows per row LP, above the gate
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new("bench/problems_large/masses3_N3.json")).unwrap());
    rowlp_reset();
    let at_default = sets(&p);
    let c = rowlp_counts();
    assert!(c[0] > 0 && c[1] > 0, "the default runs reduced row LPs ({} LPs, {} reduced)", c[0], c[1]);
    assert!(c[2] < c[3], "reduced LPs get fewer rows ({} of {})", c[2], c[3]);
    // the gate closed: no build reduces, the run is the setting-0 run
    rowlp_reset();
    set_rowlp_min(1_000_000);
    let gated = sets(&p);
    assert_eq!(rowlp_counts()[0], 0, "gate closed: the builds run as at setting 0");
    // setting 0 is the previous path; the regions of the default are the same on this program
    set_rowlp_min(40);
    set_rowlp(0);
    let off = sets(&p);
    assert_eq!(gated, off);
    assert_eq!(at_default, off, "default and setting 0 give the same sorted active sets here");
    // the counted LPs are those of builds with 40 or more live rows: fewer than all of them on a program with smaller builds
    set_rowlp(17);
    rowlp_reset();
    set_rowlp_min(0);
    let _ = sets(&p);
    let all = rowlp_counts()[0];
    assert!(all > c[0], "without the gate more row LPs are counted than at the default ({all} against {})", c[0]);
    set_rowlp_min(40);
    set_rowlp(1);
}
