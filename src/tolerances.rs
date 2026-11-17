//! Absolute and relative tolerances as solve parameters (task tol-params, `docs/review/changes/tol-params.md`).
//!
//! Five groups of tolerances of the region builders and of mplcp are exposed. Each group is a [`Tol`] with an absolute part `abs` and a relative part `rel`; the
//! group's principal threshold is `T = max(abs, rel x scale)`, where `scale` is the group's unit (see [`Tolerances`]). The group's other cutoffs are fixed multiples of
//! the principal one (a cutoff written `c` in the code is `c x T / abs_default`), so raising `abs` raises every cutoff of the group in proportion.
//! The default is `abs` = today's constant and `rel` = 0: every cutoff is then exactly the constant it was before (the factor `T / abs_default` is exactly 1.0), and the
//! results are bit-identical to a build without this module.
//!
//! The relative settings are the ones task #129 measured (`bench/results/scale_tol.md`): they make the region sets invariant to a scaling of the data, at the price of
//! QP-confirmed thin regions lost at base scale. `abs = 0` with `rel = abs_default` reproduces that task's `TOL_SCALE=1` for the group.
//!
//! Where the tolerances live: in the [`MpProgram`](crate::MpProgram). `SolveOptions::tolerances` replaces them for one solve (`MpProgram::with_tolerances`);
//! the `pre` group acts when the program is built, so it is set there (`MpProgram::new_opts_tol`, `from_problem_data_tol`, `from_json_file_tol`).
use crate::linalg::Mat;

/// Absolute defaults: the constants the code used before the groups were exposed. They are also the divisors that turn a threshold into a unit factor.
pub const PRE_ABS: f64 = 1e-6;
pub const ZERO_ABS: f64 = 1e-8;
pub const MARGIN_ABS: f64 = 1e-9;
pub const RADIUS_ABS: f64 = 1e-8;
pub const FLOOR_ABS: f64 = 1.0;

/// One tolerance: an absolute part and a relative part. See the module documentation for how they combine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tol {
    pub abs: f64,
    pub rel: f64,
}

impl Tol {
    pub const fn new(abs: f64, rel: f64) -> Self {
        Tol { abs, rel }
    }

    /// Principal threshold `max(abs, rel x scale)`. With `rel == 0` it is `abs` exactly, whatever `scale` is (also a NaN or infinite one); a scale that is not finite
    /// and positive counts as 1.
    #[inline]
    pub fn threshold(&self, scale: f64) -> f64 {
        if self.rel == 0.0 {
            self.abs
        } else {
            self.abs.max(self.rel * sane(scale))
        }
    }

    /// The threshold in units of the group's default constant `base`: 1.0 exactly at the default. A cutoff `c` of the group is `c x unit`.
    #[inline]
    pub fn unit(&self, base: f64, scale: f64) -> f64 {
        self.threshold(scale) / base
    }

    /// The scale of the ratio-cut tests of mplcp for a magnitude `m` (`floor` group, a `Tol`): `abs + m` as PPOPT-era code (`1 + m`) when `rel == 0`; else `max(abs, rel x m)`,
    /// and 1 when that is zero or not finite.
    #[inline]
    pub fn floor_scale(&self, m: f64) -> f64 {
        let f = self;
        if f.rel == 0.0 {
            f.abs + m
        } else {
            sane(f.abs.max(f.rel * m))
        }
    }
}

