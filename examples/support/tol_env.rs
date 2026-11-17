//! Testing convenience of the examples: `RPOPT_TOL="zero.abs=0,zero.rel=1e-8"` sets the tolerance groups (`rpopt::Tolerances::parse`), `relative` as an entry sets
//! them all to the relative setting of task #129. Unset: the defaults. The library reads no environment variable.
#[allow(dead_code)]
pub fn from_env() -> rpopt::Tolerances {
    match std::env::var("RPOPT_TOL") {
        Ok(s) => rpopt::Tolerances::from_spec(&s).unwrap_or_else(|e| panic!("RPOPT_TOL: {e}")),
        Err(_) => rpopt::Tolerances::default(),
    }
}
