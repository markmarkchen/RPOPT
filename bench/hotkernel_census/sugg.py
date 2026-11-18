#!/usr/bin/env python3
"""Catalogue of exact restructurings per hot spot. `fix_of(key)` maps one attributed (file, line, function, caller) key to a fix id;
`FIXES[id]` = (name, what it does, why it is exact, skill sections of rust-code-optimization, assumed cut of the spot's instructions, shared?).
The assumed cut is an ESTIMATE (a judgement from the loop shape, not a measurement); the ceiling in the tables is share * cut."""
import re

# skill sections: 1 profile, 2 data types and layout, 3 memory allocation, 4 hot kernels, 5 SIMD, 7 compiler
FIXES = {
    "CL1": ("clip: classify each vertex against the new plane (mplcp_build.rs 1376-1390)",
            "SoA vertex coordinates (x_k[v]) so the dot over k runs 4 vertices per ymm lane with the per-vertex k order unchanged; write `outs`/`ins` indices unconditionally and advance the counts by the predicate (`outs[no] = v; no += (s > tol) as usize`); the tight-bit OR as a mask select.",
            "per-vertex arithmetic and order identical (no reassociation), only the control flow changes", "4 (branch-free selects), 2 (SoA), 5 (SIMD without reassociation)", 0.40),
    "CL2": ("clip: compaction of the kept vertices (1394-1406)",
            "Fuse with CL1 into one pass that stores every vertex at `npts[k]` and advances k by `keep`; `onp` the same; `with_capacity` once so the stores need no push check.",
            "same kept vertices in the same order", "4 (branch-free, fewer passes), 3 (no push growth check)", 0.40),
    "CL3": ("clip: pair loop over (inside, outside) vertices, interpolation (1414-1432)",
            "Gather `tight[w]` of the outside vertices into one contiguous array, filter the pairs with the popcount test by compaction (branch-free), then interpolate only the accepted pairs; vertices padded to a power-of-two width so the lerp is one ymm op per vertex (N = 4) or two (N = 5), lanes independent.",
            "same pairs in the same order, the lerp is per coordinate", "4 (branch-free), 2 (padding), 5 (SIMD without reassociation)", 0.30),
    "CL5": ("clip: duplicate scan over the new vertices (1435-1465)",
            "`max_k |q_k - p_k| <= tol` is `all_k |q_k - p_k| <= tol` for non-NaN: one packed compare and a movemask per candidate instead of a scalar max chain; coordinate 0 of the candidates in a contiguous array as a first reject; a bucket by the rounded first coordinate keeps the scan order (first match wins) by scanning only the matching bucket's indices in increasing order.",
            "the test is a conjunction; the bucket only skips candidates that cannot match", "4 (branch-free select, dedup), 2 (layout), 5", 0.35),
    "CL6": ("clip: bounds and the final row check (1480-1520)",
            "cur_lo/cur_hi folded into the compaction pass (one pass fewer); the `smin` dot per (row, vertex) vectorised across vertices from the SoA layout, min over vertices is exact.",
            "per-vertex dots unchanged; min/max are order independent for non-NaN", "5 (SIMD without reassociation), 4 (fewer passes)", 0.45),
    "CL7": ("clip: per-call wrapper, ten Vec moves and the 2^N box start (1271-1284, 1300-1317)",
            "Keep one persistent `ClipOwned` in the caller and pass `&mut` (no field-by-field moves in and out); precompute the 2^N box vertices and their tight bits per (lo, hi, m) once per region.",
            "same buffers contents after `clear`", "3 (caller-owned scratch), 4 (hoisting)", 0.60),
    "LP1": ("LP pricing: dotn over each row, score, select chains (lp_rev.rs 281-332)",
            "Keep a transposed copy of `rows` (rowsT[k*m + j]) and run the four partial sums s0..s3 with lanes = rows (4 rows per ymm), then the same combine (s0+s1)+(s2+s3) per lane; the flag select for basic rows and the 4 running minima become lane blends.",
            "per row the products and the sum order are the ones of `dotn`", "2 (SoA, lanes = items), 5 (SIMD without reassociation), 4", 0.50),
    "LP2": ("LP basis update: ftran, pivot, ratio test, merge (lp_rev.rs 340-375, 500-535, 630-661)",
            "N is compile-time already; pad the N-vectors to 8 lanes (N = 7 or 8) so each column update is one ymm pair with no scalar remainder; hoist the `leave` select out of the column loop (a blend with a precomputed lane mask).",
            "lanes are independent, padding lanes unused", "2 (padding), 5, 4 (compile-time sizes)", 0.25),
    "LP3": ("LP certificate / farkas sums over the basis rows (lp_core.rs 470-490, lp_rev.rs 800-823)",
            "Loop interchange: accumulate s_k, sa_k for all k in one pass over the basis rows (rows contiguous, k as the lane axis) instead of one strided column walk per k; per k the terms are added in the same q order, so the sums are identical; `is_eq(i)` as a precomputed mask.",
            "per-k sum order unchanged", "4 (loop order, branch-free select), 5", 0.50),
    "BX1": ("box chain: ratio test on column li (boxlp.rs 796-826)",
            "Pass 1 already compacts candidates without a branch; fuse pass 2 into a vector min over `s/-r` for the rows where r < -1e-11 (division is packed, `tt < bt - tol` is evaluated per lane against the running best, a lane-wise running argmin with the original tie rule applied once at the end); `sc.cand.resize` outside the loop.",
            "the same tt per row; the tie rule (bland, tolerance) is applied to the same candidate order", "4 (branch-free select, hoisting), 5", 0.35),
    "BX2": ("box chain: rank-one update of R (boxlp.rs 840-865)",
            "Rows are contiguous per column already; remaining cost is the n-1 columns times m rows with a `rjl != 0` blend. Pad m up to a multiple of 4 in the R/rl/cv buffers (scratch only) so the update has no scalar remainder and no bounds checks (`chunks_exact(4)`); compute `cv` once per pivot into the padded buffer.",
            "padding rows never read back", "2 (layout), 4 (bounds checks), 5", 0.30),
    "BX3": ("box chain: update of W and y after the pivot (boxlp.rs 866-880)",
            "W is n x n row-major with a per-row `wl != 0` branch; make it a branch-free blend over fixed-width rows (n <= 12: pad the row stride to 8 or 16) and drop the per-row zero test when the row update is a no-op for wl = 0 only if -0.0 is preserved by the select (keep the select).",
            "select keeps old value bitwise", "4 (branch-free), 2 (stride), 5", 0.30),
    "BX4": ("box chain: certify, slacks of all rows `f[j] - dot(row_j, x)` (boxlp.rs 640-700, linalg::dot)",
            "m dots of length n with a serial chain per dot (about 4 cycles per add). Transpose A once per region (columns contiguous), then compute the m slacks as n axpys over a slack vector with lanes = rows: each row still adds a_jq * x_q in q order starting from 0.0, so the sum is bitwise the serial `dot`.",
            "per row the same sequence of mul and add (no FMA, no reassociation)", "2 (SoA), 5 (SIMD without reassociation), 4 (dependency chain)", 0.55),
    "BX5": ("box chain: fill_r, R = A W scatter (boxlp.rs 455-472)",
            "Scatter `r[q*m + j]` is a stride-m store per element; loop over q outermost with a gather-free contiguous column of A^T (A transposed once per region) so the store is contiguous and the `aq == 0.0` skip stays as a select on the whole column product.",
            "per element the same terms in the same order j, then w-row order", "2 (layout), 4 (loop order), 5", 0.40),
    "BX6": ("box chain: per-direction driver (boxlp.rs 985-1000)",
            "Copies of `sc.x` into `pts` and bookkeeping per direction; reuse caller buffers (`copy_from_slice` already); remaining cost is the library-inlined slice code, so hoist the bounds with one re-slice per direction.",
            "no arithmetic change", "4 (bounds checks)", 0.20),
    "UH1": ("unique_hyperplane_flags: all-pairs row comparison (utils.rs 140-170)",
            "Sort the row indices by f once; for row p only the rows with |f[q] - f[p]| <= tol(1 + |f[p]|) can match, and the test is an existence test, so scanning only that window (binary search) gives the same boolean. `Mat::row` slicing replaced by `chunks_exact(cols)`.",
            "existence test: the set of candidate q is unchanged, the order is irrelevant", "4 (dedup, hoisting), 2", 0.70),
    "BR1": ("build_region: Chebyshev-centre check, collect and dots per row (mplcp_build.rs 940-1000)",
            "`q` collected into a fresh Vec per candidate row: use a stack array / reused scratch (n <= 12); the `inside` loop is `dot` per row of el with a serial chain: lanes = rows from a transposed copy of el (as BX4).",
            "same arithmetic per row", "3 (allocation), 5, 4 (dependency chain)", 0.40),
    "PB1": ("propagate_box: sign branch per entry (mpqp_utils.rs 560-600)",
            "The `a > 0 / a < 0 / continue` branch (mispredicted 14% in the census) as a select: t = select(a > 0, a*lo, select(a < 0, a*hi, 0.0)); the product is computed on both arms and discarded, `ninf` counts only entries with a != 0 through the same masks; s never becomes -0.0 (it starts at +0.0), so adding the skipped 0.0 is a no-op.",
            "bitwise equal for finite and infinite bounds because the select picks the same product", "4 (branch-free select)", 0.40),
    "TAB1": ("Tab::pivot_measure: sqrt and divide per row (mplcp.rs 640-662)",
            "Already branch-free (nbr_fast bit 8). Precompute the clamped diagonal `max(p.m[v*n+v], 1e-300)` per variable once per Plcp (one array read per row instead of an indexed load plus max); sqrt/div stay (exact).",
            "same operands", "4 (hoisting)", 0.30),
    "ADJ1": ("adjacent: per-row law row dot and vanish test (mplcp.rs 3690-3720)",
            "Rows are gathered through `law_row` (a copy when the row is a multiplier row); precompute the contiguous law-row block once per tableau; `dotk::<NT>` compile-time already.",
            "same dot order", "2 (layout), 4", 0.25),
    "TEST1": ("daqp test_set: scale loops over the columns (pdaqp.rs 655-690)",
            "Fuse the three column passes (`c *= s`, `rhs *= s`, zeroing of the active entries) into one pass; the zero-assignments are stores of 0.0 that can be done by the scaling select.",
            "same values", "4 (fewer passes)", 0.30),
    "SETUP1": ("min_eigenvalue_sym via nalgebra SymmetricEigen, once per solve (linalg.rs 600-607; program.rs 1396)",
            "Shared setup: compute once per `MpProgram` (cache in the program) instead of once per solve; the dense eigensolver allocates. Shared by every solver, so it lowers both sides of the ratio.",
            "same value, computed once", "3 (allocation), 1 (remove repeated setup)", 0.90),
    "LEX1": ("mplp_lex: facet matrix built from cloned row vectors (mplp_lex.rs 742)",
            "`Mat::from_rows(&facets.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>())` clones every normal then copies it again into the Mat: write the rows straight into one flat buffer with capacity reserved.",
            "same matrix", "3 (allocation)", 0.50),
    "LU1": ("Lu::solve_into forward and back substitution (linalg.rs 445-463)",
            "Serial dependence chain per row; for several right-hand sides at once (callers solve one rhs at a time) nothing to share. Only bounds checks: re-slice `self.lu[i*n..i*n+i]` once per row and use `zip`.",
            "same order of subtraction", "4 (bounds checks)", 0.20),
    "ALLOC1": ("allocation: malloc, free, realloc (_int_malloc ...)",
            "Remaining per-call Vec growth in the clip, region build and facet code; caller-owned scratch with `clear()` (alloc-cut already took the largest sites).",
            "no arithmetic change", "3 (allocation)", 0.30),
    "HASH1": ("hashing: hashbrown insert/lookup",
            "Pre-size the sets (`with_capacity`) from the previous region's size; a cheaper hasher is exact for membership tests but the iteration order of a HashSet then changes, so only where the code never iterates.",
            "membership unchanged", "3 (capacity), 4", 0.20),
    "TLS1": ("thread-local access `LocalKey::with` inside loops",
            "Take the thread-local borrow once outside the loop and pass `&mut` scratch down.",
            "no arithmetic change", "3 (scratch ownership), 4 (hoisting)", 0.60),
    "OTHER": ("(no restructuring proposed for this spot)", "", "", "", 0.0),
}


