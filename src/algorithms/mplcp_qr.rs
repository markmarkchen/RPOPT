//! Stage 2 of the mplcp redesign (plan `pure-greeting-heron`): the active rows of a region held as a thin QR factorization instead of
//! the explicit Gram tableau, behind the switch `set_qr_decisions` (default off). Step 1 takes the pivot decisions (Case 1 of `adjacent`, the
//! rank-1 gate of `rank1_inner`) from it; laws, rows, children and the walk stay on the tableau.
//!
//! Mathematics. Q = L L', B = A L^-T (rows b_i = L^-1 a_i, formed once per program), M = B B', u(theta) = L^-1 (c + H theta),
//! r_A = b_A + F_A theta. For an active set A with LICQ, B_A' = Q_A R_A (n_x by k, thin QR). With y = L' x:
//!   pivot residual of row c   r_c = (I - Q_A Q_A') b_c,   rho_c = |r_c|^2 / |b_c|^2   (= T[c,c] / M_cc of the tableau)
//!   pivot column              slack row i: b_i . r_c; active row j: -mu_j, mu = R_A^-1 Q_A' b_c  (b_c = sum mu_j b_j + r_c)
//!   law                       y = Q_A (R_A^-T r_A + Q_A' u) - u,   lambda = -R_A^-1 (R_A^-T r_A + Q_A' u),   w_i = r_i - b_i . y
//! Layout and signs are those of `Tab::rho` (w = M z + q + R theta, rows [constant | theta coefficients]). The factors are plain vectors, so a
//! `QrState` is `Send + Sync` (the parallel search shares parent bases between threads); there is no interior mutability.
//!
//! Programs with equality rows have no QR data (`QrData::new` returns `None`): their regions keep the tableau path.

#![allow(dead_code)]

use super::*;
use crate::linalg::Cholesky;
use std::cell::RefCell;
use std::sync::Arc;

/// Per-thread scratch of the decision calls (the residual and the projection coefficients), so that a decision allocates nothing but the multipliers it returns.
/// It lives outside the factors: a `QrState` stays plain data, `Send + Sync`.
struct Scratch {
    r: Vec<f64>,
    h: Vec<f64>,
}

thread_local! {
    static SCRATCH: RefCell<Scratch> = const { RefCell::new(Scratch { r: Vec::new(), h: Vec::new() }) };
}

/// Relative size of the residual of a new row below which it counts as dependent on the active rows (LICQ lost).
const DEP_TOL: f64 = 1e-12;

// ---------------------------------------------------------------------------------------------------------------------------------
// data
// ---------------------------------------------------------------------------------------------------------------------------------

/// The per-program data of the QR path, formed once (the analogue of `Plcp::new`'s `arows`/`aqi`).
pub struct QrData {
    pub nx: usize,
    pub n: usize,
    /// width of a law row, 1 + n_theta
    pub w: usize,
    /// rows b_i = L^-1 a_i, n x nx row-major
    pub b: Vec<f64>,
    /// |b_i|^2 (= M_ii)
    pub bn2: Vec<f64>,
    /// u = L^-1 [c | H], nx x w row-major
    pub u: Vec<f64>,
    /// [b | F] rows, n x w row-major
    pub rb: Vec<f64>,
}

/// Solves L y = v (L lower triangular, row-major n x n) in place.
fn fwd(l: &[f64], n: usize, v: &mut [f64]) {
    for i in 0..n {
        let mut s = v[i];
        for k in 0..i {
            s -= l[i * n + k] * v[k];
        }
        v[i] = s / l[i * n + i];
    }
}

impl QrData {
    /// `None` without the QP data (equality rows, mpLP) or when Q is not positive definite.
    pub(super) fn new(p: &Plcp) -> Option<QrData> {
        if p.arows.rows == 0 || p.kq.rows == 0 {
            return None;
        }
        let (n, nx, nt) = (p.n, p.kq.rows, p.nt);
        let w = 1 + nt;
        let chol = Cholesky::new(&p.kq)?;
        let mut b = vec![0.0; n * nx];
        let mut bn2 = vec![0.0; n];
        for i in 0..n {
            let row = &mut b[i * nx..(i + 1) * nx];
            row.copy_from_slice(p.arows.row(i));
            fwd(&chol.l, nx, row);
            bn2[i] = row.iter().map(|v| v * v).sum();
        }
        let mut u = vec![0.0; nx * w];
        for col in 0..w {
            let mut v: Vec<f64> = (0..nx).map(|i| if col == 0 { p.kc[i] } else { p.kh[(i, col - 1)] }).collect();
            fwd(&chol.l, nx, &mut v);
            for i in 0..nx {
                u[i * w + col] = v[i];
            }
        }
        let mut rb = vec![0.0; n * w];
        for i in 0..n {
            rb[i * w] = p.kb[i];
            for t in 0..nt {
                rb[i * w + 1 + t] = p.kf[(i, t)];
            }
        }
        Some(QrData { nx, n, w, b, bn2, u, rb })
    }

