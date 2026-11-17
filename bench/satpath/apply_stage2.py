"""One-off: applies the stage 2 edits (circuit cache, residual certification) to src/algorithms (run from ppopt_rs). The counters, switches and
SatLu fields of mplcp_sat.rs were edited in place before; this appends bench/satpath/tail.rs.tmp and wires mplcp.rs and mplcp_decide.rs."""
f = 'src/algorithms/mplcp_sat.rs'
s = open(f).read()
assert 'pub(crate) fn certify' not in s
open(f, 'w').write(s + '\n' + open('bench/satpath/tail.rs.tmp').read())

f = 'src/algorithms/mplcp.rs'
s = open(f).read()
s = s.replace('    qrd: Option<std::sync::Arc<qr::QrData>>,\n}', '    qrd: Option<std::sync::Arc<qr::QrData>>,\n    /// circuits of the saturated path (`mplcp_sat.rs`, stage 2), by the key of A + {c}\n    circ: std::sync::Mutex<sat::Circuits>,\n}', 1)
assert s.count('qrd: None }') == 3
s = s.replace('qrd: None }', 'qrd: None, circ: Default::default() }')
a = '        let rin = sat::RegionIn { epoch, alen: ac.alen, nx: p.arows.cols, active_rows: &rows };\n        let fin = sat::FacetIn { ac: p.arows.row(var), ujj: &ujj, tab_mu: &tab_mu };'
assert a in s
s = s.replace(a, '        let idx = || zr.iter().map(|&i| tab.rvar(i) - n).collect::<Vec<usize>>();\n        let rin = sat::RegionIn { epoch, alen: ac.alen, nx: p.arows.cols, active_rows: &rows, active_idx: &idx, circ: &p.circ };\n        let fin = sat::FacetIn { ac: p.arows.row(var), c: var, key: ac.key ^ sn.z(p.ineq[var]), ujj: &ujj, tab_mu: &tab_mu };')
s = s.replace('pub use sat::{set_mode as set_sat_mode,', 'pub use sat::{set_stage2 as set_sat_stage2, set_stress as set_sat_stress, set_mode as set_sat_mode,')
open(f, 'w').write(s)

f = 'src/algorithms/mplcp_decide.rs'
s = open(f).read()
s = s.replace('    if let Some(c) = std::env::var("MPLCP_SATCOND")', '    if let Some(m) = std::env::var("MPLCP_SATSTAGE2").ok().and_then(|v| v.parse::<u8>().ok()) {\n        super::sat::set_stage2(m);\n    }\n    if let Some(x) = std::env::var("MPLCP_SATSTRESS").ok().and_then(|v| v.parse::<f64>().ok()) {\n        super::sat::set_stress(x);\n    }\n    if let Some(c) = std::env::var("MPLCP_SATCOND")', 1)
open(f, 'w').write(s)
