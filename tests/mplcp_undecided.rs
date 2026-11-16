//! The release path of undecided active sets in `mplcp`: a set whose build is undecided is forgotten (tombstone in `SeenSet`) and built again when it arrives
//! again, at most three times. The test switch declares the first build of every k-th claimed set undecided, on problems whose LPs are all decided; a region
//! that is reached again through another facet must then come out exactly as without the switch.
use rpopt::algorithms::mplcp::{set_force_undecided_every, solve, undecided_sets, Method};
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
fn forced_undecided_sets_are_released_and_built_again() {
    // two problems in which every region is reached through several facets (a chain, as in the di problems, loses the regions behind a discarded one)
    for name in ["masses2_N4", "sys3x2_N3"] {
        let path = format!("bench/problems/{name}.json");
        let prog = MpProgram::from_json_file(std::path::Path::new(&path)).unwrap();
        set_force_undecided_every(0);
        let normal = sets(&prog);
        assert_eq!(undecided_sets(), (0, 0, 0, 0), "{name}: nothing is undecided without the switch");
        for k in [3usize, 7] {
            set_force_undecided_every(k);
            let forced = sets(&prog);
            let (recorded, released, built_after, left) = undecided_sets();
            set_force_undecided_every(0);
            assert!(recorded > 0, "{name} k={k}: the switch recorded nothing");
            assert!(released > 0 && built_after > 0, "{name} k={k}: released {released}, built after release {built_after}");
            assert_eq!(forced, normal, "{name} k={k}: the region set changed");
            assert_eq!(left, 0, "{name} k={k}: {left} sets left undecided");
            assert!(built_after <= recorded && built_after <= released, "{name} k={k}: bookkeeping {recorded} {released} {built_after}");
        }
    }
}