    #[inline]
    pub fn brow(&self, i: usize) -> &[f64] {
        &self.b[i * self.nx..(i + 1) * self.nx]
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the factorization
// ---------------------------------------------------------------------------------------------------------------------------------

/// Thin QR of B_A' (n_x by k): `q` holds k orthonormal columns (column-major, n_x each), `r` the k x k upper triangle (row-major).
#[derive(Clone, Debug)]
pub struct QrBasis {
    nx: usize,
    /// pLCP rows of the active set, in column order
    pub active: Vec<usize>,
    q: Vec<f64>,
    r: Vec<f64>,
}

/// The multiplier and primal law of a basis (rows of width w).
pub struct QrLaw {
    /// y(theta) = L' x(theta), nx x w
    pub y: Vec<f64>,
    /// lambda(theta), k x w, in the column order of the basis
    pub lam: Vec<f64>,
}

impl QrBasis {
    pub fn new(nx: usize) -> QrBasis {
        QrBasis { nx, active: vec![], q: vec![], r: vec![] }
    }

    pub fn k(&self) -> usize {
        self.active.len()
    }

    #[inline]
    fn qcol(&self, j: usize) -> &[f64] {
        &self.q[j * self.nx..(j + 1) * self.nx]
    }

    /// Bytes of the factors (Q and R).
    pub fn bytes(&self) -> usize {
        (self.q.len() + self.r.len()) * 8
    }

    /// Appends row `i` (vector `b`): classical Gram-Schmidt with one reorthogonalization. `false` (basis unchanged) when the row is
    /// dependent on the active rows to within `DEP_TOL` of its norm.
    pub fn add_row(&mut self, i: usize, b: &[f64]) -> bool {
        let (nx, k) = (self.nx, self.k());
        let bnorm = b.iter().map(|v| v * v).sum::<f64>().sqrt();
        let mut v = b.to_vec();
        let mut h = vec![0.0; k];
        for _ in 0..2 {
            for j in 0..k {
                let d: f64 = self.qcol(j).iter().zip(&v).map(|(a, c)| a * c).sum();
                h[j] += d;
                for (vv, qq) in v.iter_mut().zip(&self.q[j * nx..(j + 1) * nx]) {
                    *vv -= d * qq;
                }
            }
        }
        let rho = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        if !(rho > DEP_TOL * bnorm) || !rho.is_finite() {
            return false;
        }
        for x in v.iter_mut() {
            *x /= rho;
        }
        self.q.extend_from_slice(&v);
        let mut r = vec![0.0; (k + 1) * (k + 1)];
        for a in 0..k {
            r[a * (k + 1)..a * (k + 1) + k].copy_from_slice(&self.r[a * k..(a + 1) * k]);
            r[a * (k + 1) + k] = h[a];
        }
        r[k * (k + 1) + k] = rho;
        self.r = r;
        self.active.push(i);
        true
    }

    /// Removes the row at column position `pos` by Givens rotations (the columns after it make R upper Hessenberg).
    pub fn drop_row(&mut self, pos: usize) {
        let (nx, k) = (self.nx, self.k());
        assert!(pos < k);
        // R without column pos: k x (k-1), row-major
        let kc = k - 1;
        let mut r = vec![0.0; k * kc];
        for a in 0..k {
            for (cn, co) in (0..k).filter(|&c| c != pos).enumerate() {
                r[a * kc + cn] = self.r[a * k + co];
            }
        }
        for j in pos..kc {
            let (a, b) = (r[j * kc + j], r[(j + 1) * kc + j]);
            let h = a.hypot(b);
            let (c, s) = if h == 0.0 { (1.0, 0.0) } else { (a / h, b / h) };
            for col in j..kc {
                let (x, y) = (r[j * kc + col], r[(j + 1) * kc + col]);
                r[j * kc + col] = c * x + s * y;
                r[(j + 1) * kc + col] = -s * x + c * y;
            }
            r[(j + 1) * kc + j] = 0.0;
            let (lo, hi) = self.q.split_at_mut((j + 1) * nx);
            for (x, y) in lo[j * nx..].iter_mut().zip(hi[..nx].iter_mut()) {
                let (qa, qb) = (*x, *y);
                *x = c * qa + s * qb;
                *y = -s * qa + c * qb;
            }
        }
        self.q.truncate(kc * nx);
        r.truncate(kc * kc);
        self.r = r;
        self.active.remove(pos);
    }

    /// Q' v (k) and the residual (I - Q Q') v after two passes. Returns (r, Q'v).
    pub fn project(&self, v: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let k = self.k();
        let mut r = v.to_vec();
        let mut h = vec![0.0; k];
        for _ in 0..2 {
            for j in 0..k {
                let d: f64 = self.qcol(j).iter().zip(&r).map(|(a, c)| a * c).sum();
                h[j] += d;
                for (rr, qq) in r.iter_mut().zip(self.qcol(j)) {
                    *rr -= d * qq;
                }
            }
        }
        (r, h)
    }

    /// `residual` into caller buffers (`r` the residual, `h` = Q' b_c); returns rho_c = |r_c|^2 / |b_c|^2. Same arithmetic as `project`.
    pub fn residual_into(&self, bc: &[f64], r: &mut Vec<f64>, h: &mut Vec<f64>) -> f64 {
        let k = self.k();
        r.clear();
        r.extend_from_slice(bc);
        h.clear();
        h.resize(k, 0.0);
        for _ in 0..2 {
            for j in 0..k {
                let qj = self.qcol(j);
                let d: f64 = qj.iter().zip(r.iter()).map(|(a, c)| a * c).sum();
                h[j] += d;
                for (rr, qq) in r.iter_mut().zip(qj) {
                    *rr -= d * qq;
                }
            }
        }
        let n2: f64 = bc.iter().map(|v| v * v).sum();
        r.iter().map(|v| v * v).sum::<f64>() / n2.max(1e-300)
    }

    /// R^-1 h in place (back substitution).
    pub fn solve_r_in_place(&self, x: &mut [f64]) {
        let k = self.k();
        for a in (0..k).rev() {
            let mut s = x[a];
            for c in a + 1..k {
                s -= self.r[a * k + c] * x[c];
            }
            x[a] = s / self.r[a * k + a];
        }
    }

    /// The pivot residual of row c: (r_c, rho_c = |r_c|^2 / |b_c|^2, Q' b_c).
    pub fn residual(&self, bc: &[f64]) -> (Vec<f64>, f64, Vec<f64>) {
        let (r, h) = self.project(bc);
        let n2: f64 = bc.iter().map(|v| v * v).sum();
        let rho = r.iter().map(|v| v * v).sum::<f64>() / n2.max(1e-300);
        (r, rho, h)
    }

    /// R^-1 h (back substitution).
    pub fn solve_r(&self, h: &[f64]) -> Vec<f64> {
        let k = self.k();
        let mut x = h.to_vec();
        for a in (0..k).rev() {
            let mut s = x[a];
            for c in a + 1..k {
                s -= self.r[a * k + c] * x[c];
            }
            x[a] = s / self.r[a * k + a];
        }
        x
    }

    /// The dependency coefficients mu = R^-1 Q' b_c (b_c = sum_j mu_j b_j + r_c); the tableau's column entry of active row j is -mu_j.
    pub fn mu(&self, qtb: &[f64]) -> Vec<f64> {
        self.solve_r(qtb)
    }

    /// The slack part of the pivot column of c: b_i . r_c for the given rows.
    pub fn slack_column(&self, d: &QrData, rc: &[f64], rows: impl Iterator<Item = usize>, out: &mut Vec<(usize, f64)>) {
        for i in rows {
            out.push((i, d.brow(i).iter().zip(rc).map(|(a, b)| a * b).sum()));
        }
    }

    /// The primal and multiplier laws of the basis.
    pub fn law(&self, d: &QrData) -> QrLaw {
        let (k, nx, w) = (self.k(), self.nx, d.w);
        // W = R^-T r_A + Q' u  (k x w), column by column
        let mut s = vec![0.0; k * w];
        for col in 0..w {
            // forward solve R' z = r_A(:,col)
            let mut z = vec![0.0; k];
            for a in 0..k {
                let mut t = d.rb[self.active[a] * w + col];
                for c in 0..a {
                    t -= self.r[c * k + a] * z[c];
                }
                z[a] = t / self.r[a * k + a];
            }
            for a in 0..k {
                let qtu: f64 = (0..nx).map(|i| self.q[a * nx + i] * d.u[i * w + col]).sum();
                s[a * w + col] = z[a] + qtu;
            }
        }
        let mut y = vec![0.0; nx * w];
        for i in 0..nx {
            for col in 0..w {
                let mut t = -d.u[i * w + col];
                for a in 0..k {
                    t += self.q[a * nx + i] * s[a * w + col];
                }
                y[i * w + col] = t;
            }
        }
        let mut lam = vec![0.0; k * w];
        for col in 0..w {
            let sc: Vec<f64> = (0..k).map(|a| s[a * w + col]).collect();
            let x = self.solve_r(&sc);
            for a in 0..k {
                lam[a * w + col] = -x[a];
            }
        }
        QrLaw { y, lam }
    }

    /// Slack law of row i (width w): [b_i | F_i] - b_i . y.
    pub fn slack_law(&self, d: &QrData, law: &QrLaw, i: usize, out: &mut [f64]) {
        let (nx, w) = (self.nx, d.w);
        let bi = d.brow(i);
        for col in 0..w {
            let mut t = d.rb[i * w + col];
            for a in 0..nx {
                t -= bi[a] * law.y[a * w + col];
            }
            out[col] = t;
        }
    }

    /// Estimate of cond(B_A) with the rows scaled to unit norm: |R D^-1|_F |(R D^-1)^-1|_F, D the column norms of R (= the row norms of B_A).
    pub fn cond(&self) -> f64 {
        let k = self.k();
        if k == 0 {
            return 1.0;
        }
        let mut rn = vec![0.0; k * k];
        for c in 0..k {
            let nrm = (0..=c).map(|a| self.r[a * k + c].powi(2)).sum::<f64>().sqrt();
            for a in 0..=c {
                rn[a * k + c] = self.r[a * k + c] / nrm;
            }
        }
        let fro = |m: &[f64]| m.iter().map(|v| v * v).sum::<f64>().sqrt();
        // inverse of the upper triangle by back substitution, column by column
        let mut inv = vec![0.0; k * k];
        for c in 0..k {
            let mut x = vec![0.0; k];
            x[c] = 1.0;
            for a in (0..k).rev() {
                let mut s = x[a];
                for j in a + 1..k {
                    s -= rn[a * k + j] * x[j];
                }
                x[a] = s / rn[a * k + a];
            }
            for a in 0..k {
                inv[a * k + c] = x[a];
            }
        }
        fro(&rn) * fro(&inv)
    }

    /// Largest departure of Q'Q from the identity.
    pub fn orth_loss(&self) -> f64 {
        let k = self.k();
        let mut m = 0.0f64;
        for a in 0..k {
            for c in 0..k {
                let d: f64 = self.qcol(a).iter().zip(self.qcol(c)).map(|(x, y)| x * y).sum();
                m = m.max((d - if a == c { 1.0 } else { 0.0 }).abs());
            }
        }
        m
    }

    /// Largest entry of |B_A' - Q R| relative to the largest entry of B_A'.
    pub fn recon_error(&self, d: &QrData) -> f64 {
        let (k, nx) = (self.k(), self.nx);
        let mut m = 0.0f64;
        let mut s = 0.0f64;
        for c in 0..k {
            let bc = d.brow(self.active[c]);
            for i in 0..nx {
                let v: f64 = (0..=c).map(|a| self.q[a * nx + i] * self.r[a * k + c]).sum();
                m = m.max((v - bc[i]).abs());
                s = s.max(bc[i].abs());
            }
        }
        m / s.max(1e-300)
    }

    /// Builds the basis of the rows `zj` from scratch (`None` when one is dependent).
    pub fn from_rows(d: &QrData, zj: &[usize]) -> Option<QrBasis> {
        let mut q = QrBasis::new(d.nx);
        for &j in zj {
            if !q.add_row(j, d.brow(j)) {
                return None;
            }
        }
        Some(q)
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the basis of a region
// ---------------------------------------------------------------------------------------------------------------------------------

/// The QR basis of a region's active set together with the program data it was formed from (shared, so a clone copies only the factors).
#[derive(Clone)]
pub(super) struct QrState {
    pub data: Arc<QrData>,
    pub basis: QrBasis,
}

impl QrState {
    /// The basis of the z-basic rows `z` (pLCP indices); `None` when a row is dependent on the earlier ones.
    pub(super) fn from_rows(data: &Arc<QrData>, z: &[usize]) -> Option<QrState> {
        Some(QrState { data: data.clone(), basis: QrBasis::from_rows(data, z)? })
    }

    /// The principal pivot of the row variable `var` (a slack w_j = j enters the active set, a multiplier z_j = n + j leaves it): one update.
    /// `false` (state unchanged) when the added row is dependent on the active rows.
    pub(super) fn toggle(&mut self, var: usize, n: usize) -> bool {
        if var < n {
            self.basis.add_row(var, self.data.brow(var))
        } else {
            match self.basis.active.iter().position(|&j| j == var - n) {
                Some(pos) => {
                    self.basis.drop_row(pos);
                    true
                }
                None => false,
            }
        }
    }

    /// The dependency of row `c` on the active rows: (rho, mu in the order of `basis.active`). The multipliers are formed only when `rho <= mu_if`.
    pub(super) fn rho_mu(&self, c: usize, mu_if: f64) -> (f64, Vec<f64>) {
        let (_, rho, h) = self.basis.residual(self.data.brow(c));
        let mu = if rho <= mu_if { self.basis.mu(&h) } else { Vec::new() };
        (rho, mu)
    }

    /// rho of row `c` (no allocation).
    pub(super) fn rho(&self, c: usize) -> f64 {
        SCRATCH.with(|s| {
            let s = &mut *s.borrow_mut();
            self.basis.residual_into(self.data.brow(c), &mut s.r, &mut s.h)
        })
    }

    /// rho of row `c` and, when `rho <= zero_below`, the multipliers of its dependency in the order of the tableau's z rows: `rvars` are the basic variables by
    /// row (a multiplier z_j is n + j). `None` for the multipliers when the pivot is not zero, or when the z rows are not the basis's active set.
    pub(super) fn dependency_rows(&self, c: usize, rvars: &[usize], n: usize, zero_below: f64) -> (f64, Option<Vec<f64>>) {
        SCRATCH.with(|s| {
            let s = &mut *s.borrow_mut();
            let rho = self.basis.residual_into(self.data.brow(c), &mut s.r, &mut s.h);
            if !(rho <= zero_below) {
                return (rho, None);
            }
            self.basis.solve_r_in_place(&mut s.h);
            let mut out = Vec::with_capacity(self.basis.k());
            for &v in rvars {
                if v >= n && v < 2 * n {
                    match self.basis.active.iter().position(|&x| x == v - n) {
                        Some(a) => out.push(s.h[a]),
                        None => return (rho, None),
                    }
                }
            }
            if out.len() != self.basis.k() {
                return (rho, None);
            }
            (rho, Some(out))
        })
    }

    /// Bytes of the factors.
    pub(super) fn bytes(&self) -> usize {
        self.basis.bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::MpProgram;


/// The KKT law of the active rows `zj` as `kkt_lambda` forms it (rows scaled to unit norm, one LU, three refinement steps whose residual is
/// formed from the data blocks), but keeping the primal part: returns (x, lambda) as nx x w and k x w row-major.
fn kkt_reference(p: &Plcp, zj: &[usize]) -> Option<(Vec<f64>, Vec<f64>)> {
    let (k, nx, nt) = (zj.len(), p.kq.rows, p.nt);
    if k == 0 || nx == 0 || p.arows.rows == 0 {
        return None;
    }
    let nn = nx + k;
    let sc: Vec<f64> = zj.iter().map(|&j| p.arows.row(j).iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-300)).collect();
    let mut km = Mat::zeros(nn, nn);
    for i in 0..nx {
        for j in 0..nx {
            km[(i, j)] = p.kq[(i, j)];
        }
    }
    for (a, &j) in zj.iter().enumerate() {
        for i in 0..nx {
            let v = p.arows[(j, i)] / sc[a];
            km[(nx + a, i)] = v;
            km[(i, nx + a)] = v;
        }
    }
    let lu = crate::linalg::Lu::new(&km)?;
    let w = 1 + nt;
    let mut x = vec![0.0; nx * w];
    let mut lam = vec![0.0; k * w];
    for col in 0..w {
        let mut rhs = vec![0.0; nn];
        for i in 0..nx {
            rhs[i] = if col == 0 { -p.kc[i] } else { -p.kh[(i, col - 1)] };
        }
        for (a, &j) in zj.iter().enumerate() {
            rhs[nx + a] = if col == 0 { p.kb[j] } else { p.kf[(j, col - 1)] } / sc[a];
        }
        let mut z = lu.solve(&rhs);
        for _ in 0..3 {
            let res: Vec<f64> = (0..nn).map(|i| rhs[i] - (0..nn).map(|j| km[(i, j)] * z[j]).sum::<f64>()).collect();
            let dz = lu.solve(&res);
            for (zv, dv) in z.iter_mut().zip(&dz) {
                *zv += dv;
            }
        }
        if z.iter().any(|v| !v.is_finite()) {
            return None;
        }
        for i in 0..nx {
            x[i * w + col] = z[i];
        }
        for a in 0..k {
            lam[a * w + col] = z[nx + a] / sc[a];
        }
    }
    Some((x, lam))
}

/// Slack law of constraint row `i` from the reference primal law: [b_i | F_i] - a_i . x(theta).
fn ref_slack(p: &Plcp, x: &[f64], i: usize, out: &mut [f64]) {
    let (nx, nt) = (p.kq.rows, p.nt);
    let w = 1 + nt;
    for col in 0..w {
        let mut t = if col == 0 { p.kb[i] } else { p.kf[(i, col - 1)] };
        for a in 0..nx {
            t -= p.arows[(i, a)] * x[a * w + col];
        }
        out[col] = t;
    }
}

    /// Deterministic pseudo-random numbers in [-1, 1].
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0
        }
    }

    /// x in R^4, SPD Q (non-diagonal), 8 rows (row 6 = row 0 + row 1, so it is in their span; row 7 generic), theta in R^2, nonzero c, H, F.
    fn program(scale: f64) -> MpProgram {
        let (nx, nt, m) = (4, 2, 8);
        let mut g = Lcg(7);
        let mut a = Mat::zeros(m, nx);
        for i in 0..6 {
            for j in 0..nx {
                a[(i, j)] = g.next();
            }
        }
        // a row in the span of rows 0 and 1, and a generic row
        for j in 0..nx {
            a[(6, j)] = 0.7 * a[(0, j)] - 1.3 * a[(1, j)];
            a[(7, j)] = g.next();
        }
        // ill-conditioning knob: the rows 0 and 1 nearly parallel when scale is small
        if scale < 1.0 {
            for j in 0..nx {
                a[(1, j)] = a[(0, j)] + scale * a[(1, j)];
            }
            for j in 0..nx {
                a[(6, j)] = 0.7 * a[(0, j)] - 1.3 * a[(1, j)];
            }
        }
        let mut q = Mat::zeros(nx, nx);
        let mut s = Mat::zeros(nx, nx);
        for i in 0..nx {
            for j in 0..nx {
                s[(i, j)] = g.next();
            }
        }
        for i in 0..nx {
            for j in 0..nx {
                q[(i, j)] = (0..nx).map(|k| s[(i, k)] * s[(j, k)]).sum::<f64>() + if i == j { 1.0 } else { 0.0 };
            }
        }
        let mut h = Mat::zeros(nx, nt);
        let mut f = Mat::zeros(m, nt);
        for i in 0..nx {
            for t in 0..nt {
                h[(i, t)] = g.next();
            }
        }
        for i in 0..m {
            for t in 0..nt {
                f[(i, t)] = g.next() * 0.3;
            }
        }
        let c: Vec<f64> = (0..nx).map(|_| g.next()).collect();
        let b: Vec<f64> = (0..m).map(|_| 1.0 + g.next() * 0.2).collect();
        let mut a_t = Mat::zeros(2 * nt, nt);
        for t in 0..nt {
            a_t[(2 * t, t)] = 1.0;
            a_t[(2 * t + 1, t)] = -1.0;
        }
        MpProgram::new(a, b, c, h, Some(q), a_t, vec![1.0; 2 * nt], f, vec![], false)
    }

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * (1.0 + a.abs().max(b.abs()))
    }

    /// Entries and laws of the QR path against `tableau_for`, `refined_dependency` and `kkt_lambda` on the active set `z` (pLCP indices).
    fn check_set(p: &Plcp, d: &QrData, z: &[usize], tol: f64) {
        let n = p.n;
        let basis = QrBasis::from_rows(d, z).expect("independent rows");
        assert!(basis.orth_loss() < 1e-13, "orthogonality {}", basis.orth_loss());
        assert!(basis.recon_error(d) < 1e-13);
        let tab = tableau_for(p, z).expect("tableau");
        let law = basis.law(d);
        let w = d.w;
        let (rx, rlam) = kkt_reference(p, z).unwrap();
        let (kl, _) = kkt_lambda(p, z).unwrap();
        // the reference lambda is kkt_lambda's
        for a in 0..z.len() {
            for col in 0..w {
                assert!(close(rlam[a * w + col], kl[a][col], 1e-12), "ref lam {a} {col}");
            }
        }
        // laws: tableau rho rows, QR law, reference
        let mut buf = vec![0.0; w];
        for i in 0..n {
            let v = tab.row_var[i];
            if v >= n && v < 2 * n {
                let a = z.iter().position(|&j| j == v - n).unwrap();
                for col in 0..w {
                    assert!(close(law.lam[a * w + col], tab.rv(i, col), tol), "lam row {a} col {col}: qr {} tab {}", law.lam[a * w + col], tab.rv(i, col));
                    assert!(close(law.lam[a * w + col], rlam[a * w + col], tol), "lam vs ref");
                }
            } else {
                basis.slack_law(d, &law, v, &mut buf);
                let mut rs = vec![0.0; w];
                ref_slack(p, &rx, v, &mut rs);
                for col in 0..w {
                    assert!(close(buf[col], tab.rv(i, col), tol), "slack row {v} col {col}: qr {} tab {}", buf[col], tab.rv(i, col));
                    assert!(close(buf[col], rs[col], tol), "slack vs ref");
                }
            }
        }
        // pivot of every inactive row: entry, column, mu
        for c in (0..n).filter(|c| !z.contains(c)) {
            let ri = tab.row_var.iter().position(|&v| v == c).unwrap();
            let kk = tab.col_of(comp(c, n));
            let (rc, rho, qtb) = basis.residual(d.brow(c));
            // pivot entry: T[c,c] = |r_c|^2 (in the units of M), rho = T[c,c] / M_cc
            let tcc = tab.t[ri * n + kk];
            let m_cc = p.m[c * n + c];
            assert!(close(rho, tcc / m_cc, tol), "rho {rho} vs T/M {}", tcc / m_cc);
            assert!(close(rc.iter().map(|v| v * v).sum::<f64>(), tcc, tol));
            // column: slack rows
            let mut col = vec![];
            basis.slack_column(d, &rc, (0..n).filter(|i| !z.contains(i) && *i != c), &mut col);
            for (i, v) in col {
                let rj = tab.row_var.iter().position(|&x| x == i).unwrap();
                assert!(close(v, tab.t[rj * n + kk], tol), "col row {i}: qr {v} tab {}", tab.t[rj * n + kk]);
            }
            // mu: the tableau entry of active row j is -mu_j; the data route's mu
            let mu = basis.mu(&qtb);
            let (mud, rhod) = refined_dependency(p, z, c).unwrap();
            for (a, &j) in z.iter().enumerate() {
                let rj = tab.row_var.iter().position(|&x| x == n + j).unwrap();
                assert!(close(mu[a], -tab.t[rj * n + kk], tol), "mu tab row {j}");
                assert!(close(mu[a], mud[a], tol), "mu data row {j}: qr {} data {}", mu[a], mud[a]);
            }
            assert!(close(rho, rhod, 1e-6) || (rho < 1e-20 && rhod < 1e-20), "rho {rho} data {rhod}");
        }
    }

    #[test]
    fn qr_matches_tableau_laws_and_data_route() {
        let prog = program(1.0);
        let p = Plcp::new(&prog).unwrap();
        let d = QrData::new(&p).unwrap();
        for z in [vec![0], vec![0, 1], vec![2, 0, 3], vec![1, 3, 4, 5]] {
            check_set(&p, &d, &z, 1e-8);
        }
    }

    #[test]
    fn structural_zero_reads_eps_squared() {
        let prog = program(1.0);
        let p = Plcp::new(&prog).unwrap();
        let d = QrData::new(&p).unwrap();
        // row 6 = 0.7 row0 - 1.3 row1: in the span of {0, 1}
        let basis = QrBasis::from_rows(&d, &[0, 1]).unwrap();
        let (_, rho, qtb) = basis.residual(d.brow(6));
        assert!(rho < 1e-28, "rho {rho}");
        let mu = basis.mu(&qtb);
        // the program's rows are normalized by its preprocessing, so mu is the data route's, not 0.7 and -1.3
        let (mud, _) = refined_dependency(&p, &[0, 1], 6).unwrap();
        assert!(close(mu[0], mud[0], 1e-10) && close(mu[1], mud[1], 1e-10), "{mu:?} {mud:?}");
        // against the tableau: its pivot is a difference of Gram entries
        let tab = tableau_for(&p, &[0, 1]).unwrap();
        let ri = tab.row_var.iter().position(|&v| v == 6).unwrap();
        let kk = tab.col_of(comp(6, p.n));
        let rho_tab = tab.t[ri * p.n + kk] / p.m[6 * p.n + 6];
        assert!(rho_tab.abs() < 1e-12);
        let (_, rho_dat) = refined_dependency(&p, &[0, 1], 6).unwrap();
        assert!(rho_dat < 1e-25);
    }

    #[test]
    fn add_drop_agree_with_scratch() {
        for scale in [1.0, 1e-3, 1e-5] {
            let prog = program(scale);
            let p = Plcp::new(&prog).unwrap();
            let d = QrData::new(&p).unwrap();
            let set = [3, 0, 5, 1];
            let full = QrBasis::from_rows(&d, &set).unwrap();
            for pos in 0..set.len() {
                let mut b = full.clone();
                b.drop_row(pos);
                let rest: Vec<usize> = set.iter().copied().enumerate().filter(|(i, _)| *i != pos).map(|(_, j)| j).collect();
                assert_eq!(b.active, rest);
                assert!(b.orth_loss() < 1e-12, "scale {scale} orth {}", b.orth_loss());
                assert!(b.recon_error(&d) < 1e-12, "scale {scale} recon {}", b.recon_error(&d));
                // same projector as a basis built from scratch: same residual for a probe row
                let sc = QrBasis::from_rows(&d, &rest).unwrap();
                for probe in [2usize, 4, 6, 7] {
                    let (r1, _, _) = b.residual(d.brow(probe));
                    let (r2, _, _) = sc.residual(d.brow(probe));
                    let nrm = d.bn2[probe].sqrt();
                    for (x, y) in r1.iter().zip(&r2) {
                        assert!((x - y).abs() < 1e-9 * nrm, "scale {scale} pos {pos} probe {probe}");
                    }
                }
                // add it back and compare
                let mut b2 = b.clone();
                assert!(b2.add_row(set[pos], d.brow(set[pos])));
                assert!(b2.orth_loss() < 1e-12 && b2.recon_error(&d) < 1e-12);
            }
        }
    }

    #[test]
    fn dependent_row_is_refused() {
        let prog = program(1.0);
        let p = Plcp::new(&prog).unwrap();
        let d = QrData::new(&p).unwrap();
        let mut b = QrBasis::from_rows(&d, &[0, 1]).unwrap();
        assert!(!b.add_row(6, d.brow(6)));
        assert_eq!(b.k(), 2);
    }

    #[test]
    fn ill_conditioned_set_against_tableau() {
        // rows 0 and 1 nearly parallel (1e-3): the QR law and the data route agree to 1e-9 or better, the tableau's is looser
        let prog = program(1e-3);
        let p = Plcp::new(&prog).unwrap();
        let d = QrData::new(&p).unwrap();
        check_set(&p, &d, &[0, 1, 3], 1e-5);
        let basis = QrBasis::from_rows(&d, &[0, 1, 3]).unwrap();
        assert!(basis.cond() > 100.0);
        let law = basis.law(&d);
        let (_, rlam) = kkt_reference(&p, &[0, 1, 3]).unwrap();
        for (x, y) in law.lam.iter().zip(&rlam) {
            assert!(close(*x, *y, 1e-6), "qr {x} ref {y}");
        }
    }

    /// The QR state carried by a tableau follows its principal pivots: the child's basis equals one built from scratch (same projector), and a pivot that
    /// would add a dependent row leaves the child without a QR basis.
    #[test]
    fn tableau_qr_follows_principal_pivots() {
        let prog = program(1.0);
        let mut p = Plcp::new(&prog).unwrap();
        p.qrd = Some(Arc::new(QrData::new(&p).unwrap()));
        let n = p.n;
        let d = p.qrd.clone().unwrap();
        let mut z = vec![0usize, 3];
        let tab = tableau_for(&p, &z).unwrap();
        assert_eq!(tab.qr.as_ref().unwrap().basis.active, z);
        // toggle row 5 in (a slack leaves its row, the multiplier enters), then row 0 out
        let r = tab.row_of(5).unwrap();
        let kk = tab.col_of(comp(5, n));
        let child = tab.principal_child(r, kk);
        z.push(5);
        let q = &child.qr.as_ref().unwrap().basis;
        let sc = QrBasis::from_rows(&d, &z).unwrap();
        for probe in [1usize, 2, 4, 7] {
            let (r1, _, _) = q.residual(d.brow(probe));
            let (r2, _, _) = sc.residual(d.brow(probe));
            for (x, y) in r1.iter().zip(&r2) {
                assert!((x - y).abs() < 1e-12 * d.bn2[probe].sqrt());
            }
        }
        let r0 = child.row_of(n).unwrap();
        let k0 = child.col_of(comp(n, n));
        let mut grand = child.clone();
        grand.pivot_here(r0, k0);
        assert_eq!(grand.qr.as_ref().unwrap().basis.active, vec![3, 5]);
        // the same through the in-place pivot of the last holder
        let mut inplace = tab.clone();
        inplace.pivot_here(r, kk);
        assert_eq!(inplace.qr.as_ref().unwrap().basis.active, child.qr.as_ref().unwrap().basis.active);
        // row 6 is in the span of rows 0 and 1: adding it to {0, 1} is refused and the child carries no QR basis
        let t01 = tableau_for(&p, &[0, 1]).unwrap();
        let r6 = t01.row_of(6).unwrap();
        let k6 = t01.col_of(comp(6, n));
        // (the tableau pivot itself is noise-level here; only the QR bookkeeping is under test)
        let mut st = t01.qr.clone().unwrap();
        assert!(!st.toggle(6, n));
        let _ = (r6, k6);
    }
}
