/-
presolve phase 1 (merged at a8b8a036; lines at a8b8a036, unchanged at 0dc28b94): implied-row
removal on by default, the two-stage LP pass and the label map (`src/program.rs`:
`necessary_rows` 206-229, `process_constraints` 873-879, `process_constraints_merged` 904-916,
`implied_rows_cert_known` 963-1108, `relabel_regions` 1232-1258, `label_map` 1261-1266,
`to_labels` 1275-1280, `from_labels` 1283-1285, `reduced_index` 1298-1303; `src/utils.rs`
`find_redundant_constraints_known` 205-225; `src/solution_io.rs` `install_label_map` 56-63), and the
box-chain guard default (merged at 56bc3c9a; `src/algorithms/mplcp_build.rs` `GUARD_FRAC` 597-601,
`ChainGuard` 611-650).

The rows of the joint polytope over `z = (x, θ)` (`xtheta_polytope`) are `a i ⬝ᵥ z ≤ b i`, the
rows of `E` (equality rows of `A`) as equalities; `Arows` are the rows of `A`, the others the rows
of `A_t`. `L_k(S)` is the implied-test system: the rows of `S` other than `k` and row `k` reversed
and shifted, `a_k z ≥ b_k + eps_k`.

* 1. The two-stage pass. `strongOld` and `strongNew` are the equality-LP stages without and with
  the stage-1 rows (`known`), `seqLoop` the sequential implied pass, `passOld` and `passNew` the two
  compositions in the order of the code: the strongly redundant rows leave first, every test against
  every row (a filter, non-sequential), then the implied rows leave one by one in index order. The
  verdicts are arbitrary functions of their LP's input (`Verdicts`); three one-sided properties are
  assumed: a stage-1 "feasible" has a point (`hnec`), a feasible equality system is found feasible
  (`heq`), a sequential removal is a true infeasibility (`hstep`).
  - `lsys_mono`: `L_k` against a superset of rows is a subset (feasible there, feasible here).
  - `eqSys_of_lsys`: a witness of `L_k` and a point of `P` give a point of the face `a_k z = b_k`
    (convexity); this is the only step that needs `P ≠ ∅`. `face_band` is the same within a band.
  - `seqLoop_known_eq`: rows known necessary (against any superset of the alive rows) skip their
    sequential LP without changing the loop: same alive set, same removed rows, same certificates,
    in the same order. No hypothesis on `P`.
  - `two_stage_eq`: with `P ≠ ∅` the strong stages keep the same rows and the loops agree;
    `exact_two_stage` is the case of exact LPs.
* 2. Empty `P` (review F1). `empty_old`, `empty_new`: the old pass keeps exactly the equality rows,
  the two-stage pass the equality rows and the stage-1 rows, with no implied removal.
  `ex_empty_differs`: `x ≤ 0`, `-x ≤ -1` with the box `-1 ≤ θ ≤ 1` (the unit test
  `empty_polytope_on_keeps_what_off_drops`) keeps both rows of `A` with the presolve on and none
  with it off; `ex_breaks` is the broken step (`L_0` feasible, its face empty).
  `merged_differs` (review B): one sequential pass that uses `L_k` for both tests is not the old
  pass: on `x ≤ 1`, `x ≤ 1 + e` it keeps row 1 where the old pass keeps row 0.
* 3. The label map. `InstallOK` is `install_label_map`'s check; `identity_iff`: the gate
  `kept.len() != rows_before` of `label_map` is "not the identity"; `to_labels` and `from_labels`
  invert each other (`from_to`, `to_from`) and refuse exactly what they should
  (`fromLabels_eq_none`, `toLabels_eq_none`). `relabelWith` is `relabel_regions` with its arrays
  sized `m`: labels and order (`relabel_active_sortedLT`), positions (`relabel_regular`,
  `gapsBelow_pos`), and the size `kept.last() + 1` gives the output of every larger size,
  `rows_before` included (`relabel_size_indep`, `relabel_rows_before`, review-2 F5).
* 4. `chainOn_inf`: with `frac = +∞` the guard never switches the box chain off (IEEE product and
  comparison, NaN included); `guard_neg_fires`: a negative fraction fires with no fallback.
-/
import Mathlib
import RpoptProofs.Optimizations.BoxLoops

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

namespace Presolve

/-! ## 1. The two-stage pass -/

section TwoStage

open Classical

variable {ι : Type*} [Fintype ι] {n : ℕ} {C : Type*}

/-- The rows of the joint polytope: `a i ⬝ᵥ z ≤ b i`, the rows of `E` as equalities; `Arows` the
rows of `A` (the others are the rows of `A_t`). -/
structure Sys (ι : Type*) (n : ℕ) where
  a : ι → Fin n → ℝ
  b : ι → ℝ
  E : Finset ι
  Arows : Finset ι

/-- `z` satisfies the rows `S`. -/
def Sat (s : Sys ι n) (S : Finset ι) (z : Fin n → ℝ) : Prop :=
  ∀ i ∈ S, s.a i ⬝ᵥ z ≤ s.b i ∧ (i ∈ s.E → s.a i ⬝ᵥ z = s.b i)

/-- The implied-test system `L_k(S)`: the rows of `S` other than `k`, and row `k` reversed and
shifted, `a_k z ≥ b_k + eps_k` (`necessary_rows` 219-224 with `S` every row; the sequential LP of
`implied_rows_cert_known` 989-998 with `S` the alive rows). -/
def LSys (s : Sys ι n) (eps : ι → ℝ) (k : ι) (S : Finset ι) (z : Fin n → ℝ) : Prop :=
  Sat s (S.erase k) z ∧ s.b k + eps k ≤ s.a k ⬝ᵥ z

/-- The equality LP of `find_redundant_constraints_known` (utils.rs 218-221): every row, with
row `i` and the rows of `E` as equalities. -/
def EqSys (s : Sys ι n) (i : ι) (z : Fin n → ℝ) : Prop :=
  Sat s Finset.univ z ∧ s.a i ⬝ᵥ z = s.b i

theorem sat_mono {s : Sys ι n} {S T : Finset ι} (h : S ⊆ T) {z : Fin n → ℝ} (hz : Sat s T z) :
    Sat s S z :=
  fun i hi => hz i (h hi)

/-- **Fewer rows, more points**: a witness of `L_k` against `T` is one against every `S ⊆ T`. -/
theorem lsys_mono {s : Sys ι n} {eps : ι → ℝ} {k : ι} {S T : Finset ι} (h : S ⊆ T)
    {z : Fin n → ℝ} (hz : LSys s eps k T z) : LSys s eps k S z :=
  ⟨sat_mono (Finset.erase_subset_erase k h) hz.1, hz.2⟩

theorem dot_comb (a x w : Fin n → ℝ) (t : ℝ) :
    a ⬝ᵥ ((1 - t) • x + t • w) = (1 - t) * (a ⬝ᵥ x) + t * (a ⬝ᵥ w) := by
  rw [dotProduct_add, dotProduct_smul, dotProduct_smul, smul_eq_mul, smul_eq_mul]

/-- **The face of row `k` is not empty** when `P` has a point `x` and `L_k` against every row has
a witness `w` (`eps_k ≥ 0`): on the segment from `x` to `w` row `k` passes through `b_k`, and every
other row holds at both ends. So a row with a feasible stage-1 LP has a feasible equality LP. -/
theorem eqSys_of_lsys {s : Sys ι n} {eps : ι → ℝ} {k : ι} (hk : 0 ≤ eps k)
    {x w : Fin n → ℝ} (hx : Sat s Finset.univ x) (hw : LSys s eps k Finset.univ w) :
    ∃ z, EqSys s k z := by
  have hxk : s.a k ⬝ᵥ x ≤ s.b k := (hx k (Finset.mem_univ k)).1
  have hwk : s.b k ≤ s.a k ⬝ᵥ w := by linarith [hw.2]
  by_cases he : s.a k ⬝ᵥ x = s.b k
  · exact ⟨x, hx, he⟩
  have hlt : s.a k ⬝ᵥ x < s.b k := lt_of_le_of_ne hxk he
  have hd : 0 < s.a k ⬝ᵥ w - s.a k ⬝ᵥ x := by linarith
  set t := (s.b k - s.a k ⬝ᵥ x) / (s.a k ⬝ᵥ w - s.a k ⬝ᵥ x) with ht
  have ht0 : 0 ≤ t := div_nonneg (by linarith) hd.le
  have ht1 : t ≤ 1 := (div_le_one hd).mpr (by linarith)
  have htd : t * (s.a k ⬝ᵥ w - s.a k ⬝ᵥ x) = s.b k - s.a k ⬝ᵥ x := by
    rw [ht]; field_simp
  have hzk : s.a k ⬝ᵥ ((1 - t) • x + t • w) = s.b k := by
    rw [dot_comb]; linarith
  refine ⟨(1 - t) • x + t • w, ?_, hzk⟩
  intro i _
  by_cases hik : i = k
  · subst hik
    exact ⟨hzk.le, fun _ => hzk⟩
  have hxi := hx i (Finset.mem_univ i)
  have hwi := hw.1 i (Finset.mem_erase.mpr ⟨hik, Finset.mem_univ i⟩)
  rw [dot_comb]
  refine ⟨?_, fun hiE => ?_⟩
  · have h1 := mul_le_mul_of_nonneg_left hxi.1 (sub_nonneg.mpr ht1)
    have h2 := mul_le_mul_of_nonneg_left hwi.1 ht0
    linarith
  · rw [hxi.2 hiE, hwi.2 hiE]; ring

