//! # rpopt (RPOPT)
//!
//! A Rust rewrite of [PPOPT](https://github.com/TAMUparametric/PPOPT), the Python package for
//! multiparametric programming (mpLP, mpQP, mpMILP, mpMIQP), plus a family of point location
//! methods for evaluating explicit solutions online:
//!
//! | method | reference |
//! |---|---|
//! | sequential search | PPOPT `PointLocation` |
//! | binary search tree | Tøndel, Johansen, Bemporad (2003), Automatica 39(5) |
//! | linear machine | Airan, Bhushan, Bhartiya (2017), IEEE TAC 62(3); numerical check of Sharma & Bhushan (2020) |
//! | multiway tree | Mönnigmann & Kastsian (2011), IFAC World Congress |
//! | descriptor function | Baotić, Borrelli, Bemporad, Morari (2008), SIAM J. Control Optim. 47(5) |
//! | hash table | Bayat, Johansen, Jalali (2011), Automatica 47(3) |
//! | YANN | Braniff & Tian (2026), Computers & Chemical Engineering |

pub mod algorithms;
#[cfg(feature = "radius_split")]
pub mod bprof;
#[cfg(feature = "degen_profile")]
pub mod degprof;
#[cfg(feature = "dup_census")]
pub mod dupcensus;
/// `dup_time!(STAGE, expr)`: evaluates `expr`, charging its cycles to a build stage (feature `dup_census`); otherwise just `expr`.
#[cfg(feature = "dup_census")]
#[macro_export]
macro_rules! dup_time {
    ($s:ident, $e:expr) => {{
        let _dup_stage = $crate::dupcensus::stage($crate::dupcensus::$s);
        $e
    }};
}
#[cfg(not(feature = "dup_census"))]
#[macro_export]
macro_rules! dup_time {
    ($s:ident, $e:expr) => {
        $e
    };
}
/// `dup_call!(Class, |k| { keys }, expr)`: evaluates `expr` under a repeat-census guard of the class (feature `dup_census`); otherwise just `expr`.
#[cfg(feature = "dup_census")]
#[macro_export]
macro_rules! dup_call {
    ($c:ident, $f:expr, $e:expr) => {{
        let _dup_call = $crate::dupcensus::enter($crate::dupcensus::C::$c, $f);
        $e
    }};
}
#[cfg(not(feature = "dup_census"))]
#[macro_export]
macro_rules! dup_call {
    ($c:ident, $f:expr, $e:expr) => {
        $e
    };
}
#[cfg(feature = "radius_split")]
pub mod boxdiag;
pub mod census;
#[allow(dead_code)]
pub mod boxlp;
#[cfg(feature = "lp_census")]
pub mod census_diag;
pub mod critical_region;
pub mod event_triggered;
pub mod fxhash;
pub mod io;
pub mod linalg;
pub mod mpc;
pub mod lowrank;
pub mod mpqp_utils;
pub mod plot;
pub mod point_location;
pub mod problem_generator;
pub mod reduction;
pub mod presolve;
pub mod program;
pub mod solution;
pub mod solution_io;
pub mod solver;
pub mod stats;
pub mod tolerances;
pub mod trimming;
pub mod utils;

pub use algorithms::{solve_mpqp, solve_mpqp_with, MpqpAlgorithm, SolveOptions};
pub use critical_region::CriticalRegion;
pub use linalg::Mat;
pub use presolve::Presolve;
pub use program::MpProgram;
pub use tolerances::{Tol, Tolerances};
pub use io::Error;
pub use solution::Solution;
pub use solution_io::Format;
