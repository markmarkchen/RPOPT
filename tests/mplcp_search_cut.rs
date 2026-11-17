//! The search-cut switches of `mplcp` (`set_search_cut`, `MPLCP_SEARCH_CUT`) remove work of the neighbour search that decides nothing: with the masks 1, 2, 4, 10 and 15 (bit 3 needs bit 1,
//! so mask 8 equals mask 0) a solve must return the regions of the code without them bit for bit (active sets, facet rows and offsets, Chebyshev radius),
//! in the same order.
use rpopt::algorithms::mplcp::{set_search_cut, solve, Method, SC_AKEY, SC_COLW, SC_DEFAULT, SC_GNORM, SC_PMEAS};
use rpopt::program::MpProgram;

type Key = (Vec<usize>, Vec<u64>, Vec<u64>, Option<u64>);

fn regions(prog: &MpProgram) -> Vec<Key> {
    solve(prog, 0, Method::Pivot)
        .unwrap()
        .into_iter()
        .map(|r| (r.active_set.clone(), r.e.data.iter().map(|x| x.to_bits()).collect(), r.f.iter().map(|x| x.to_bits()).collect(), r.cheb_radius.map(|x| x.to_bits())))
        .collect()
}

#[test]
fn search_cut_switches_change_no_region() {
    assert_eq!(SC_DEFAULT, SC_GNORM | SC_AKEY | SC_PMEAS | SC_COLW);
    for (dir, name) in [("problems", "masses2_N4"), ("problems", "sys3x2_N3"), ("problems_large", "masses3_N2"), ("problems_large", "pop_073"), ("problems_large", "pop_054")] {
        let path = format!("bench/{dir}/{name}.json");
        let prog = MpProgram::from_json_file(std::path::Path::new(&path)).unwrap();
        set_search_cut(0);
        let base = regions(&prog);
        assert!(!base.is_empty(), "{name}: no regions");
        for mask in [SC_GNORM, SC_AKEY, SC_PMEAS, SC_AKEY | SC_COLW, SC_DEFAULT] {
            set_search_cut(mask);
            assert!(regions(&prog) == base, "{name}: mask {mask} changed the regions");
        }
        set_search_cut(SC_DEFAULT);
    }
}