/// The five tolerance groups. `scale` is the unit of the group's relative part; `abs` default is the group's principal constant.
///
/// | group | what it judges | `abs` default | `scale` of `rel` |
/// |---|---|---|---|
/// | `pre` | preprocessing: a constraint row moves to the parameter side when its norm is at most `T` | 1e-6 | pass 0: `abs(b_i)`; pass 1: `norm([A_i, F_i])` |
/// | `zero` | zero rows of a region's rhs and the cuts on their rhs (`T`, `100 T`) | 1e-8 | per row class, the median of `max(norm_inf(e_r) theta_unit, abs(f_r))` over its nonzero rows |
/// | `margin` | b-scaled margins: `outside_centre`, `qp_agrees`, `tight_residual` | 1e-9 | median nonzero `abs(b_i)` |
/// | `radius` | thin-region cuts: Chebyshev radius `T`, facet radii `T / 10`, full-dimension cuts, the floors of the clip | 1e-8 | longest finite side of the Theta box |
/// | `floor` | the scale of the ratio-cut tests: `ztol x (abs + m)` (`rel == 0`), `ztol x max(abs, rel x m)` (`rel > 0`) | 1.0 | `m = max abs(mu lambda)` |
///
/// A scale that is zero (pass 0 of `pre` with `b_i = 0`, an empty class of `zero`) counts as 1, so a `rel` part then acts as an absolute cutoff of `rel`.
/// `abs = 0` together with `rel = 0` is accepted and gives the threshold 0.
///
/// Not exposed yet (numerics audit B6, `bench/results/scale_tol.md`): the tableau, Lemke and lexicographic tolerances of mplcp and mplp_lex; the 1e-8 zero-row tests on the
/// sub-programs of mpMILP and mpMIQP (`mpmilp_bb.rs`, `mpmiqp.rs`); `is_full_dimensional` and `critical_region.rs` (no program in scope); the census and diagnostic counters of mplcp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerances {
    pub pre: Tol,
    pub zero: Tol,
    pub margin: Tol,
    pub radius: Tol,
    pub floor: Tol,
}

impl Default for Tolerances {
    fn default() -> Self {
        Tolerances { pre: Tol::new(PRE_ABS, 0.0), zero: Tol::new(ZERO_ABS, 0.0), margin: Tol::new(MARGIN_ABS, 0.0), radius: Tol::new(RADIUS_ABS, 0.0), floor: Tol::new(FLOOR_ABS, 0.0) }
    }
}

impl Tolerances {
    /// The relative setting of task #129 (`TOL_SCALE=1`): `abs = 0` and `rel` = the default constant, for the five groups (`pre`: 1e-12, the ratio of the #101 rule).
    pub fn relative() -> Self {
        Tolerances { pre: Tol::new(0.0, 1e-12), zero: Tol::new(0.0, ZERO_ABS), margin: Tol::new(0.0, MARGIN_ABS), radius: Tol::new(0.0, RADIUS_ABS), floor: Tol::new(0.0, 1.0) }
    }

    /// Parses `group.abs=<x>` and `group.rel=<x>` entries separated by commas or semicolons (groups `pre`, `zero`, `margin`, `radius`, `floor`), over `self`.
    /// `relative` as an entry applies [`Tolerances::relative`] and replaces everything set before it in the spec, so write it first (`relative,zero.rel=1e-7`). Used by the examples (`RPOPT_TOL`) and the Python bindings.
    pub fn parse(mut self, spec: &str) -> Result<Self, String> {
        for item in spec.split([',', ';']).map(str::trim).filter(|s| !s.is_empty()) {
            if item == "relative" {
                self = Tolerances::relative();
                continue;
            }
            let (key, val) = item.split_once('=').ok_or_else(|| format!("bad tolerance entry {item:?}, expected group.abs=<x> or group.rel=<x>"))?;
            let (group, part) = key.trim().split_once('.').ok_or_else(|| format!("bad tolerance key {key:?}, expected group.abs or group.rel"))?;
            let v: f64 = val.trim().parse().map_err(|_| format!("bad tolerance value {val:?}"))?;
            if !(v >= 0.0 && v.is_finite()) {
                return Err(format!("tolerance {key} must be finite and nonnegative, got {v}"));
            }
            let t = match group {
                "pre" => &mut self.pre,
                "zero" => &mut self.zero,
                "margin" => &mut self.margin,
                "radius" => &mut self.radius,
                "floor" => &mut self.floor,
                _ => return Err(format!("unknown tolerance group {group:?} (pre, zero, margin, radius, floor)")),
            };
            match part {
                "abs" => t.abs = v,
                "rel" => t.rel = v,
                _ => return Err(format!("unknown tolerance part {part:?} (abs, rel)")),
            }
        }
        Ok(self)
    }

