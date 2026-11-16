//! Margin-test diagnostic (builder v3 review, E2): for each active set given as `[i, j, ...]`, builds the region as the law retry does and prints the
//! margins, tightness residuals and containment of the builder's centre, the cold Chebyshev centre and the `gen_cr_from_active_set` centre, and the
//! maximum over the region of each active row's law residual (see `mplcp::margin_probe`).
//!
//!   margin_probe <problem.json> "[0,1,2,71,78]" "[31,41,57,60,87]" ...
use rpopt::program::MpProgram;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let prog = MpProgram::from_json_file(std::path::Path::new(&a[1])).unwrap();
    for s in &a[2..] {
        let aset: Vec<usize> = s.trim_matches(|c| c == '[' || c == ']').split(',').filter_map(|t| t.trim().parse().ok()).collect();
        print!("{}", rpopt::algorithms::mplcp::margin_probe(&prog, &aset));
    }
}
