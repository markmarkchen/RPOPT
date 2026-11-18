//! The per-row LP setting of the LP-path builder (`mplcp::set_rowlp`, `MPLCP_ROWLP`): reduced rows (bit 0), box-point start (bit 1), verify mode (bit 2).
//! The regions do not change, verify mode finds no verdict that differs between two decided LPs, and the reduced LPs get fewer rows. One test function,
//! since the switch and the counters are process-wide.
use rpopt::algorithms::mplcp::{box_chain_stats, rowlp_counts, rowlp_reset, set_rowlp};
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
fn rowlp_settings_keep_the_regions_and_the_verdicts() {
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new("bench/problems_large/masses3_N2.json")).unwrap());
    set_rowlp(0);
    rowlp_reset();
    let base = sets(&p);
    let (chain_regions, _, _, _) = box_chain_stats();
    assert!(chain_regions > 0, "the LP path with the chain builds regions");
    let c0 = rowlp_counts();
    assert!(c0[0] > 0, "row LPs run");
    assert_eq!((c0[1], c0[2]), (0, c0[3]), "setting 0: no reduced LP, every LP gets all live rows");
    for mode in [1u8, 2, 3, 9, 11] {
        rowlp_reset();
        set_rowlp(mode);
        assert_eq!(sets(&p), base, "setting {mode}: sorted active sets");
        let c = rowlp_counts();
        assert_eq!(c[0], c0[0], "setting {mode}: the same rows go to row LPs");
        if mode & 1 != 0 {
            assert!(c[1] > 0 && c[2] < c[3], "setting {mode}: reduced LPs get fewer rows ({} of {})", c[2], c[3]);
        } else {
            assert_eq!((c[1], c[2]), (0, c[3]), "setting {mode}: no reduced LP");
        }
    }
    // verify mode: the full LP runs as well, and no two decided LPs differ
    for mode in [5u8, 7, 13, 15] {
        rowlp_reset();
        set_rowlp(mode);
        assert_eq!(sets(&p), base, "setting {mode}: sorted active sets");
        let c = rowlp_counts();
        assert_eq!(c[4], c[0], "setting {mode}: every row LP is compared");
        assert_eq!(c[5], 0, "setting {mode}: verdicts that differ between decided LPs");
    }
    set_rowlp(0);
}
