//! Presolve options: the steps that run when a program is built, after `base_processing` (and PPOPT's `process_constraints`), before any solver sees it.
//!
//! The first step is the removal of implied rows (`MpProgram::remove_implied_rows_guarded`, task #123): a row of `A x <= b + F θ` that other rows of the
//! (x, θ) polytope imply is dropped, on by default. `Presolve` is carried by the program (`MpProgram::presolve()`) and set at construction
//! (`MpProgram::new_opts_pre`, `from_problem_data_pre`, `from_json_file_pre`, Python `presolve={...}`); `SolveOptions::presolve` can ask for a program rebuilt
//! with other options. The library reads no environment variable; the benchmark examples map `RPOPT_DEP_ROWS=0` to `Presolve::off()`.

/// Which presolve steps run, and their parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Presolve {
    /// Remove rows implied by other rows of the (x, θ) polytope (certified, see `MpProgram::implied_rows_cert`). Default true.
    pub implied_rows: bool,
    /// Margin of the implied-row test, relative: row k is tested against `b_k + implied_eps (1 + |b_k|)`. Default 1e-8.
    pub implied_eps: f64,
    /// Bound guard: a row whose composed certificate `bound` (largest violation of the row inside the Farkas box) exceeds `bound_guard (1 + |b_k|)` is kept. Default 1e-8,
    /// the size of the test margin: a removal then changes the feasible set by no more than the margin the test itself accepts. `INFINITY` turns the guard off.
    pub bound_guard: f64,
}

impl Default for Presolve {
    fn default() -> Self {
        Presolve { implied_rows: true, implied_eps: 1e-8, bound_guard: 1e-8 }
    }
}

impl Presolve {
    /// No step runs (the program is exactly what `base_processing` and `process_constraints` leave).
    pub fn off() -> Self {
        Presolve { implied_rows: false, ..Presolve::default() }
    }

    /// True when both run the same steps: with `implied_rows` false the other fields do nothing, so any two "off" values are equivalent.
    pub fn equivalent(&self, o: &Presolve) -> bool {
        (!self.implied_rows && !o.implied_rows) || self == o
    }

    /// Parses `implied_rows=0|1|true|false`, `implied_eps=<x>`, `bound_guard=<x>` entries separated by commas or semicolons, over `self`. `off` and `on` are shorthands.
    pub fn parse(mut self, spec: &str) -> Result<Presolve, String> {
        for e in spec.split(|c| c == ',' || c == ';').map(str::trim).filter(|e| !e.is_empty()) {
            match e {
                "off" => self.implied_rows = false,
                "on" => self.implied_rows = true,
                _ => {
                    let (k, v) = e.split_once('=').ok_or_else(|| format!("presolve entry {e:?} is not key=value"))?;
                    let num = |v: &str| v.trim().parse::<f64>().map_err(|_| format!("presolve {k}: {v:?} is not a number"));
                    match k.trim() {
                        "implied_rows" => {
                            self.implied_rows = match v.trim() {
                                "1" | "true" | "on" => true,
                                "0" | "false" | "off" => false,
                                o => return Err(format!("presolve implied_rows: {o:?} is not a boolean")),
                            }
                        }
                        "implied_eps" => self.implied_eps = num(v)?,
                        "bound_guard" => self.bound_guard = num(v)?,
                        o => return Err(format!("unknown presolve entry {o:?} (implied_rows, implied_eps, bound_guard)")),
                    }
                }
            }
        }
        self.validate()?;
        Ok(self)
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(self.implied_eps.is_finite() && self.implied_eps > 0.0) {
            return Err("presolve implied_eps must be finite and positive".into());
        }
        if self.bound_guard.is_nan() || self.bound_guard < 0.0 {
            return Err("presolve bound_guard must be nonnegative (INFINITY turns the guard off)".into());
        }
        Ok(())
    }
}