/-- The rows `S` within a band `δ`: `a_i z ≤ b_i + δ_i`, and `a_i z ≥ b_i - δ_i` on the equality
rows (the primal band `1e-9 (1 + |b_i|)` of finding 39 is one such `δ`). -/
def SatB (s : Sys ι n) (δ : ι → ℝ) (S : Finset ι) (z : Fin n → ℝ) : Prop :=
  ∀ i ∈ S, s.a i ⬝ᵥ z ≤ s.b i + δ i ∧ (i ∈ s.E → s.b i - δ i ≤ s.a i ⬝ᵥ z)

theorem satB_mono {s : Sys ι n} {δ : ι → ℝ} {S T : Finset ι} (h : S ⊆ T) {z : Fin n → ℝ}
    (hz : SatB s δ T z) : SatB s δ S z :=
  fun i hi => hz i (h hi)

/-- **The face lemma within a band.** A point `x` of `P` within the band and a point `w` of the other
rows within the band with `a_k w ≥ b_k - δ_k` (a stage-1 witness within the band has
`a_k w ≥ b_k + eps_k - δ'`, which is enough when `δ' ≤ eps_k + δ_k`) give a point within the band of
every other row with `|a_k z - b_k| ≤ δ_k`: the equality LP of row `k` within the band is feasible.
So the convexity step needs no exactness, only one band common to the LPs. -/
theorem face_band {s : Sys ι n} {δ : ι → ℝ} {k : ι} (hδ : 0 ≤ δ k) {x w : Fin n → ℝ}
    (hx : SatB s δ Finset.univ x) (hw : SatB s δ (Finset.univ.erase k) w)
    (hwk : s.b k - δ k ≤ s.a k ⬝ᵥ w) :
    ∃ z, SatB s δ (Finset.univ.erase k) z ∧ s.b k - δ k ≤ s.a k ⬝ᵥ z ∧
      s.a k ⬝ᵥ z ≤ s.b k + δ k := by
  have hxk : s.a k ⬝ᵥ x ≤ s.b k + δ k := (hx k (Finset.mem_univ k)).1
  by_cases he : s.b k - δ k ≤ s.a k ⬝ᵥ x
  · exact ⟨x, satB_mono (Finset.erase_subset k _) hx, he, hxk⟩
  replace he := lt_of_not_ge he
  have hd : 0 < s.a k ⬝ᵥ w - s.a k ⬝ᵥ x := by linarith
  set t := (s.b k - δ k - s.a k ⬝ᵥ x) / (s.a k ⬝ᵥ w - s.a k ⬝ᵥ x) with ht
  have ht0 : 0 ≤ t := div_nonneg (by linarith) hd.le
  have ht1 : t ≤ 1 := (div_le_one hd).mpr (by linarith)
  have htd : t * (s.a k ⬝ᵥ w - s.a k ⬝ᵥ x) = s.b k - δ k - s.a k ⬝ᵥ x := by
    rw [ht]; field_simp
  have hzk : s.a k ⬝ᵥ ((1 - t) • x + t • w) = s.b k - δ k := by
    rw [dot_comb]; linarith
  refine ⟨(1 - t) • x + t • w, ?_, hzk.ge, by rw [hzk]; linarith⟩
  intro i hi
  have hxi := hx i (Finset.mem_univ i)
  have hwi := hw i hi
  rw [dot_comb]
  refine ⟨?_, fun hiE => ?_⟩
  · have h1 := mul_le_mul_of_nonneg_left hxi.1 (sub_nonneg.mpr ht1)
    have h2 := mul_le_mul_of_nonneg_left hwi.1 ht0
    linarith
  · have h1 := mul_le_mul_of_nonneg_left (hxi.2 hiE) (sub_nonneg.mpr ht1)
    have h2 := mul_le_mul_of_nonneg_left (hwi.2 hiE) ht0
    linarith

/-- The verdicts the code reads, each a function of its LP's input (finding 47's determinism). -/
structure Verdicts (ι C : Type*) where
  /-- stage 1 (`necessary_rows` 224): the implied-test LP of row `k` against every row ended
  feasible -/
  nec : ι → Prop
  /-- the equality LP of row `i` (`find_redundant_constraints_known` 219) ended feasible -/
  eqOK : ι → Prop
  /-- the sequential step of `implied_rows_cert_known` (989-1046) on the program reduced to the
  rows `R`, with alive rows `S`: `some c` removes row `k` with the direct certificate `c`, `none`
  keeps it (feasible, undecided or uncertified) -/
  step : Finset ι → Finset ι → ι → Option C

/-- The rows stage 1 settles: rows of `A`, not equality rows, with a feasible stage-1 LP
(`necessary_rows` skips the equality rows, 216, and tests only `k < m`, 215). -/
noncomputable def known (s : Sys ι n) (v : Verdicts ι C) : Finset ι :=
  Finset.univ.filter (fun k => k ∈ s.Arows ∧ k ∉ s.E ∧ v.nec k)

/-- `process_constraints` (the presolve off, and the presolve on before the two-stage form): row
`i` stays when it is an equality row or its equality LP is feasible. Every test is against all
rows: the strongly redundant rows leave together. -/
noncomputable def strongOld (s : Sys ι n) (v : Verdicts ι C) : Finset ι :=
  Finset.univ.filter (fun i => i ∈ s.E ∨ v.eqOK i)

/-- `process_constraints_merged` (909-912): the rows of `known` stay without an equality LP. -/
noncomputable def strongNew (s : Sys ι n) (v : Verdicts ι C) : Finset ι :=
  Finset.univ.filter (fun i => i ∈ s.E ∨ i ∈ known s v ∨ v.eqOK i)

/-- The sequential loop of `implied_rows_cert_known` (985-1046) over the rows `ks` from the alive
set `S`: a skipped row (an equality row, or `necessary[k]`, 986) keeps; otherwise the step decides,
and a removed row leaves the alive set before the next test (1043). Returns the final alive set and
the removed rows with their direct certificates, in order (`out.rows`). -/
noncomputable def seqLoop (step : Finset ι → ι → Option C) (skip : ι → Prop) :
    List ι → Finset ι → Finset ι × List (ι × C)
  | [], S => (S, [])
  | k :: ks, S =>
    if skip k then seqLoop step skip ks S
    else
      match step S k with
      | none => seqLoop step skip ks S
      | some c => ((seqLoop step skip ks (S.erase k)).1, (k, c) :: (seqLoop step skip ks (S.erase k)).2)

/-- The loop never adds a row. -/
theorem seqLoop_sub (step : Finset ι → ι → Option C) (skip : ι → Prop) :
    ∀ (ks : List ι) (S : Finset ι), (seqLoop step skip ks S).1 ⊆ S
  | [], S => by simp [seqLoop]
  | k :: ks, S => by
    unfold seqLoop
    split_ifs
    · exact seqLoop_sub step skip ks S
    · rcases step S k with _ | c
      · exact seqLoop_sub step skip ks S
      · exact (seqLoop_sub step skip ks (S.erase k)).trans (Finset.erase_subset k S)

theorem seqLoop_skip {step : Finset ι → ι → Option C} {skip : ι → Prop} {k : ι} {ks : List ι}
    {S : Finset ι} (h : skip k) : seqLoop step skip (k :: ks) S = seqLoop step skip ks S := by
  rw [seqLoop, ite_eq_left h]

theorem seqLoop_keep {step : Finset ι → ι → Option C} {skip : ι → Prop} {k : ι} {ks : List ι}
    {S : Finset ι} (h : ¬ skip k) (hs : step S k = none) :
    seqLoop step skip (k :: ks) S = seqLoop step skip ks S := by
  rw [seqLoop, ite_eq_right h, hs]

theorem seqLoop_remove {step : Finset ι → ι → Option C} {skip : ι → Prop} {k : ι} {ks : List ι}
    {S : Finset ι} {c : C} (h : ¬ skip k) (hs : step S k = some c) :
    seqLoop step skip (k :: ks) S =
      ((seqLoop step skip ks (S.erase k)).1, (k, c) :: (seqLoop step skip ks (S.erase k)).2) := by
  rw [seqLoop, ite_eq_right h, hs]