def fix_of(k):
    f, ln, fn, caller = k["file"], k["line"], k["func"], k.get("caller", "")
    b = f.split("/")[-1]
    if b == "mplcp_build.rs" and fn.startswith("clip_body"):
        if ln in (1311, 1312, 1313, 1314, 1315, 1316): return "CL7"
        if 1376 <= ln <= 1390: return "CL1"
        if 1394 <= ln <= 1406: return "CL2"
        if 1414 <= ln <= 1432: return "CL3"
        if 1435 <= ln <= 1465: return "CL5"
        if 1480 <= ln <= 1520: return "CL6"
        return "CL3"
    if b == "mplcp_build.rs" and "clip_n" in fn: return "CL7"
    if b == "mplcp_build.rs" and 930 <= ln <= 1010: return "BR1"
    if b == "lp_rev.rs":
        if re.match(r"dotn|price|score|merge_lanes|dot_seq", fn): return "LP1"
        return "LP2"
    if b == "lp_core.rs" and 440 <= ln <= 500: return "LP3"
    if b == "boxlp.rs":
        if fn == "optimise" or fn.startswith("rpopt::boxlp::box_chain_cut"):
            if 790 <= ln <= 830: return "BX1"
            if 836 <= ln <= 866: return "BX2"
            if 866 <= ln <= 885: return "BX3"
        if fn.endswith("fill_r"): return "BX5"
        if fn == "certify": return "BX4"
        if fn.startswith("{closure"): return "BX6"
    if b == "linalg.rs" and fn == "dot":
        if caller.startswith("src/boxlp.rs"): return "BX4"
        if caller.startswith("src/algorithms/mplcp_build.rs"): return "BR1"
        return "OTHER"
    if b == "linalg.rs" and fn == "row":
        return "UH1" if caller.startswith("src/utils.rs") else ("BX4" if caller.startswith("src/boxlp") else "OTHER")
    if b == "utils.rs": return "UH1"
    if b == "mpqp_utils.rs" and "propagate_box" in fn: return "PB1"
    if b == "mplcp.rs" and "pivot_measure" in fn: return "TAB1"
    if b == "mplcp.rs" and fn.startswith("adj_rows"): return "ADJ1"
    if b == "pdaqp.rs" and fn == "test_set": return "TEST1"
    if b == "linalg.rs" and "min_eigenvalue_sym" in fn: return "SETUP1"
    if b == "mplp_lex.rs": return "LEX1"
    if b == "linalg.rs" and "solve_into" in fn: return "LU1"
    if f == "[lib]":
        if re.search(r"malloc|free|realloc|calloc", fn): return "ALLOC1"
        if "hashbrown" in fn: return "HASH1"
        if "LocalKey" in fn: return "TLS1"
        if "propagate_box" in fn: return "PB1"
        if "rev::iterate" in fn: return "LP2"
        if "box_chain_cut" in fn: return "BX2"
    return "OTHER"
