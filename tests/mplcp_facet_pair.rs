//! The facet-pair certificate of the mplcp region builder (`set_facet_pair`) decides like the Chebyshev LPs: mode 1 (certified calls skip the LPs) gives the sets of mode 0,
//! and the check modes 2 and 3 find no certified call whose LPs build a region or find a radius above the thinness constant.
use rpopt::algorithms::mplcp::{facet_pair_stats, set_facet_pair, solve, Method};
use rpopt::program::MpProgram;

fn sets(prog: &MpProgram) -> std::collections::BTreeSet<Vec<usize>> {
    solve(prog, 0, Method::Pivot)
        .unwrap()
        .into_iter()
        .map(|r| {
            let mut v = r.active_set;
            v.sort_unstable();
            v
        })
        .collect()
}

#[test]
fn certificate_matches_the_lps() {
    // the counters are process-wide, so everything runs in one test
    for name in ["masses2_N4", "sys3x2_N3", "masses3_N3"] {
        let path = format!("bench/problems/{name}.json");
        let path = if std::path::Path::new(&path).exists() { path } else { format!("bench/problems_large/{name}.json") };
        let prog = MpProgram::from_json_file(std::path::Path::new(&path)).unwrap();
        set_facet_pair(0); // the base is mode 0 (certificate off), set explicitly: the default is 1
        let base = sets(&prog);
        set_facet_pair(1);
        let on = sets(&prog);
        assert_eq!(on, base, "{name}: mode 1 changed the region set");
        for mode in [2u8, 3] {
            let before = facet_pair_stats();
            set_facet_pair(mode);
            let chk = sets(&prog);
            let after = facet_pair_stats();
            assert_eq!(chk, base, "{name}: mode {mode} changed the region set");
            assert_eq!(after[5] - before[5], 0, "{name} mode {mode}: a certified call built a region");
            assert_eq!(after[8] - before[8], 0, "{name} mode {mode}: a certified call had a warm radius above the thinness constant");
        }
        set_facet_pair(1);
    }
}