/-- **Skipping rows whose step keeps them changes nothing.** If `skip₁` implies `skip₂` and every
row skipped only by `skip₂` is kept by its step at every alive set inside `R₀`, the two loops are
equal from every alive set inside `R₀`. -/
theorem seqLoop_skip_congr (step : Finset ι → ι → Option C) (skip₁ skip₂ : ι → Prop)
    (R₀ : Finset ι) (h12 : ∀ k, skip₁ k → skip₂ k)
    (hnone : ∀ k, skip₂ k → ¬ skip₁ k → ∀ S ⊆ R₀, step S k = none) :
    ∀ (ks : List ι) (S : Finset ι), S ⊆ R₀ → seqLoop step skip₁ ks S = seqLoop step skip₂ ks S
  | [], _, _ => rfl
  | k :: ks, S, hS => by
    have ih := seqLoop_skip_congr step skip₁ skip₂ R₀ h12 hnone ks
    by_cases h1 : skip₁ k
    · rw [seqLoop, seqLoop, ite_eq_left h1, ite_eq_left (h12 k h1)]
      exact ih S hS
    by_cases h2 : skip₂ k
    · rw [seqLoop, seqLoop, ite_eq_right h1, ite_eq_left h2, hnone k h2 h1 S hS]
      exact ih S hS
    rw [seqLoop, seqLoop, ite_eq_right h1, ite_eq_right h2]
    rcases step S k with _ | c
    · exact ih S hS
    · rw [ih (S.erase k) ((Finset.erase_subset k S).trans hS)]

/-- A loop whose rows are all skipped keeps the alive set and removes nothing. -/
theorem seqLoop_all_skip (step : Finset ι → ι → Option C) (skip : ι → Prop) :
    ∀ (ks : List ι) (S : Finset ι), (∀ k ∈ ks, skip k) → seqLoop step skip ks S = (S, [])
  | [], _, _ => rfl
  | k :: ks, S, h => by
    rw [seqLoop, ite_eq_left (h k (List.mem_cons_self))]
    exact seqLoop_all_skip step skip ks S (fun j hj => h j (List.mem_cons_of_mem k hj))

/-- **The stage-1 skip in the sequential pass is exact.** Let every row of `K` have a witness of
`L_k` against a row set `T` containing the alive rows `R` (stage 1 against every row, `T = univ`,
or against the reduced program, `T = R`, as `run_presolve(None)` does), and let every removal of the
step be a true infeasibility. Then skipping the rows of `K` (`necessary[k]`) leaves the loop as it
was: same alive set, same removed rows, same certificates, same order. -/
theorem seqLoop_known_eq {s : Sys ι n} {eps : ι → ℝ} {step : Finset ι → ι → Option C}
    {K R T : Finset ι} (hRT : R ⊆ T) (hK : ∀ k ∈ K, ∃ z, LSys s eps k T z)
    (hstep : ∀ S k c, step S k = some c → ¬ ∃ z, LSys s eps k S z) (ks : List ι) :
    seqLoop step (fun k => k ∈ s.E ∨ k ∈ K) ks R = seqLoop step (· ∈ s.E) ks R := by
  refine (seqLoop_skip_congr step (· ∈ s.E) (fun k => k ∈ s.E ∨ k ∈ K) R
    (fun k h => Or.inl h) ?_ ks R le_rfl).symm
  intro k h2 h1 S hS
  rcases h2 with h | h
  · exact absurd h h1
  obtain ⟨w, hw⟩ := hK k h
  rcases hc : step S k with _ | c
  · rfl
  · exact absurd ⟨w, lsys_mono (hS.trans hRT) hw⟩ (hstep S k c hc)

variable [LinearOrder ι]

/-- The rows of `A` of the reduced program in index order: the loop `for k in 0..m` (985) over the
reduced program, whose rows keep the order of the original (`keep_saved_rows`, 882-896). -/
noncomputable def order (s : Sys ι n) (R : Finset ι) : List ι := (R.filter (· ∈ s.Arows)).sort

/-- `order` is the sorted list of the rows of `A` in `R`. -/
theorem order_eq_of_mem {s : Sys ι n} {R : Finset ι} {l : List ι} (hl : l.SortedLT)
    (h : ∀ x, x ∈ l ↔ x ∈ R ∧ x ∈ s.Arows) : order s R = l := by
  unfold order
  exact (Finset.sortedLT_sort _).eq_of_mem_iff hl
    (fun x => by rw [Finset.mem_sort, Finset.mem_filter, h])

/-- The old pass: `process_constraints`, then the sequential loop over every inequality row of `A`
(`implied_rows_cert_known` with `known` all false). -/
noncomputable def passOld (s : Sys ι n) (v : Verdicts ι C) : Finset ι × List (ι × C) :=
  seqLoop (v.step (strongOld s v)) (· ∈ s.E) (order s (strongOld s v)) (strongOld s v)

/-- The two-stage pass (`new_opts_pre` 382-383): `process_constraints_merged`, then the sequential
loop with the stage-1 rows skipped (`run_presolve(Some(&necessary))`; the re-indexing at 913 maps
`necessary` onto the kept rows of `A`, here the same original rows). -/
noncomputable def passNew (s : Sys ι n) (v : Verdicts ι C) : Finset ι × List (ι × C) :=
  seqLoop (v.step (strongNew s v)) (fun k => k ∈ s.E ∨ k ∈ known s v) (order s (strongNew s v))
    (strongNew s v)

/-- **The strong stage keeps the same rows** when `P` is not empty: a stage-1 row has a feasible
equality system (`eqSys_of_lsys`), which the equality LP finds feasible. -/
theorem strongNew_eq_strongOld {s : Sys ι n} {eps : ι → ℝ} {v : Verdicts ι C}
    (hP : ∃ x, Sat s Finset.univ x) (heps : ∀ k, 0 ≤ eps k)
    (hnec : ∀ k, v.nec k → ∃ z, LSys s eps k Finset.univ z)
    (heq : ∀ i, (∃ z, EqSys s i z) → v.eqOK i) : strongNew s v = strongOld s v := by
  ext i
  simp only [strongNew, strongOld, known, Finset.mem_filter, Finset.mem_univ, true_and]
  constructor
  · rintro (h | ⟨_, _, h⟩ | h)
    · exact Or.inl h
    · obtain ⟨w, hw⟩ := hnec i h
      obtain ⟨x, hx⟩ := hP
      exact Or.inr (heq i (eqSys_of_lsys (heps i) hx hw))
    · exact Or.inr h
  · rintro (h | h)
    · exact Or.inl h
    · exact Or.inr (Or.inr h)

/-- **The two-stage pass is the old pass** (`P` not empty). Assumed, one-sidedly: a stage-1
"feasible" has a point (`hnec`), a feasible equality system is found feasible (`heq`), and a sequential
removal is a true infeasibility (`hstep`); the verdicts are otherwise arbitrary functions of their
LP's input. Then both passes keep the same rows in the strong stage, and their sequential loops have
the same alive sets, the same removed rows with the same certificates, in the same order; whatever
the composition pass (1049-1106) computes from these is therefore the same too. -/
theorem two_stage_eq {s : Sys ι n} {eps : ι → ℝ} {v : Verdicts ι C}
    (hP : ∃ x, Sat s Finset.univ x) (heps : ∀ k, 0 ≤ eps k)
    (hnec : ∀ k, v.nec k → ∃ z, LSys s eps k Finset.univ z)
    (heq : ∀ i, (∃ z, EqSys s i z) → v.eqOK i)
    (hstep : ∀ R S k c, v.step R S k = some c → ¬ ∃ z, LSys s eps k S z) :
    strongNew s v = strongOld s v ∧ passNew s v = passOld s v := by
  have hR := strongNew_eq_strongOld hP heps hnec heq
  refine ⟨hR, ?_⟩
  unfold passNew passOld
  rw [hR]
  refine seqLoop_known_eq (Finset.subset_univ _) ?_ (hstep _) _
  intro k hk
  simp only [known, Finset.mem_filter, Finset.mem_univ, true_and] at hk
  exact hnec k hk.2.2

/-- Exact LPs: every verdict is the truth, and a row is removed exactly when `L_k` against the alive
rows is infeasible. -/
noncomputable def exactV (s : Sys ι n) (eps : ι → ℝ) : Verdicts ι Unit where
  nec k := ∃ z, LSys s eps k Finset.univ z
  eqOK i := ∃ z, EqSys s i z
  step _ S k := if ∃ z, LSys s eps k S z then none else some ()

theorem exactV_step_none {s : Sys ι n} {eps : ι → ℝ} {R S : Finset ι} {k : ι}
    (h : ∃ z, LSys s eps k S z) : (exactV s eps).step R S k = none := by
  simp only [exactV]; exact ite_eq_left h

theorem exactV_step_some {s : Sys ι n} {eps : ι → ℝ} {R S : Finset ι} {k : ι}
    (h : ¬ ∃ z, LSys s eps k S z) : (exactV s eps).step R S k = some () := by
  simp only [exactV]; exact ite_eq_right h

