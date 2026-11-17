/-
box-loops (merged at 6014bd1; lines at 13aff10): `src/boxlp.rs` `optimise` (597-740), the pivot
loop of the box chain. Three passes were made branch-free; the claim is that each computes the
same values with the same operations in the same order.

The model is generic: the entries are of any type `F`, the comparison is any Boolean function, and
the updates are any functions. So the statements hold for every float, NaN and both zeros
included, as long as the old and the new code apply the same comparison to the same operands. The
only property of the comparison that any proof uses is the transitivity of `<` (leaving
multiplier), which IEEE 754 has (`ieeeLt_trans`) and which cannot be dropped
(`leaving_needs_trans`).

* `compact_spec`, `compact_prefix`, `compact_count_le`: pass 1 (`cand[nc] = j; nc += cond`,
  665-668 and 700-705) leaves in `cand[..nc]` exactly the indices that pass the test, in order, and
  writes only below the number of indices seen (the write is in bounds).
* `foldl_filter`, `ratio_test_eq`: the ratio test over the compacted rows is the old guarded fold
  (657-682), ties and the Bland branch included: the body is the same function of the same state.
* `pass1_split`, `old_split`, `r_update_eq`, `r_update_eq_rows`: the R update (697-713): the slack pass and then the
  rank-one updates of the compacted rows equal the old interleaved loop, because each row is
  updated only from itself and from the copy `alpha`, and the slack of row `j` reads `R[j][li]`
  before row `j` changes in both versions.
* `leaving_eq`, `bland_split`: the running minimum started at `-1e-10` (633-639) selects the index
  the old two-part test selected (first of equals), for any transitive comparison; the split on
  `bland` is the old combined condition.
-/
import Mathlib.Data.List.Basic
import Mathlib.Data.EReal.Basic
import Mathlib.Logic.Function.Basic

set_option linter.unusedSectionVars false

namespace Rpopt

namespace BoxLoops

/-! ### Pass 1: branch-free compaction -/

/-- One step of pass 1: the index is written at the count, and the count advances by the test
(`sc.cand[nc] = j as u32; nc += (test) as usize`). The buffer is `ℕ → α` (`cand`, `u32`). -/
def compactStep {α : Type*} (p : α → Bool) (st : (ℕ → α) × ℕ) (j : α) : (ℕ → α) × ℕ :=
  (Function.update st.1 st.2 j, st.2 + if p j then 1 else 0)

/-- `cand[..nc]` as a list. -/
def prefixList {α : Type*} (buf : ℕ → α) (n : ℕ) : List α := (List.range n).map buf

