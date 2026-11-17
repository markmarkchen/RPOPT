//! The per-region caches of the neighbour search of `mplcp` (row gradient norms, Seen key and bit set of the active set, pivot measure, slack columns) remove work
//! that decides nothing, so a solve must return the regions of the code without them. The reference is stored: the region count, the facet-row count and the hashes
//! printed by `examples/region_hash.rs` (same program loading, same solve call, same hashing: E and f rounded to 1e-9, regions sorted by active set; `sets` is the hash
//! of the sorted active sets alone) for main at 14837de, the last commit with the switch. The values below are the `region_hash mplcp` lines of that commit.
//!
//! After a legitimate change of the regions (a new rule, a changed tolerance) regenerate the constants from `region_hash mplcp <problem.json>` (the fields `regions N facet_rows M hash H sets S`).
//! The values are specific to the toolchain (`DefaultHasher` is SipHash 1-3 with fixed keys: stable in practice, not by guarantee) and to 64-bit targets (`usize` is hashed as 8 bytes).
use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use rpopt::program::MpProgram;
use rpopt::Tolerances;
use std::hash::{Hash, Hasher};

/// (directory, name, regions, facet rows, hash, sets hash)
const REFERENCE: [(&str, &str, usize, usize, u64, u64); 5] = [
    ("problems", "masses2_N4", 307, 2920, 0x64d6ed4aa9baf235, 0xe3fed0be76f361de),
    ("problems", "sys3x2_N3", 211, 1364, 0xecc2fc481497d047, 0x6a97689d2c2fc644),
    ("problems_large", "masses3_N2", 169, 3064, 0x6bf6d15e7cf567ba, 0xbba6dc5932649a53),
    ("problems_large", "pop_073", 23, 406, 0x786eb34057310b2d, 0x847b0523a06bfb71),
    ("problems_large", "pop_054", 20, 329, 0x77e01e75e8b7e3d7, 0x8dba03ce4e287c47),
];

#[test]
fn search_caches_return_the_reference_regions() {
    let tol = Tolerances::default();
    let scale = 1e9;
    for (dir, name, regions, rows, hash, sets) in REFERENCE {
        let path = format!("bench/{dir}/{name}.json");
        let prog = std::sync::Arc::new(MpProgram::from_json_file_tol(std::path::Path::new(&path), true, tol).unwrap());
        let sol = solve_mpqp_with(&prog, MpqpAlgorithm::Mplcp, &SolveOptions { tolerances: Some(tol), ..Default::default() });
        let mut recs: Vec<(Vec<usize>, Vec<i64>)> = sol
            .critical_regions
            .iter()
            .map(|r| {
                let mut v = vec![r.e.rows as i64];
                for k in 0..r.e.rows {
                    v.extend(r.e.row(k).iter().map(|x| (x * scale).round() as i64));
                    v.push((r.f[k] * scale).round() as i64);
                }
                let mut a = r.active_set.clone();
                a.sort_unstable();
                a.dedup();
                (a, v)
            })
            .collect();
        recs.sort();
        let nrows: usize = recs.iter().map(|r| r.1[0] as usize).sum();
        let mut h = std::collections::hash_map::DefaultHasher::new();
        recs.hash(&mut h);
        let mut hs = std::collections::hash_map::DefaultHasher::new();
        recs.iter().map(|r| &r.0).collect::<Vec<_>>().hash(&mut hs);
        assert_eq!(recs.len(), regions, "{name}: region count");
        assert_eq!(nrows, rows, "{name}: facet rows");
        assert_eq!(hs.finish(), sets, "{name}: sorted active sets");
        assert_eq!(h.finish(), hash, "{name}: rounded rows");
    }
}