theorem exact_two_stage {s : Sys ι n} {eps : ι → ℝ} (hP : ∃ x, Sat s Finset.univ x)
    (heps : ∀ k, 0 ≤ eps k) :
    strongNew s (exactV s eps) = strongOld s (exactV s eps) ∧
      passNew s (exactV s eps) = passOld s (exactV s eps) := by
  refine two_stage_eq hP heps (fun k h => h) (fun i h => h) ?_
  intro R S k c hc
  simp only [exactV] at hc
  split_ifs at hc with h
  exact h

/-! ## 2. An empty polytope (review F1) -/

/-- With `P` empty and a sound equality LP (a feasible verdict has a point), every equality LP
fails: the old strong stage keeps exactly the equality rows. -/
theorem strongOld_of_empty {s : Sys ι n} {v : Verdicts ι C} (hP : ¬ ∃ x, Sat s Finset.univ x)
    (heqS : ∀ i, v.eqOK i → ∃ z, EqSys s i z) : strongOld s v = s.E := by
  ext i
  simp only [strongOld, Finset.mem_filter, Finset.mem_univ, true_and]
  constructor
  · rintro (h | h)
    · exact h
    · obtain ⟨z, hz⟩ := heqS i h
      exact absurd ⟨z, hz.1⟩ hP
  · exact Or.inl

/-- With `P` empty, the two-stage strong stage keeps the equality rows and the stage-1 rows (the
rows of `A_t` and the other rows of `A` leave). -/
theorem strongNew_of_empty {s : Sys ι n} {v : Verdicts ι C} (hP : ¬ ∃ x, Sat s Finset.univ x)
    (heqS : ∀ i, v.eqOK i → ∃ z, EqSys s i z) : strongNew s v = s.E ∪ known s v := by
  ext i
  simp only [strongNew, Finset.mem_filter, Finset.mem_univ, true_and, Finset.mem_union]
  constructor
  · rintro (h | h | h)
    · exact Or.inl h
    · exact Or.inr h
    · obtain ⟨z, hz⟩ := heqS i h
      exact absurd ⟨z, hz.1⟩ hP
  · rintro (h | h)
    · exact Or.inl h
    · exact Or.inr (Or.inl h)

/-- **Empty `P`, old pass**: it keeps exactly the equality rows and removes nothing in the loop
(every row it visits is an equality row). -/
theorem empty_old {s : Sys ι n} {v : Verdicts ι C} (hP : ¬ ∃ x, Sat s Finset.univ x)
    (heqS : ∀ i, v.eqOK i → ∃ z, EqSys s i z) : passOld s v = (s.E, []) := by
  unfold passOld
  rw [strongOld_of_empty hP heqS]
  apply seqLoop_all_skip
  intro k hk
  exact (Finset.mem_filter.mp ((Finset.mem_sort _).mp hk)).1

/-- **Empty `P`, two-stage pass**: it keeps the equality rows and the stage-1 rows, and the loop
skips them all. -/
theorem empty_new {s : Sys ι n} {v : Verdicts ι C} (hP : ¬ ∃ x, Sat s Finset.univ x)
    (heqS : ∀ i, v.eqOK i → ∃ z, EqSys s i z) : passNew s v = (s.E ∪ known s v, []) := by
  unfold passNew
  rw [strongNew_of_empty hP heqS]
  apply seqLoop_all_skip
  intro k hk
  exact Finset.mem_union.mp (Finset.mem_filter.mp ((Finset.mem_sort _).mp hk)).1

/-- The unit test's program (`two_stage_tests::empty_polytope_on_keeps_what_off_drops`): over
`z = (x, θ)`, the rows of `A` are `x ≤ 0` and `-x ≤ -1`, the rows of `A_t` are `θ ≤ 1` and
`-θ ≤ 1`; no equality row. -/
def ex : Sys (Fin 4) 2 where
  a := ![![1, 0], ![-1, 0], ![0, 1], ![0, -1]]
  b := ![0, -1, 1, 1]
  E := ∅
  Arows := {0, 1}

/-- `eps_k = eps_rel (1 + |b_k|)` (`necessary_rows` 223, `implied_rows_cert_known` 994). -/
noncomputable def epsOf {ι : Type*} (e : ℝ) (b : ι → ℝ) (k : ι) : ℝ := e * (1 + |b k|)

theorem ex_empty : ¬ ∃ x, Sat ex Finset.univ x := by
  rintro ⟨x, hx⟩
  have h0 := (hx 0 (Finset.mem_univ _)).1
  have h1 := (hx 1 (Finset.mem_univ _)).1
  simp [ex, dotProduct, Fin.sum_univ_two] at h0 h1
  linarith