/-- **Pass 1, exactly.** From the buffer `buf` and the count `n0`, the count ends at `n0` plus the
number of indices that pass, the positions from `n0` on hold those indices in order, and the
positions below `n0` are not touched. -/
theorem compact_spec {α : Type*} (p : α → Bool) (l : List α) (buf : ℕ → α) (n0 : ℕ) :
    (l.foldl (compactStep p) (buf, n0)).2 = n0 + (l.filter p).length ∧
      (List.range (l.filter p).length).map (fun k => (l.foldl (compactStep p) (buf, n0)).1 (n0 + k))
        = l.filter p ∧
      ∀ k < n0, (l.foldl (compactStep p) (buf, n0)).1 k = buf k := by
  induction l generalizing buf n0 with
  | nil => simp
  | cons j t ih =>
    simp only [List.foldl_cons, compactStep]
    by_cases hj : p j = true
    · obtain ⟨h1, h2, h3⟩ := ih (Function.update buf n0 j) (n0 + 1)
      simp only [hj, ite_true]
      rw [List.filter_cons_of_pos hj]
      refine ⟨?_, ?_, ?_⟩
      · rw [h1, List.length_cons]; omega
      · rw [List.length_cons, List.range_succ_eq_map, List.map_cons, List.map_map]
        congr 1
        · simp only [Nat.add_zero]
          rw [h3 n0 (by omega)]; simp
        · refine Eq.trans ?_ h2
          apply List.map_congr_left
          intro k _
          simp only [Function.comp, Nat.succ_eq_add_one]
          rw [show n0 + (k + 1) = n0 + 1 + k by omega]
      · intro k hk
        rw [h3 k (by omega), Function.update_of_ne (by omega)]
    · have hj' : p j = false := by simpa using hj
      obtain ⟨h1, h2, h3⟩ := ih (Function.update buf n0 j) n0
      simp only [hj', Bool.false_eq_true, ite_false, Nat.add_zero]
      rw [List.filter_cons_of_neg hj]
      refine ⟨h1, h2, ?_⟩
      intro k hk
      rw [h3 k hk, Function.update_of_ne (by omega)]

/-- **`cand[..nc]` is the filtered list.** Starting at count 0 (`let mut nc = 0`), pass 2 iterates
exactly over the indices that pass the test, in their order. -/
theorem compact_prefix {α : Type*} (p : α → Bool) (l : List α) (buf : ℕ → α) :
    prefixList (l.foldl (compactStep p) (buf, 0)).1 (l.foldl (compactStep p) (buf, 0)).2 =
      l.filter p := by
  obtain ⟨h1, h2, -⟩ := compact_spec p l buf 0
  rw [prefixList, h1, Nat.zero_add]
  simpa using h2

/-- **The write is in bounds.** The count after the first `t` indices is at most `n0 + t`: in the
code the write of row `j` goes to `nc ≤ j < rows ≤ cand.len()` (`cand` is resized to at least
`rows` entries, 663). -/
theorem compact_count_le {α : Type*} (p : α → Bool) (l : List α) (buf : ℕ → α) (n0 : ℕ) :
    (l.foldl (compactStep p) (buf, n0)).2 ≤ n0 + l.length := by
  rw [(compact_spec p l buf n0).1]
  have := List.length_filter_le p l
  omega

/-! ### The ratio test -/

/-- A fold whose body is guarded by the test is the fold over the indices that pass it. -/
theorem foldl_filter {α σ : Type*} (p : α → Bool) (f : σ → α → σ) (l : List α) (s : σ) :
    l.foldl (fun st j => if p j then f st j else st) s = (l.filter p).foldl f s := by
  induction l generalizing s with
  | nil => rfl
  | cons j t ih =>
    by_cases hj : p j = true
    · simp [List.filter_cons_of_pos hj, hj, ih]
    · have hj' : p j = false := by simpa using hj
      simp [List.filter_cons_of_neg hj, hj', ih]

/-- The old ratio test (before 74dc54e): one loop over the rows, the body under
`if rjl < -1e-11`. `body` is the code's body on the state `(bt, best, tol)`: it reads `R` and `s`
and writes only the state, and it is the same function in the new code (tie rule and the Bland
branch included). -/
def oldRatio {α σ : Type*} (blocking : α → Bool) (body : σ → α → σ) (init : σ) (rows : List α) : σ :=
  rows.foldl (fun st j => if blocking j then body st j else st) init

/-- The new ratio test: pass 1 compacts the blocking rows into `cand`, pass 2 runs the body over
`cand[..nc]`. -/
def newRatio {α σ : Type*} (blocking : α → Bool) (body : σ → α → σ) (init : σ) (rows : List α)
    (buf : ℕ → α) : σ :=
  let c := rows.foldl (compactStep blocking) (buf, 0)
  (prefixList c.1 c.2).foldl body init

/-- **The ratio test is unchanged** for every test, body, initial state and stale buffer content:
the same body runs on the same rows in the same order, so the same row wins, ties included. -/
theorem ratio_test_eq {α σ : Type*} (blocking : α → Bool) (body : σ → α → σ) (init : σ)
    (rows : List α) (buf : ℕ → α) :
    newRatio blocking body init rows buf = oldRatio blocking body init rows := by
  simp only [newRatio, oldRatio, compact_prefix, foldl_filter]

/-! ### The R update -/

section RUpdate

variable {F Row : Type*} (get : Row → F) (sUpd : F → F → F) (rUpd : Row → Row) (nz : F → Bool)

/-- One step of the old loop (before 706c90b): `s_j += bt * rjl`, then, if `rjl != 0`, the
rank-one update of row `j`. `sUpd` is `fun s r => s + bt * r`, `rUpd` the update of a row from
itself, `alpha` (a copy of row `best` taken before the loop, 695) and `ali`; `nz` is `!= 0.0`. -/
def oldStep (st : (ℕ → F) × (ℕ → Row)) (j : ℕ) : (ℕ → F) × (ℕ → Row) :=
  (Function.update st.1 j (sUpd (st.1 j) (get (st.2 j))),
    if nz (get (st.2 j)) then Function.update st.2 j (rUpd (st.2 j)) else st.2)

/-- Pass 1 of the new loop: the slack update and the compaction of the rows with `rjl != 0`. `R` is
only read (`R0`). -/
def pass1Step (R0 : ℕ → Row) (st : (ℕ → F) × ((ℕ → ℕ) × ℕ)) (j : ℕ) :
    (ℕ → F) × ((ℕ → ℕ) × ℕ) :=
  (Function.update st.1 j (sUpd (st.1 j) (get (R0 j))),
    compactStep (fun j => nz (get (R0 j))) st.2 j)

/-- Pass 2 of the new loop: the rank-one update of one compacted row. -/
def pass2Step (R : ℕ → Row) (j : ℕ) : ℕ → Row := Function.update R j (rUpd (R j))

/-- The slack component of pass 1 (with `R` fixed at `R0`). -/
def sFold (R0 : ℕ → Row) (l : List ℕ) (S : ℕ → F) : ℕ → F :=
  l.foldl (fun S j => Function.update S j (sUpd (S j) (get (R0 j)))) S

/-- Pass 1 splits into the slack fold and the compaction. -/
theorem pass1_split (R0 : ℕ → Row) (l : List ℕ) (S : ℕ → F) (c : (ℕ → ℕ) × ℕ) :
    l.foldl (pass1Step get sUpd nz R0) (S, c) =
      (sFold get sUpd R0 l S, l.foldl (compactStep (fun j => nz (get (R0 j)))) c) := by
  induction l generalizing S c with
  | nil => rfl
  | cons j t ih =>
    simp only [List.foldl_cons, pass1Step]
    rw [ih]
    rfl

/-- The old loop splits the same way, as long as the rows still to come are untouched
(`∀ j ∈ l, R j = R0 j`): a row is changed only at its own step, and the indices are distinct. -/
theorem old_split (l : List ℕ) (hl : l.Nodup) (R0 : ℕ → Row) (S : ℕ → F) (R : ℕ → Row)
    (hR : ∀ j ∈ l, R j = R0 j) :
    l.foldl (oldStep get sUpd rUpd nz) (S, R) =
      (sFold get sUpd R0 l S, (l.filter (fun j => nz (get (R0 j)))).foldl (pass2Step rUpd) R) := by
  induction l generalizing S R with
  | nil => rfl
  | cons j t ih =>
    rw [List.nodup_cons] at hl
    have hRj : R j = R0 j := hR j (List.mem_cons_self ..)
    simp only [List.foldl_cons, oldStep, hRj]
    by_cases hj : nz (get (R0 j)) = true
    · simp only [hj, ite_true]
      rw [ih hl.2]
      · simp only [sFold, List.foldl_cons, List.filter_cons_of_pos (p := fun j => nz (get (R0 j))) hj,
          pass2Step, hRj]
      · intro k hk
        have hkj : k ≠ j := fun h => hl.1 (h ▸ hk)
        rw [Function.update_of_ne hkj]
        exact hR k (List.mem_cons_of_mem _ hk)
    · have hj' : nz (get (R0 j)) = false := by simpa using hj
      simp only [hj', Bool.false_eq_true, ite_false]
      rw [ih hl.2]
      · simp only [sFold, List.foldl_cons,
          List.filter_cons_of_neg (p := fun j => nz (get (R0 j))) hj]
      · intro k hk
        exact hR k (List.mem_cons_of_mem _ hk)

/-- **The R update is unchanged.** For distinct row indices (`0..rows`), the new two-pass loop
(slacks and compaction, then the rank-one updates of `cand[..nz]`) ends with the slacks and rows
of the old loop, for any slack update, row update and zero test, and any stale buffer. -/
theorem r_update_eq (l : List ℕ) (hl : l.Nodup) (S0 : ℕ → F) (R0 : ℕ → Row) (buf : ℕ → ℕ) :
    let p1 := l.foldl (pass1Step get sUpd nz R0) (S0, (buf, 0))
    (p1.1, (prefixList p1.2.1 p1.2.2).foldl (pass2Step rUpd) R0) =
      l.foldl (oldStep get sUpd rUpd nz) (S0, R0) := by
  intro p1
  have hp : p1 = (sFold get sUpd R0 l S0, l.foldl (compactStep (fun j => nz (get (R0 j)))) (buf, 0)) :=
    pass1_split get sUpd nz R0 l S0 (buf, 0)
  rw [old_split get sUpd rUpd nz l hl R0 S0 R0 (fun _ _ => rfl), hp]
  simp only
  rw [compact_prefix]

/-- The code's instance: the rows `0..rows` (`rows = min(s.len(), r.len() / n)`, the count of the
`zip` in both versions). -/
theorem r_update_eq_rows (rows : ℕ) (S0 : ℕ → F) (R0 : ℕ → Row) (buf : ℕ → ℕ) :
    let p1 := (List.range rows).foldl (pass1Step get sUpd nz R0) (S0, (buf, 0))
    (p1.1, (prefixList p1.2.1 p1.2.2).foldl (pass2Step rUpd) R0) =
      (List.range rows).foldl (oldStep get sUpd rUpd nz) (S0, R0) :=
  r_update_eq get sUpd rUpd nz (List.range rows) List.nodup_range S0 R0 buf

end RUpdate

/-! ### The leaving multiplier -/

section Leaving

variable {F : Type*} (lt : F → F → Bool) (thr : F) (y : ℕ → F)

/-- The old test (before 6bba588), non-Bland: `y[i] < -1e-10 && (li == MAX || y[i] < y[li])`;
`none` is `usize::MAX`. -/
def oldLeave (li : Option ℕ) (i : ℕ) : Option ℕ :=
  if (lt (y i) thr && match li with
      | none => true
      | some l => lt (y i) (y l)) then some i else li

/-- The new loop: `c = yi < ymin; ymin = if c { yi } else { ymin }; li = if c { i } else { li }`,
from `ymin = -1e-10`, `li = MAX`. -/
def newLeave (st : F × Option ℕ) (i : ℕ) : F × Option ℕ :=
  ((if lt (y i) st.1 then y i else st.1), if lt (y i) st.1 then some i else st.2)

/-- The value the running minimum holds for a selection: the threshold, or the selected entry. -/
def minVal (li : Option ℕ) : F :=
  match li with
  | none => thr
  | some l => y l

/-- The selection invariant of the old loop: a selected entry is below the threshold. -/
def LeaveInv (li : Option ℕ) : Prop := ∀ l, li = some l → lt (y l) thr = true

theorem leave_step (htrans : ∀ a b c, lt a b = true → lt b c = true → lt a c = true)
    (li : Option ℕ) (hinv : LeaveInv lt thr y li) (i : ℕ) :
    newLeave lt y (minVal thr y li, li) i =
        (minVal thr y (oldLeave lt thr y li i), oldLeave lt thr y li i) ∧
      LeaveInv lt thr y (oldLeave lt thr y li i) := by
  cases li with
  | none =>
    by_cases hc : lt (y i) thr = true
    · refine ⟨?_, ?_⟩
      · simp [newLeave, oldLeave, minVal, hc]
      · intro l hl; simp [oldLeave, hc] at hl; subst hl; exact hc
    · have hc' : lt (y i) thr = false := by simpa using hc
      refine ⟨?_, ?_⟩
      · simp [newLeave, oldLeave, minVal, hc']
      · intro l hl; simp [oldLeave, hc'] at hl
  | some l =>
    have hl : lt (y l) thr = true := hinv l rfl
    by_cases hc : lt (y i) (y l) = true
    · have hthr : lt (y i) thr = true := htrans _ _ _ hc hl
      refine ⟨?_, ?_⟩
      · simp [newLeave, oldLeave, minVal, hc, hthr]
      · intro l' hl'; simp [oldLeave, hc, hthr] at hl'; subst hl'; exact hthr
    · have hc' : lt (y i) (y l) = false := by simpa using hc
      refine ⟨?_, ?_⟩
      · simp [newLeave, oldLeave, minVal, hc']
      · intro l' hl'
        simp [oldLeave, hc'] at hl'
        subst hl'; exact hl

theorem leave_fold (htrans : ∀ a b c, lt a b = true → lt b c = true → lt a c = true)
    (l : List ℕ) (li : Option ℕ) (hinv : LeaveInv lt thr y li) :
    l.foldl (newLeave lt y) (minVal thr y li, li) =
        (minVal thr y (l.foldl (oldLeave lt thr y) li), l.foldl (oldLeave lt thr y) li) ∧
      LeaveInv lt thr y (l.foldl (oldLeave lt thr y) li) := by
  induction l generalizing li with
  | nil => exact ⟨rfl, hinv⟩
  | cons i t ih =>
    obtain ⟨h1, h2⟩ := leave_step lt thr y htrans li hinv i
    simp only [List.foldl_cons]
    rw [h1]
    exact ih _ h2

/-- **The leaving multiplier is unchanged** for any transitive comparison: the running minimum
started at the threshold returns the index the two-part test returned, the first of equals
included (both use the same strict comparison). -/
theorem leaving_eq (htrans : ∀ a b c, lt a b = true → lt b c = true → lt a c = true)
    (l : List ℕ) :
    (l.foldl (newLeave lt y) (thr, none)).2 = l.foldl (oldLeave lt thr y) none := by
  have := (leave_fold lt thr y htrans l none (by intro l h; cases h)).1
  simp only [minVal] at this
  rw [this]

/-- The old combined condition with the Bland flag (before 6bba588):
`y[i] < thr && (li == MAX || (bland && t[i] < t[li]) || (!bland && y[i] < y[li]))`. -/
def oldCombined (tlt : ℕ → ℕ → Bool) (bland : Bool) (li : Option ℕ) (i : ℕ) : Option ℕ :=
  if (lt (y i) thr && match li with
      | none => true
      | some l => (bland && tlt i l) || (!bland && lt (y i) (y l))) then some i else li

/-- The Bland loop kept by the change (624-629): `y[i] < thr && (li == MAX || t[i] < t[li])`. -/
def blandLeave (tlt : ℕ → ℕ → Bool) (li : Option ℕ) (i : ℕ) : Option ℕ :=
  if (lt (y i) thr && match li with
      | none => true
      | some l => tlt i l) then some i else li

/-- **The split on `bland` is exact**: with `bland` the old condition is the kept Bland loop,
without it the two-part test of `leaving_eq`. -/
theorem bland_split (tlt : ℕ → ℕ → Bool) (li : Option ℕ) (i : ℕ) :
    oldCombined lt thr y tlt true li i = blandLeave lt thr y tlt li i ∧
      oldCombined lt thr y tlt false li i = oldLeave lt thr y li i := by
  cases li <;> simp [oldCombined, blandLeave, oldLeave]

end Leaving

/-! ### The comparison -/

/-- IEEE 754 `<` (compareQuietLess) on a format seen through its value: `none` for a NaN, else an
extended real (both zeros map to 0, the infinities to `⊥`, `⊤`). A NaN compares false. -/
noncomputable def ieeeLt {F : Type*} (val : F → Option EReal) (a b : F) : Bool :=
  match val a, val b with
  | some x, some y => decide (x < y)
  | _, _ => false

/-- **IEEE `<` is transitive**, NaN included: `a < b` and `b < c` force all three to be numbers. -/
theorem ieeeLt_trans {F : Type*} (val : F → Option EReal) (a b c : F)
    (h1 : ieeeLt val a b = true) (h2 : ieeeLt val b c = true) : ieeeLt val a c = true := by
  unfold ieeeLt at *
  rcases ha : val a with _ | x <;> rcases hb : val b with _ | y <;> rcases hc : val c with _ | z <;>
    simp_all
  exact lt_trans h1 h2

/-- So the leaving multiplier is unchanged for every IEEE value, NaN and signed zeros included. -/
theorem leaving_eq_ieee {F : Type*} (val : F → Option EReal) (thr : F) (y : ℕ → F) (l : List ℕ) :
    (l.foldl (newLeave (ieeeLt val) y) (thr, none)).2 = l.foldl (oldLeave (ieeeLt val) thr y) none :=
  leaving_eq (ieeeLt val) thr y (ieeeLt_trans val) l

/-- **Transitivity is needed.** With the comparison `1 < 0`, `2 < 1` only, threshold `0` and entries
`(1, 2)`, the old test keeps index 0 (`2 < 0` fails) and the running minimum moves to index 1. -/
theorem leaving_needs_trans :
    let lt : ℕ → ℕ → Bool := fun a b => (a == 1 && b == 0) || (a == 2 && b == 1)
    let y : ℕ → ℕ := fun i => i + 1
    ([0, 1].foldl (newLeave lt y) (0, none)).2 = some 1 ∧
      [0, 1].foldl (oldLeave lt 0 y) none = some 0 := by
  decide

end BoxLoops

end Rpopt