    /// Rejects a NaN, an infinite or a negative `abs` or `rel` in any group.
    pub fn validate(&self) -> Result<(), String> {
        for (name, t) in [("pre", &self.pre), ("zero", &self.zero), ("margin", &self.margin), ("radius", &self.radius), ("floor", &self.floor)] {
            for (part, v) in [("abs", t.abs), ("rel", t.rel)] {
                if !(v >= 0.0 && v.is_finite()) {
                    return Err(format!("tolerance {name}.{part} must be finite and nonnegative, got {v}"));
                }
            }
        }
        Ok(())
    }

    /// `parse` over the defaults.
    pub fn from_spec(spec: &str) -> Result<Self, String> {
        Tolerances::default().parse(spec)
    }
}

/// A scale that must be finite and positive; otherwise 1.
#[inline]
pub fn sane(x: f64) -> f64 {
    if x.is_finite() && x > 0.0 {
        x
    } else {
        1.0
    }
}

/// Median of the positive finite values (None when there are none).
pub fn median_pos(mut v: Vec<f64>) -> Option<f64> {
    v.retain(|s| s.is_finite() && *s > 0.0);
    if v.is_empty() {
        return None;
    }
    let mid = v.len() / 2;
    v.select_nth_unstable_by(mid, |a, b| a.total_cmp(b));
    Some(v[mid])
}

/// Zero-row classification of the rows `e theta <= f` of an unreduced region (`MpProgram::region_rows`: lambda rows, inactive-constraint rows, parameter rows).
/// A row is numerically zero when every entry is at most `1e-8 unit / ru`, where `unit` is the class factor (`zero` group: 1.0 exactly at the default; else
/// `T / 1e-8` with `T = max(abs, rel x m)`, `m` the median over the nonzero rows of the class of `max(norm_inf(e_r) ru, abs(f_r))`) and `ru` the theta unit; its rhs cuts
/// (`1e-8`, `1e-6`) are multiples of `unit`. The median, not the maximum, so that one row of a very different size (a scaled constraint) does not set the unit of the rest.
pub struct ZeroRows {
    pub kept: Vec<usize>,
    units: [f64; 3],
    ends: [usize; 3],
}

impl ZeroRows {
    pub fn new(zero: &Tol, e: &Mat, f: &[f64], n_lambda: usize, n_inactive: usize, ru: f64) -> Self {
        let ends = [n_lambda, n_lambda + n_inactive, e.rows];
        let mut units = [zero.abs / ZERO_ABS; 3];
        if zero.rel != 0.0 {
            let mut lo = 0;
            for (c, &hi) in ends.iter().enumerate() {
                let m = median_pos((lo..hi).map(|r| (e.row(r).iter().fold(0.0f64, |a, x| a.max(x.abs())) * ru).max(f[r].abs())).collect());
                units[c] = zero.unit(ZERO_ABS, m.unwrap_or(1.0));
                lo = hi;
            }
        }
        let mut z = ZeroRows { kept: vec![], units, ends };
        z.kept = (0..e.rows).filter(|&r| !e.row(r).iter().all(|v| v.abs() <= 1e-8 * z.unit(r) / ru)).collect();
        z
    }

    /// The factor of row `r`'s class.
    #[inline]
    pub fn unit(&self, r: usize) -> f64 {
        if r < self.ends[0] {
            self.units[0]
        } else if r < self.ends[1] {
            self.units[1]
        } else {
            self.units[2]
        }
    }
}

/// Class factor of the zero rows from pairs `(norm_inf(e_r), f_r)` (see [`ZeroRows`]): 1.0 at the default.
pub fn class_unit(zero: &Tol, pairs: impl Iterator<Item = (f64, f64)>, ru: f64) -> f64 {
    if zero.rel == 0.0 {
        return zero.abs / ZERO_ABS;
    }
    zero.unit(ZERO_ABS, median_pos(pairs.map(|(e, f)| (e * ru).max(f.abs())).collect()).unwrap_or(1.0))
}