/-- Both rows of `A` have a feasible stage-1 LP for `eps_rel ≤ 1/2` (the default is `1e-8`). -/
theorem ex_L {e : ℝ} (he' : e ≤ 1 / 2) :
    (∃ z, LSys ex (epsOf e ex.b) 0 Finset.univ z) ∧ (∃ z, LSys ex (epsOf e ex.b) 1 Finset.univ z) := by
  refine ⟨⟨![1, 0], ?_, ?_⟩, ⟨![0, 0], ?_, ?_⟩⟩
  · intro i hi
    fin_cases i <;> simp_all [ex, dotProduct, Fin.sum_univ_two]
  · simp [ex, epsOf, dotProduct, Fin.sum_univ_two]; linarith
  · intro i hi
    fin_cases i <;> simp_all [ex, dotProduct, Fin.sum_univ_two]
  · simp [ex, epsOf, dotProduct, Fin.sum_univ_two]; norm_num; linarith

/-- **Where the equivalence breaks**: row 0 has a witness of `L_0` against every row, but its face
`a_0 z = b_0` has no point of `P` (there is none): `eqSys_of_lsys` needs a point of `P`. -/
theorem ex_breaks {e : ℝ} (he' : e ≤ 1 / 2) :
    (∃ z, LSys ex (epsOf e ex.b) 0 Finset.univ z) ∧ ¬ ∃ z, EqSys ex 0 z :=
  ⟨(ex_L he').1, fun ⟨z, hz⟩ => ex_empty ⟨z, hz.1⟩⟩

/-- **Review F1 as a theorem**: with exact LPs, the presolve on (the two-stage pass) keeps both rows
of `A` and drops the rows of `A_t`; the old pass, like the presolve off (`strongOld`), keeps no
row. -/
theorem ex_empty_differs {e : ℝ} (he' : e ≤ 1 / 2) :
    passNew ex (exactV ex (epsOf e ex.b)) = ({0, 1}, []) ∧
      passOld ex (exactV ex (epsOf e ex.b)) = (∅, []) ∧
      strongOld ex (exactV ex (epsOf e ex.b)) = ∅ := by
  have hS : ∀ i, (exactV ex (epsOf e ex.b)).eqOK i → ∃ z, EqSys ex i z := fun i h => h
  obtain ⟨h0, h1⟩ := ex_L he'
  have hK : known ex (exactV ex (epsOf e ex.b)) = {0, 1} := by
    have hA : ex.Arows = {0, 1} := rfl
    have hE : ex.E = ∅ := rfl
    ext i
    simp only [known, exactV, Finset.mem_filter, Finset.mem_univ, true_and, hA, hE,
      Finset.notMem_empty, not_false_eq_true]
    fin_cases i
    · simpa using h0
    · simpa using h1
    · simp
    · simp
  refine ⟨?_, ?_, ?_⟩
  · rw [empty_new ex_empty hS, hK]
    rfl
  · exact empty_old ex_empty hS
  · exact strongOld_of_empty ex_empty hS

/-! ### Why two stages (review B) -/

/-- One sequential pass that uses `L_k` for both tests (review B's fully merged form): the exact loop
over every row of `A`, from all rows, with no strong stage before it. -/
noncomputable def passMerged (s : Sys ι n) (eps : ι → ℝ) : Finset ι × List (ι × Unit) :=
  seqLoop ((exactV s eps).step Finset.univ) (· ∈ s.E) (order s Finset.univ) Finset.univ

/-- Review B's program: `x ≤ 1` (row 0) and `x ≤ 1 + e` (row 1), with `e = eps_rel`, so that row 1
sits `eps_0 / 2` above row 0. -/
def ex2 (e : ℝ) : Sys (Fin 2) 1 where
  a := ![![1], ![1]]
  b := ![1, 1 + e]
  E := ∅
  Arows := Finset.univ

/-- **A fully merged sequential pass is not the old pass.** For `e > 0` the old pass (and the
two-stage pass) drops row 1 as strongly redundant and keeps row 0; the merged pass removes row 0
as implied by row 1 and keeps row 1, so the reported labels would change. -/
theorem merged_differs {e : ℝ} (he : 0 < e) :
    passOld (ex2 e) (exactV (ex2 e) (epsOf e (ex2 e).b)) = ({0}, []) ∧
      passNew (ex2 e) (exactV (ex2 e) (epsOf e (ex2 e).b)) = ({0}, []) ∧
      passMerged (ex2 e) (epsOf e (ex2 e).b) = ({1}, [(0, ())]) := by
  set eps := epsOf e (ex2 e).b with heps_def
  have hb0 : (ex2 e).b 0 = 1 := rfl
  have hb1 : (ex2 e).b 1 = 1 + e := rfl
  have he0 : eps 0 = 2 * e := by
    rw [heps_def, epsOf, hb0, abs_one]; ring
  have he1 : eps 1 = e * (2 + e) := by
    rw [heps_def, epsOf, hb1, abs_of_pos (by linarith : (0 : ℝ) < 1 + e)]; ring
  have hdot : ∀ (c : ℝ) (z : Fin 1 → ℝ), ![c] ⬝ᵥ z = c * z 0 := by
    intro c z; simp [dotProduct]
  have hsat : ∀ (S : Finset (Fin 2)) (z : Fin 1 → ℝ), Sat (ex2 e) S z ↔
      ((0 : Fin 2) ∈ S → z 0 ≤ 1) ∧ ((1 : Fin 2) ∈ S → z 0 ≤ 1 + e) := by
    intro S z
    constructor
    · intro h
      refine ⟨fun h0 => ?_, fun h1 => ?_⟩
      · simpa [ex2, hdot] using (h 0 h0).1
      · simpa [ex2, hdot] using (h 1 h1).1
    · rintro ⟨h0, h1⟩ i hi
      fin_cases i
      · exact ⟨by simpa [ex2, hdot] using h0 hi, fun h => by simp [ex2] at h⟩
      · exact ⟨by simpa [ex2, hdot] using h1 hi, fun h => by simp [ex2] at h⟩
  -- the equality LPs: row 0 feasible, row 1 infeasible
  have heq0 : ∃ z, EqSys (ex2 e) 0 z := by
    refine ⟨![1], (hsat _ _).mpr ⟨fun _ => by simp, fun _ => by simp; linarith⟩, ?_⟩
    simp [ex2, hdot]
  have heq1 : ¬ ∃ z, EqSys (ex2 e) 1 z := by
    rintro ⟨z, hz, h1⟩
    have h0 := ((hsat _ _).mp hz).1 (Finset.mem_univ _)
    simp [ex2, hdot] at h1
    linarith
  have hE : ∀ k : Fin 2, k ∉ (ex2 e).E := fun k => by simp [ex2]
  have hstrong : strongOld (ex2 e) (exactV (ex2 e) eps) = {0} := by
    ext i
    simp only [strongOld, Finset.mem_filter, Finset.mem_univ, true_and, Finset.mem_singleton]
    fin_cases i
    · exact iff_of_true (Or.inr heq0) rfl
    · refine iff_of_false ?_ (by decide)
      rintro (h | h)
      · exact hE 1 h
      · exact heq1 h
  -- the loop steps
  have hL0 : ∃ z, LSys (ex2 e) eps 0 {0} z := by
    refine ⟨![1 + 2 * e], (hsat _ _).mpr ⟨fun h => by simp at h, fun h => by simp at h⟩, ?_⟩
    simp [ex2, hdot, he0]
  have hL0u : ¬ ∃ z, LSys (ex2 e) eps 0 Finset.univ z := by
    rintro ⟨z, hz, hk⟩
    have h1 := ((hsat _ _).mp hz).2 (by simp)
    simp [ex2, hdot, he0] at hk
    linarith
  have hL1 : ∃ z, LSys (ex2 e) eps 1 {1} z := by
    refine ⟨![1 + e + e * (2 + e)], (hsat _ _).mpr ⟨fun h => by simp at h, fun h => by simp at h⟩, ?_⟩
    simp [ex2, hdot, he1]
  have hord0 : order (ex2 e) {0} = [0] :=
    order_eq_of_mem (by decide) (fun x => by fin_cases x <;> simp [ex2])
  have hordu : order (ex2 e) Finset.univ = [0, 1] :=
    order_eq_of_mem (by decide) (fun x => by fin_cases x <;> simp [ex2])
  have hold : passOld (ex2 e) (exactV (ex2 e) eps) = ({0}, []) := by
    unfold passOld
    rw [hstrong, hord0, seqLoop_keep (hE 0) (exactV_step_none hL0)]
    rfl
  have hnec : ∀ k, (exactV (ex2 e) eps).nec k → ∃ z, LSys (ex2 e) eps k Finset.univ z :=
    fun k h => h
  have hpos : ∀ k, 0 ≤ eps k := by
    intro k
    fin_cases k
    · show 0 ≤ eps 0
      rw [he0]; linarith
    · show 0 ≤ eps 1
      rw [he1]; nlinarith
  have hP : ∃ x, Sat (ex2 e) Finset.univ x :=
    ⟨![1], (hsat _ _).mpr ⟨fun _ => by simp, fun _ => by simp; linarith⟩⟩
  refine ⟨hold, ?_, ?_⟩
  · rw [(two_stage_eq hP hpos hnec (fun i h => h) (fun R S k c hc => by
      simp only [exactV] at hc; split_ifs at hc with h; exact h)).2, hold]
  · unfold passMerged
    have hu : ∀ {inst : DecidableEq (Fin 2)}, @Finset.erase _ inst Finset.univ 0 = {1} := by
      intro inst; ext x; fin_cases x <;> simp
    rw [hordu, seqLoop_remove (hE 0) (exactV_step_some hL0u), hu,
      seqLoop_keep (hE 1) (exactV_step_none hL1)]
    rfl

end TwoStage

/-! ## 3. The label map -/

section Labels

/-- `kept[i]`, the label of row `i` of the reduced program (0 past the end; the code indexes only in
range, and would panic otherwise). -/
def lab (kept : List ℕ) (i : ℕ) : ℕ := kept.getD i 0

/-- `install_label_map`'s check (solution_io.rs 58): one label per row of `A`, no window
`w[0] >= w[1]` (the labels increase strictly), the last label below `rows_before`. -/
def InstallOK (kept : List ℕ) (rows rowsBefore : ℕ) : Prop :=
  kept.length = rows ∧ kept.IsChain (· < ·) ∧ ∀ l ∈ kept.getLast?, l < rowsBefore

theorem InstallOK.sortedLT {kept : List ℕ} {r rb : ℕ} (h : InstallOK kept r rb) : kept.SortedLT :=
  List.sortedLT_iff_isChain.mpr h.2.1

/-- Every element of a strictly increasing list is at most its last one. -/
theorem le_last_of_sortedLT {kept : List ℕ} (hs : kept.SortedLT) {x : ℕ} (hx : x ∈ kept)
    {l : ℕ} (hl : kept.getLast? = some l) : x ≤ l := by
  have hne : kept ≠ [] := List.ne_nil_of_mem hx
  rw [List.getLast?_eq_some_getLast hne, Option.some_inj] at hl
  subst hl
  obtain ⟨i, hi, rfl⟩ := List.getElem_of_mem hx
  rw [List.getLast_eq_getElem hne]
  exact hs.sortedLE.getElem_le_getElem_of_le (by omega)

/-- Every label of a map that passes the check is below `rows_before`. -/
theorem InstallOK.lt {kept : List ℕ} {r rb : ℕ} (h : InstallOK kept r rb) :
    ∀ x ∈ kept, x < rb := by
  intro x hx
  have hl := List.getLast?_eq_some_getLast (List.ne_nil_of_mem hx)
  exact lt_of_le_of_lt (le_last_of_sortedLT h.sortedLT hx hl) (h.2.2 _ hl)

/-- The presolve's own map (`remove_implied_core` 1142: `kept = (0..m).filter(!gone)`,
`rows_before = m`) passes the check. -/
theorem own_map_ok (m : ℕ) (p : ℕ → Bool) :
    InstallOK ((List.range m).filter p) ((List.range m).filter p).length m := by
  refine ⟨rfl, ?_, ?_⟩
  · exact List.sortedLT_iff_isChain.mp
      (List.sortedLT_iff_pairwise.mpr (List.pairwise_lt_range.filter p))
  · intro l hl
    have := List.mem_of_getLast? hl
    exact List.mem_range.mp (List.mem_filter.mp this).1

/-- A strictly increasing list of naturals below its length is `0, 1, ..., length - 1`. -/
theorem eq_range_of_sortedLT {l : List ℕ} (hs : l.SortedLT) (hb : ∀ x ∈ l, x < l.length) :
    l = List.range l.length := by
  refine hs.eq_of_mem_iff (List.sortedLT_range _) (fun a => ?_)
  rw [List.mem_range]
  refine ⟨hb a, fun ha => ?_⟩
  by_contra hna
  have hsub : l.toFinset ⊆ (Finset.range l.length).erase a := by
    intro x hx
    rw [List.mem_toFinset] at hx
    rw [Finset.mem_erase, Finset.mem_range]
    exact ⟨fun h => hna (h ▸ hx), hb x hx⟩
  have hc := Finset.card_le_card hsub
  rw [List.toFinset_card_of_nodup hs.nodup, Finset.card_erase_of_mem (Finset.mem_range.mpr ha),
    Finset.card_range] at hc
  omega

/-- **The gate of `label_map` is "not the identity"** (1262): for a map that passes the check,
`kept.len() == rows_before` exactly when `kept` is `0, 1, ..., rows_before - 1`. So treating such a
map as no map (`to_labels`, `from_labels`, `reduced_index`, `relabel_regions` take the identity
branch) changes no label. -/
theorem identity_iff {kept : List ℕ} {r rb : ℕ} (h : InstallOK kept r rb) :
    kept.length = rb ↔ kept = List.range rb := by
  constructor
  · intro hl
    have := eq_range_of_sortedLT h.sortedLT (fun x hx => hl ▸ h.lt x hx)
    rwa [hl] at this
  · intro he; rw [he, List.length_range]

/-- `reduced_index` (1298-1303): `kept.binary_search(&l).ok()`. On a strictly increasing slice the
search returns `Ok(i)` exactly for the `i` with `kept[i] = l` (the documented contract of
`binary_search`; the match is unique), modelled by a scan. -/
def findIx (l : ℕ) : List ℕ → Option ℕ
  | [] => none
  | x :: xs => if x = l then some 0 else (findIx l xs).map (· + 1)

theorem findIx_spec : ∀ {kept : List ℕ} {l i : ℕ}, findIx l kept = some i → kept[i]? = some l
  | [], _, _, h => by simp [findIx] at h
  | x :: xs, l, i, h => by
    unfold findIx at h
    by_cases hx : x = l
    · rw [ite_eq_left hx, Option.some_inj] at h
      subst h; simp [hx]
    · rw [ite_eq_right hx, Option.map_eq_some_iff] at h
      obtain ⟨j, hj, rfl⟩ := h
      simpa using findIx_spec hj

theorem findIx_eq_none : ∀ {kept : List ℕ} {l : ℕ}, findIx l kept = none ↔ l ∉ kept
  | [], _ => by simp [findIx]
  | x :: xs, l => by
    unfold findIx
    by_cases hx : x = l
    · rw [ite_eq_left hx]; simp [hx]
    · rw [ite_eq_right hx, Option.map_eq_none_iff, findIx_eq_none]
      simp [List.mem_cons, Ne.symm hx]

theorem findIx_of_nodup : ∀ {kept : List ℕ} {l i : ℕ}, kept.Nodup → kept[i]? = some l →
    findIx l kept = some i
  | [], _, _, _, h => by simp at h
  | x :: xs, l, 0, _, h => by
    simp only [List.getElem?_cons_zero, Option.some_inj] at h
    simp [findIx, h]
  | x :: xs, l, i + 1, hn, h => by
    simp only [List.getElem?_cons_succ] at h
    have hl : l ∈ xs := List.mem_of_getElem? h
    have hx : x ≠ l := fun hx => (List.nodup_cons.mp hn).1 (hx ▸ hl)
    simp only [findIx, ite_eq_right hx, findIx_of_nodup (List.nodup_cons.mp hn).2 h,
      Option.map_some]

/-- `iter().map(f).collect::<Option<Vec<_>>>()`: the images when every `f x` is `some`, else
`none` (the first `none` stops it). -/
def collectOpt {α β : Type*} (f : α → Option β) : List α → Option (List β)
  | [] => some []
  | x :: xs =>
    match f x with
    | none => none
    | some y => (collectOpt f xs).map (y :: ·)

theorem collectOpt_eq_none {α β : Type*} {f : α → Option β} :
    ∀ {l : List α}, collectOpt f l = none ↔ ∃ x ∈ l, f x = none
  | [] => by simp [collectOpt]
  | x :: xs => by
    unfold collectOpt
    rcases hfx : f x with _ | y
    · simp [hfx]
    · simp only [Option.map_eq_none_iff, collectOpt_eq_none, List.mem_cons, exists_eq_or_imp, hfx]
      simp

theorem collectOpt_eq_some {α β : Type*} {f : α → Option β} :
    ∀ {l : List α} {l' : List β}, collectOpt f l = some l' ↔ List.Forall₂ (fun x y => f x = some y) l l'
  | [], l' => by cases l' <;> simp [collectOpt]
  | x :: xs, l' => by
    unfold collectOpt
    rcases hfx : f x with _ | y
    · cases l' <;> simp [hfx]
    · cases l' with
      | nil => simp
      | cons y' ys =>
        simp only [hfx, Option.map_eq_some_iff, List.cons.injEq, List.forall₂_cons, Option.some_inj]
        constructor
        · rintro ⟨zs, hzs, rfl, rfl⟩
          exact ⟨rfl, collectOpt_eq_some.mp hzs⟩
        · rintro ⟨rfl, h⟩
          exact ⟨ys, collectOpt_eq_some.mpr h, rfl, rfl⟩

/-- `to_labels` with a label map (1277). -/
def toLabels (kept rows : List ℕ) : Option (List ℕ) := collectOpt (fun i => kept[i]?) rows

/-- `from_labels` with a label map (1284): `reduced_index` of every label. -/
def fromLabels (kept labels : List ℕ) : Option (List ℕ) := collectOpt (fun l => findIx l kept) labels

/-- `to_labels` refuses exactly the indices that are not rows (review-2 F2). -/
theorem toLabels_eq_none {kept rows : List ℕ} :
    toLabels kept rows = none ↔ ∃ i ∈ rows, kept.length ≤ i := by
  simp [toLabels, collectOpt_eq_none]

theorem toLabels_eq_map {kept rows : List ℕ} (h : ∀ i ∈ rows, i < kept.length) :
    toLabels kept rows = some (rows.map (lab kept)) := by
  rw [toLabels, collectOpt_eq_some, List.forall₂_map_right_iff]
  refine List.forall₂_same.mpr (fun i hi => ?_)
  rw [lab, List.getD_eq_getElem _ _ (h i hi), List.getElem?_eq_getElem (h i hi)]

/-- **`from_labels` inverts `to_labels`** on a map without repeated labels (every map that passes
the check). -/
theorem from_to {kept rows ls : List ℕ} (hn : kept.Nodup) (h : toLabels kept rows = some ls) :
    fromLabels kept ls = some rows := by
  rw [toLabels, collectOpt_eq_some] at h
  rw [fromLabels, collectOpt_eq_some]
  exact List.Forall₂.flip (h.imp fun i l hil => findIx_of_nodup hn hil)

/-- **`to_labels` inverts `from_labels`**, with no hypothesis. -/
theorem to_from {kept rows ls : List ℕ} (h : fromLabels kept ls = some rows) :
    toLabels kept rows = some ls := by
  rw [fromLabels, collectOpt_eq_some] at h
  rw [toLabels, collectOpt_eq_some]
  exact List.Forall₂.flip (h.imp fun l i hli => findIx_spec hli)

/-- **`from_labels` rejects exactly the labels that are not kept** (a removed row has no row here). -/
theorem fromLabels_eq_none {kept ls : List ℕ} :
    fromLabels kept ls = none ↔ ∃ l ∈ ls, l ∉ kept := by
  simp [fromLabels, collectOpt_eq_none, findIx_eq_none]

/-- The identity branch (no map) agrees with the map `0, ..., r - 1` on rows below `r`. -/
theorem toLabels_range {r : ℕ} {rows : List ℕ} (h : ∀ i ∈ rows, i < r) :
    toLabels (List.range r) rows = some rows := by
  rw [toLabels, collectOpt_eq_some]
  refine List.forall₂_same.mpr (fun i hi => ?_)
  exact List.getElem?_range (h i hi)

theorem fromLabels_range {r : ℕ} {ls : List ℕ} (h : ∀ l ∈ ls, l < r) :
    fromLabels (List.range r) ls = some ls :=
  from_to List.nodup_range (toLabels_range h)

theorem lab_mem {kept : List ℕ} {i : ℕ} (hi : i < kept.length) : lab kept i ∈ kept := by
  rw [lab, List.getD_eq_getElem _ _ hi]; exact List.getElem_mem hi

theorem lab_inj {kept : List ℕ} (hn : kept.Nodup) {i j : ℕ} (hi : i < kept.length)
    (hj : j < kept.length) (h : lab kept i = lab kept j) : i = j := by
  rw [lab, lab, List.getD_eq_getElem _ _ hi, List.getD_eq_getElem _ _ hj] at h
  exact (hn.getElem_inj_iff).mp h

theorem lab_lt_lab {kept : List ℕ} (hs : kept.SortedLT) {i j : ℕ} (hj : j < kept.length)
    (hij : i < j) : lab kept i < lab kept j := by
  rw [lab, lab, List.getD_eq_getElem _ _ (by omega), List.getD_eq_getElem _ _ hj]
  exact hs.getElem_lt_getElem_of_lt hij

/-! ### `relabel_regions` -/

/-- The label sets of a region: `active_set`, `lambda_set`, and `regular_set` zipped into
(position in the list of inactive rows, row) pairs, as the loop at 1253 reads them (the builder
makes both lists of one length, mpqp_utils.rs 521). -/
structure Region where
  active : List ℕ
  lambda : List ℕ
  regular : List (ℕ × ℕ)

/-- The marks of the array `active` sized `m` (1236, 1242-1245): `true` at the labels of `act`. -/
def marks (m : ℕ) (act : List ℕ) : List Bool := (List.range m).map (fun i => decide (i ∈ act))

/-- The counting loop (1246-1252): `before[i] = c`, then `c += 1` unless `active[i]`. -/
def beforeLoop (mk : List Bool) : List ℕ :=
  (mk.foldl (fun acc a => (acc.1 ++ [acc.2], if a then acc.2 else acc.2 + 1)) (([] : List ℕ), 0)).1

/-- `relabel_regions` on one region with its arrays sized `m` (1238-1257). -/
def relabelWith (kept : List ℕ) (m : ℕ) (r : Region) : Region where
  active := r.active.map (lab kept)
  lambda := r.lambda.map (lab kept)
  regular := r.regular.map fun p =>
    ((beforeLoop (marks m (r.active.map (lab kept)))).getD (lab kept p.2) 0, lab kept p.2)

/-- The size the code uses (1235): `kept.last().map_or(0, |&l| l + 1)`. -/
def arrSize (kept : List ℕ) : ℕ := (kept.getLast?.map (· + 1)).getD 0

theorem foldl_before (mk : List Bool) (acc : List ℕ) (c : ℕ) :
    mk.foldl (fun acc a => (acc.1 ++ [acc.2], if a then acc.2 else acc.2 + 1)) (acc, c) =
      (acc ++ (List.range mk.length).map (fun i => c + (mk.take i).count false),
        c + mk.count false) := by
  induction mk generalizing acc c with
  | nil => simp
  | cons a mk ih =>
    rw [List.foldl_cons, ih]
    simp only [List.length_cons, List.range_succ_eq_map, List.map_cons, List.take_zero,
      List.count_nil, add_zero, List.map_map, List.append_assoc, List.singleton_append]
    refine Prod.ext ?_ ?_
    · simp only
      congr 2
      refine List.map_congr_left (fun i _ => ?_)
      simp only [Function.comp, List.take_succ_cons, List.count_cons]
      cases a <;> (simp; try omega)
    · simp only [List.count_cons]
      cases a <;> (simp; try omega)

/-- `before[i]` is the number of `j < i` with `!active[j]`. -/
theorem beforeLoop_eq (mk : List Bool) :
    beforeLoop mk = (List.range mk.length).map (fun i => (mk.take i).count false) := by
  simp [beforeLoop, foldl_before]

/-- The number of `j < i` outside `act`. -/
def gapsBelow (act : List ℕ) (i : ℕ) : ℕ := ((List.range i).filter (fun j => decide (j ∉ act))).length

theorem count_marks (act : List ℕ) (i : ℕ) : (marks i act).count false = gapsBelow act i := by
  rw [marks, gapsBelow, List.count_eq_countP, List.countP_map, List.countP_eq_length_filter]
  congr 2

/-- `before[i]` for `i < m` does not depend on the size `m`. -/
theorem before_getD {m i : ℕ} (act : List ℕ) (hi : i < m) :
    (beforeLoop (marks m act)).getD i 0 = gapsBelow act i := by
  have hl : (marks m act).length = m := by simp [marks]
  rw [beforeLoop_eq, List.getD_eq_getElem _ _ (by simpa [hl] using hi)]
  simp only [List.getElem_map, List.getElem_range]
  rw [← count_marks]
  congr 1
  simp only [marks, ← List.map_take, List.take_range, Nat.min_eq_left hi.le]

theorem lab_lt_arrSize {kept : List ℕ} (hs : kept.SortedLT) {i : ℕ} (hi : i < kept.length) :
    lab kept i < arrSize kept := by
  have hne : kept ≠ [] := List.ne_nil_of_length_pos (by omega)
  have hmem := lab_mem hi
  rw [arrSize, List.getLast?_eq_some_getLast hne, Option.map_some, Option.getD_some]
  have := le_last_of_sortedLT hs hmem (List.getLast?_eq_some_getLast hne)
  omega

/-- The code's size is at most `rows_before` for a map that passes the check. -/
theorem arrSize_le {kept : List ℕ} {r rb : ℕ} (h : InstallOK kept r rb) : arrSize kept ≤ rb := by
  rcases hl : kept.getLast? with _ | l
  · simp [arrSize, hl]
  · simp only [arrSize, hl, Option.map_some, Option.getD_some]
    exact h.2.2 l hl

/-- **In bounds.** Every mark and every `before` lookup of the code is below `kept.last() + 1`: the
labels of the reduced active set and of the regular rows are kept labels. -/
theorem relabel_in_bounds {kept : List ℕ} (hs : kept.SortedLT) (r : Region)
    (hact : ∀ v ∈ r.active, v < kept.length) (hreg : ∀ p ∈ r.regular, p.2 < kept.length) :
    (∀ v ∈ (relabelWith kept (arrSize kept) r).active, v < arrSize kept) ∧
      ∀ p ∈ r.regular, lab kept p.2 < arrSize kept := by
  refine ⟨fun v hv => ?_, fun p hp => lab_lt_arrSize hs (hreg p hp)⟩
  obtain ⟨u, hu, rfl⟩ := List.mem_map.mp hv
  exact lab_lt_arrSize hs (hact u hu)

/-- **The size does not matter (review-2 F5).** Sizing the arrays by `kept.last() + 1` gives the
output of any larger size, `rows_before` included: every `before` lookup is at a kept label, and
`before[i]` reads only the marks below `i`. -/
theorem relabel_size_indep {kept : List ℕ} (hs : kept.SortedLT) (r : Region)
    (hreg : ∀ p ∈ r.regular, p.2 < kept.length) {m : ℕ} (hm : arrSize kept ≤ m) :
    relabelWith kept (arrSize kept) r = relabelWith kept m r := by
  simp only [relabelWith, Region.mk.injEq, true_and]
  refine List.map_congr_left (fun p hp => ?_)
  have h1 := lab_lt_arrSize hs (hreg p hp)
  rw [before_getD _ h1, before_getD _ (lt_of_lt_of_le h1 hm)]

/-- So the arrays sized `rows_before` (the code before review-2 F5) give the same output. -/
theorem relabel_rows_before {kept : List ℕ} {rows rb : ℕ} (h : InstallOK kept rows rb) (r : Region)
    (hreg : ∀ p ∈ r.regular, p.2 < kept.length) :
    relabelWith kept (arrSize kept) r = relabelWith kept rb r :=
  relabel_size_indep h.sortedLT r hreg (arrSize_le h)

/-- **Labels and order.** The relabelled active set is the reduced one read through `kept`, holds only
kept labels (a removed row never appears), and is strictly increasing when the reduced one is; the
same holds for `lambda_set` and for the rows of `regular_set`. -/
theorem relabel_active_sortedLT {kept : List ℕ} (hs : kept.SortedLT) {act : List ℕ}
    (ha : act.SortedLT) (hin : ∀ v ∈ act, v < kept.length) :
    (act.map (lab kept)).SortedLT ∧ ∀ v ∈ act.map (lab kept), v ∈ kept := by
  refine ⟨?_, fun v hv => ?_⟩
  · rw [List.sortedLT_iff_pairwise, List.pairwise_map]
    exact (List.sortedLT_iff_pairwise.mp ha).imp_of_mem
      (fun {a b} _ hb hab => lab_lt_lab hs (hin b hb) hab)
  · obtain ⟨u, hu, rfl⟩ := List.mem_map.mp hv
    exact lab_mem (hin u hu)

/-- **Positions.** With any size at least `kept.last() + 1`, the relabelled regular pairs are the rows
read through `kept`, each with the number of inactive labels below it as its position. -/
theorem relabel_regular {kept : List ℕ} (hs : kept.SortedLT) (r : Region)
    (hreg : ∀ p ∈ r.regular, p.2 < kept.length) {m : ℕ} (hm : arrSize kept ≤ m) :
    (relabelWith kept m r).regular =
      r.regular.map fun p => (gapsBelow (r.active.map (lab kept)) (lab kept p.2), lab kept p.2) := by
  simp only [relabelWith]
  refine List.map_congr_left (fun p hp => ?_)
  rw [before_getD _ (lt_of_lt_of_le (lab_lt_arrSize hs (hreg p hp)) hm)]

/-- An inactive row of the reduced program has an inactive label. -/
theorem lab_not_mem {kept : List ℕ} (hn : kept.Nodup) {act : List ℕ}
    (hin : ∀ v ∈ act, v < kept.length) {i : ℕ} (hi : i < kept.length) (hni : i ∉ act) :
    lab kept i ∉ act.map (lab kept) := by
  intro hmem
  obtain ⟨u, hu, hlu⟩ := List.mem_map.mp hmem
  exact hni (lab_inj hn (hin u hu) hi hlu ▸ hu)

/-- The position is right: an inactive label `x` sits at position `gapsBelow act x` of the list of
inactive labels `[0, M) \ act` of the full numbering, for every `M > x` (the removed labels count as
inactive, as in the program before the removal). -/
theorem gapsBelow_pos {act : List ℕ} {x M : ℕ} (hx : x ∉ act) (hM : x < M) :
    ((List.range M).filter (fun j => decide (j ∉ act)))[gapsBelow act x]? = some x := by
  have hsplit : List.range M =
      List.range x ++ x :: (List.range (M - x - 1)).map (fun j => x + 1 + j) := by
    have h : M = x + (1 + (M - x - 1)) := by omega
    conv_lhs => rw [h, List.range_add, List.range_add]
    simp [List.map_map, Function.comp_def, add_assoc]
  rw [hsplit, List.filter_append, List.filter_cons_of_pos (by simpa using hx), gapsBelow,
    List.getElem?_append_right le_rfl]
  simp

end Labels

/-! ## 4. The guard default -/

section Guard

open BoxLoops

/-- IEEE 754 product seen through values (`none` a NaN): `±∞ · 0` and `0 · ±∞` are NaN, a NaN operand
gives NaN, otherwise the product of extended reals (exact for an infinite factor, the only case
used; a finite product would be rounded). -/
noncomputable def ieeeMul : Option EReal → Option EReal → Option EReal
  | some x, some y =>
    if ((x = ⊤ ∨ x = ⊥) ∧ y = 0) ∨ (x = 0 ∧ (y = ⊤ ∨ y = ⊥)) then none else some (x * y)
  | _, _ => none

/-- The test of `ChainGuard::note` (mplcp_build.rs 647): `r >= 100 && (f as f64) > frac * (r as f64)
* ((2 n) as f64)`, the products left to right. `rv`, `nv`, `fv` are the values of `r as f64`,
`(2 n) as f64` and `f as f64` (finite; positive for `r ≥ 1`, nonnegative for the others: a rounding
of a `u64` keeps the sign). -/
noncomputable def guardFires (frac : Option EReal) (r : ℕ) (rv nv fv : ℝ) : Bool :=
  decide (100 ≤ r) &&
    ieeeLt id (ieeeMul (ieeeMul frac (some (rv : EReal))) (some (nv : EReal))) (some (fv : EReal))

/-- **At `frac = +∞` the test is false**: `+∞ · r` is `+∞` (`r ≥ 100 > 0`), times `2 n` it is `+∞`
(`n > 0`) or NaN (`n = 0`), and a finite `f` is above neither. -/
theorem guard_inf_never (r : ℕ) (rv nv fv : ℝ) (hrv : 0 < rv) (hnv : 0 ≤ nv) :
    guardFires (some ⊤) r rv nv fv = false := by
  have h1 : ieeeMul (some ⊤) (some (rv : EReal)) = some ⊤ := by
    have hpos : (0 : EReal) < rv := EReal.coe_pos.mpr hrv
    simp only [ieeeMul, EReal.coe_eq_zero, hrv.ne', and_false, false_or]
    rw [ite_eq_right (by simp), EReal.top_mul_of_pos hpos]
  simp only [guardFires, h1, Bool.and_eq_false_iff]
  right
  rcases hnv.lt_or_eq with hn | hn
  · have hpos : (0 : EReal) < nv := EReal.coe_pos.mpr hn
    simp only [ieeeMul, EReal.coe_eq_zero, hn.ne', and_false, false_or]
    rw [ite_eq_right (by simp), EReal.top_mul_of_pos hpos]
    simp [ieeeLt, not_lt.mpr (EReal.coe_lt_top fv).le]
  · subst hn
    simp [ieeeMul, ieeeLt]

/-- A NaN fraction never fires either (the comment at 599). -/
theorem guard_nan_never (r : ℕ) (rv nv fv : ℝ) : guardFires none r rv nv fv = false := by
  simp [guardFires, ieeeMul, ieeeLt]

/-- **A negative fraction fires without a fallback** (at least one objective per region, `n ≥ 1`):
`frac · r · 2n < 0 ≤ f`, so the chain goes off at region 100 even with `f = 0`. The comment at 599-600
("a negative value (or 0.0) switches the chain off at region 100 as soon as one objective fell back")
holds for `0.0` only (`guard_zero_fires_iff`). -/
theorem guard_neg_fires (r : ℕ) (hr : 100 ≤ r) {c rv nv fv : ℝ} (hc : c < 0) (hrv : 0 < rv)
    (hnv : 0 < nv) (hfv : 0 ≤ fv) : guardFires (some (c : EReal)) r rv nv fv = true := by
  have hne : ∀ y : ℝ, y ≠ 0 → (y : EReal) ≠ ⊤ ∧ (y : EReal) ≠ ⊥ ∧ (y : EReal) ≠ 0 := fun y hy =>
    ⟨EReal.coe_ne_top y, EReal.coe_ne_bot y, fun h => hy (EReal.coe_eq_zero.mp h)⟩
  have h1 : ieeeMul (some (c : EReal)) (some (rv : EReal)) = some ((c * rv : ℝ) : EReal) := by
    obtain ⟨a1, a2, a3⟩ := hne c hc.ne
    obtain ⟨b1, b2, b3⟩ := hne rv hrv.ne'
    simp only [ieeeMul, a1, a2, a3, b1, b2, b3, or_false, and_false]
    rw [ite_eq_right (by simp), ← EReal.coe_mul]
  have h2 : ieeeMul (some ((c * rv : ℝ) : EReal)) (some (nv : EReal)) =
      some ((c * rv * nv : ℝ) : EReal) := by
    obtain ⟨a1, a2, a3⟩ := hne (c * rv) (mul_ne_zero hc.ne hrv.ne')
    obtain ⟨b1, b2, b3⟩ := hne nv hnv.ne'
    simp only [ieeeMul, a1, a2, a3, b1, b2, b3, or_false, and_false]
    rw [ite_eq_right (by simp), ← EReal.coe_mul]
  have hneg : c * rv * nv < fv := by
    have : c * rv * nv < 0 := mul_neg_of_neg_of_pos (mul_neg_of_neg_of_pos hc hrv) hnv
    linarith
  have hlt : ((c * rv * nv : ℝ) : EReal) < (fv : EReal) := EReal.coe_lt_coe_iff.mpr hneg
  unfold guardFires
  rw [h1, h2]
  simp only [ieeeLt, id, hlt, decide_true, Bool.and_true]
  simpa using hr

/-- At `frac = 0` the test fires exactly when an objective fell back (`n ≥ 1`). -/
theorem guard_zero_fires_iff (r : ℕ) (hr : 100 ≤ r) {rv nv fv : ℝ} (hrv : 0 < rv) (hnv : 0 < nv) :
    guardFires (some 0) r rv nv fv = true ↔ 0 < fv := by
  have h1 : ieeeMul (some (0 : EReal)) (some (rv : EReal)) = some 0 := by
    simp only [ieeeMul, EReal.coe_ne_top, EReal.coe_ne_bot, EReal.coe_eq_zero, hrv.ne', or_self,
      true_and]
    rw [ite_eq_right (by simp), zero_mul]
  have h2 : ieeeMul (some (0 : EReal)) (some (nv : EReal)) = some 0 := by
    simp only [ieeeMul, EReal.coe_ne_top, EReal.coe_ne_bot, EReal.coe_eq_zero, hnv.ne', or_self,
      true_and]
    rw [ite_eq_right (by simp), zero_mul]
  simp [guardFires, h1, h2, ieeeLt, hr, EReal.coe_pos]

/-- **The chain is never switched off at the default.** `off` starts false (`ChainGuard::new`, 630)
and only a firing test sets it (647); after any sequence of notes `chain_on` (633-635) is the
switch `CHAIN`. Each note gives `(r, value of r as f64, value of 2n as f64, value of f as f64)`. -/
theorem chainOn_inf (on : Bool) (notes : List (ℕ × ℝ × ℝ × ℝ))
    (hv : ∀ t ∈ notes, 0 < t.2.1 ∧ 0 ≤ t.2.2.1) :
    (on && !(notes.any fun t => guardFires (some ⊤) t.1 t.2.1 t.2.2.1 t.2.2.2)) = on := by
  have : (notes.any fun t => guardFires (some ⊤) t.1 t.2.1 t.2.2.1 t.2.2.2) = false := by
    rw [List.any_eq_false]
    intro t ht
    simp [guard_inf_never t.1 t.2.1 t.2.2.1 t.2.2.2 (hv t ht).1 (hv t ht).2]
  simp [this]

end Guard

end Presolve

end Rpopt
