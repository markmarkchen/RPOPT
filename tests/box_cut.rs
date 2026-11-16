//! The box cut (`boxlp::set_box_cut`) leaves out chain objectives but never changes which regions mplcp returns.
//! One test in this file: the switch is global.
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;

fn sorted_sets(p: &Arc<MpProgram>) -> Vec<Vec<usize>> {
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
fn box_cut_keeps_the_regions() {
    // 6 and 8 parameters: the LP path with the chain is used from 6 parameters on
    for name in ["rand_t6_x5_m20_s0", "rand_t8_x5_m20_s0"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("bench/problems_large/{name}.json"));
        let p = Arc::new(MpProgram::from_json_file(&path).unwrap());
        rpopt::boxlp::set_box_cut(0);
        let base = sorted_sets(&p);
        for mode in [1, 2, 3] {
            rpopt::boxlp::set_box_cut(mode);
            assert_eq!(sorted_sets(&p), base, "{name}, box cut mode {mode}");
        }
        rpopt::boxlp::set_box_cut(0);
    }
}
