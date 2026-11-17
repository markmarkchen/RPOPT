/-
dep-rows (merged at ad2c7248; lines at ad2c7248): certified implied-row preprocessing,
`MpProgram::implied_rows_cert` (`program.rs` 764-866) with `certificate_check` (142-146).

The rows of the joint polytope over `z = (x, θ)` (`xtheta_polytope`, 522-541) are `a i`, with
right-hand side `b i`: the rows `[A_i, -F_i]` of the program, the theta rows `[0, A_t]`, and the
equality rows of `A`, which hold as equalities. A row `k` is removed when an LP proves it cannot be
violated by a margin and a dual certificate `l` passes the check in plain arithmetic. The check
reads only `l`, so everything below is independent of the LP.

* (a) `cert_sound`: if `l ≥ 0` on the inequality rows (which the clamp guarantees, `clean_cert`)
  and `l` is supported in a row set `S`, every `z` of the polytope of `S` with `|z_r| ≤ R` has
  `a_k z ≤ b_k + n · resid · R + max(gap, 0)`, the reported bound, with `resid` the fold of `max`
  from 0 that `certificate_check` computes. `cert_sound_of_le` is the form with any upper estimates
  of the residual entries and the gap (the floating-point reading); `bound_tight` shows the bound
  has no slack.
* (b) `composePass_spec`: the descending pass (842-864), modelled as `composePass`, keeps every
  composed certificate nonnegative on the inequality rows and supported in the final kept rows, so
  (a) applies against the final set (`removal_sound`). `resVec_compose`, `gap_compose`: the
  composed residual and gap are the step's plus the multiplier-weighted composed ones of the
  substituted rows.
* (c) `exact_implied`, `ExactRemoval.feasible_iff`: a zero residual and `gap ≤ 0` leave the feasible set
  unchanged. `exact_tight_iff`: with `gap = 0`, row `k` is tight exactly where every support row is;
  `exact_never_tight`: with `gap < 0` never. `labelRule_tight`, `tight_recover`: the label rule
  `S' = (S \ removed) ∪ supp(l)` on tight sets.
* (d) `partition_eq`: the tight set of the original problem is a function of the reduced one, so
  both partition the points the same way; `partition_eq_A` for tight sets of `A` rows away from
  the theta rows of the supports, `theta_support_boundary` on them. `mult_shift`: where the removed
  row is tight the original problem has a segment of multipliers, so its bases can refine the
  reduced output.
* Counterexamples: `neg_multiplier_unsound` (a negative multiplier on an inequality row passes the
  residual and gap test with bound 0 although the row is violated: the clamp is needed;
  `clean_refuses`), `outside_box` (no bound outside the box), `margin_changes_set` (a gap inside
  the margin changes the feasible set).
-/
import Mathlib

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

namespace DepRows

variable {ι κ : Type*} [Fintype ι] [Fintype κ]

/-! ### The check -/

/-- The polytope of the rows `S`: every row of `S` holds, an equality row as an equality. -/
def InPoly (a : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) (S : ι → Prop) (z : κ → ℝ) : Prop :=
  ∀ i, S i → (a *ᵥ z) i ≤ b i ∧ (isEq i → (a *ᵥ z) i = b i)

/-- The residual vector `a_k - Σ_j l_j a_j` of a certificate `l` for row `k`. -/
def resVec (a : Matrix ι κ ℝ) (k : ι) (l : ι → ℝ) : κ → ℝ := a k - l ᵥ* a

/-- `certificate_check`'s residual (`program.rs` 143): `max_r |a_kr - Σ_j l_j a_jr|`, a fold of
`max` from 0 over the columns. -/
noncomputable def resid (a : Matrix ι κ ℝ) (k : ι) (l : ι → ℝ) : ℝ :=
  Finset.univ.fold max 0 (fun r => |resVec a k l r|)

/-- `certificate_check`'s gap (144): `Σ_j l_j b_j - b_k`. -/
def gap (b : ι → ℝ) (k : ι) (l : ι → ℝ) : ℝ := l ⬝ᵥ b - b k

/-- The reported bound (861): `n resid R + max(gap, 0)`, `n = pa.cols`. -/
noncomputable def bound (a : Matrix ι κ ℝ) (b : ι → ℝ) (k : ι) (l : ι → ℝ) (R : ℝ) : ℝ :=
  (Fintype.card κ : ℝ) * resid a k l * R + max (gap b k l) 0

/-- A certificate against the rows `S`: nonnegative on the inequality rows, supported in `S`. -/
structure Cert (isEq : ι → Prop) (S : ι → Prop) (l : ι → ℝ) : Prop where
  nonneg : ∀ j, ¬ isEq j → 0 ≤ l j
  supp : ∀ j, l j ≠ 0 → S j

theorem abs_le_resid (a : Matrix ι κ ℝ) (k : ι) (l : ι → ℝ) (r : κ) :
    |resVec a k l r| ≤ resid a k l :=
  (Finset.le_fold_max _).mpr (Or.inr ⟨r, Finset.mem_univ _, le_rfl⟩)

theorem resid_nonneg (a : Matrix ι κ ℝ) (k : ι) (l : ι → ℝ) : 0 ≤ resid a k l :=
  (Finset.le_fold_max _).mpr (Or.inl le_rfl)

/-- `resid` is the least `c ≥ 0` above every residual entry. -/
theorem resid_le {a : Matrix ι κ ℝ} {k : ι} {l : ι → ℝ} {c : ℝ} (hc : 0 ≤ c)
    (h : ∀ r, |resVec a k l r| ≤ c) : resid a k l ≤ c :=
  (Finset.fold_max_le _).mpr ⟨hc, fun r _ => h r⟩

theorem resid_of_resVec_zero {a : Matrix ι κ ℝ} {k : ι} {l : ι → ℝ} (h : resVec a k l = 0) :
    resid a k l = 0 :=
  le_antisymm (resid_le le_rfl fun r => by rw [h, Pi.zero_apply, abs_zero])
    (resid_nonneg a k l)

/-- Row `k` at `z` is the residual at `z` plus the combination of the rows at `z`. -/
theorem row_split (a : Matrix ι κ ℝ) (k : ι) (l : ι → ℝ) (z : κ → ℝ) :
    (a *ᵥ z) k = resVec a k l ⬝ᵥ z + l ⬝ᵥ (a *ᵥ z) := by
  have h1 : (a *ᵥ z) k = a k ⬝ᵥ z := rfl
  rw [h1, resVec, sub_dotProduct, dotProduct_mulVec]
  ring

/-- **The slack identity.** `s_k = Σ_j l_j s_j - gap - res · z` with `s = b - a z`. -/
theorem slack_identity (a : Matrix ι κ ℝ) (b : ι → ℝ) (k : ι) (l : ι → ℝ) (z : κ → ℝ) :
    b k - (a *ᵥ z) k = l ⬝ᵥ (b - a *ᵥ z) - gap b k l - resVec a k l ⬝ᵥ z := by
  rw [row_split a k l z, gap, dotProduct_sub]
  ring

/-- Each term `l_j s_j` is nonnegative on the polytope of the support. -/
theorem cert_term_nonneg {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq S : ι → Prop} {l : ι → ℝ}
    (hc : Cert isEq S l) {z : κ → ℝ} (hz : InPoly a b isEq S z) (j : ι) :
    0 ≤ l j * (b j - (a *ᵥ z) j) := by
  by_cases h0 : l j = 0
  · rw [h0, zero_mul]
  · obtain ⟨hle, heq⟩ := hz j (hc.supp j h0)
    by_cases he : isEq j
    · rw [heq he, sub_self, mul_zero]
    · exact mul_nonneg (hc.nonneg j he) (by linarith)

theorem cert_dot_le {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq S : ι → Prop} {l : ι → ℝ}
    (hc : Cert isEq S l) {z : κ → ℝ} (hz : InPoly a b isEq S z) :
    l ⬝ᵥ (a *ᵥ z) ≤ l ⬝ᵥ b := by
  have : 0 ≤ l ⬝ᵥ (b - a *ᵥ z) := by
    simp only [dotProduct]
    exact Finset.sum_nonneg fun j _ => by
      have := cert_term_nonneg hc hz j
      simpa [Pi.sub_apply] using this
  rw [dotProduct_sub] at this
  linarith

/-- `res · z ≤ Σ_r |res_r| R` on the box. -/
theorem dot_le_weighted (v z : κ → ℝ) {R : ℝ} (hbox : ∀ r, |z r| ≤ R) :
    v ⬝ᵥ z ≤ ∑ r, |v r| * R := by
  simp only [dotProduct]
  refine Finset.sum_le_sum fun r _ => ?_
  calc v r * z r ≤ |v r * z r| := le_abs_self _
    _ = |v r| * |z r| := abs_mul _ _
    _ ≤ |v r| * R := mul_le_mul_of_nonneg_left (hbox r) (abs_nonneg _)

/-- **(a), the l1 form.** `a_k z ≤ b_k + Σ_r |res_r| R + gap` on the polytope of the support and
the box. -/
theorem cert_sound_l1 {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq S : ι → Prop} {k : ι} {l : ι → ℝ}
    (hc : Cert isEq S l) {z : κ → ℝ} (hz : InPoly a b isEq S z) {R : ℝ}
    (hbox : ∀ r, |z r| ≤ R) :
    (a *ᵥ z) k ≤ b k + ∑ r, |resVec a k l r| * R + gap b k l := by
  have h1 := row_split a k l z
  have h2 := cert_dot_le hc hz
  have h3 := dot_le_weighted (resVec a k l) z hbox
  unfold gap
  linarith

/-- **(a) with any upper estimates.** If `ρ` bounds every residual entry and `g` the gap, then
`a_k z ≤ b_k + n ρ R + max(g, 0)` on the polytope of the support and the box `|z_r| ≤ R`. This is
the statement the floating-point check needs: the computed `resid` and `gap` must not fall below
the exact ones. -/
theorem cert_sound_of_le {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq S : ι → Prop} {k : ι}
    {l : ι → ℝ} (hc : Cert isEq S l) {z : κ → ℝ} (hz : InPoly a b isEq S z) {R : ℝ} (hR : 0 ≤ R)
    (hbox : ∀ r, |z r| ≤ R) {ρ g : ℝ} (hρ : ∀ r, |resVec a k l r| ≤ ρ) (hg : gap b k l ≤ g) :
    (a *ᵥ z) k ≤ b k + (Fintype.card κ : ℝ) * ρ * R + max g 0 := by
  have h1 := cert_sound_l1 (k := k) hc hz hbox
  have h2 : ∑ r, |resVec a k l r| * R ≤ (Fintype.card κ : ℝ) * ρ * R := by
    calc ∑ r, |resVec a k l r| * R ≤ ∑ _r : κ, ρ * R :=
          Finset.sum_le_sum fun r _ => mul_le_mul_of_nonneg_right (hρ r) hR
      _ = (Fintype.card κ : ℝ) * ρ * R := by
          rw [Finset.sum_const, Finset.card_univ, nsmul_eq_mul]; ring
  have h3 := le_max_left g 0
  linarith

/-- **(a) Soundness of the check.** For a certificate nonnegative on the inequality rows and
supported in `S`, every point of the polytope of `S` with `|z_r| ≤ R` has
`a_k z ≤ b_k + bound`, `bound = n resid R + max(gap, 0)` as `program.rs` 861 computes it. -/
theorem cert_sound {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq S : ι → Prop} {k : ι} {l : ι → ℝ}
    (hc : Cert isEq S l) {z : κ → ℝ} (hz : InPoly a b isEq S z) {R : ℝ} (hR : 0 ≤ R)
    (hbox : ∀ r, |z r| ≤ R) :
    (a *ᵥ z) k ≤ b k + bound a b k l R := by
  have h := cert_sound_of_le hc hz hR hbox (abs_le_resid a k l) le_rfl
  unfold bound
  linarith

/-! ### The step: sign clean-up and check (`program.rs` 813-830) -/

/-- The clamp of the sign clean-up (816-818): `l_j` set to 0 when it is negative on an inequality
row. -/
noncomputable def clampIneq (isEq : ι → Prop) [DecidablePred isEq] (raw : ι → ℝ) : ι → ℝ :=
  fun j => if ¬ isEq j ∧ raw j < 0 then 0 else raw j

/-- The sign clean-up (815-822): the clamp, then `l_j` set to 0 when `|l_j| < 1e-12`. -/
noncomputable def clean (isEq : ι → Prop) [DecidablePred isEq] (raw : ι → ℝ) : ι → ℝ := fun j =>
  if |clampIneq isEq raw j| < 1 / 10 ^ 12 then 0 else clampIneq isEq raw j

theorem clampIneq_nonneg (isEq : ι → Prop) [DecidablePred isEq] (raw : ι → ℝ) (j : ι)
    (hj : ¬ isEq j) : 0 ≤ clampIneq isEq raw j := by
  unfold clampIneq
  split_ifs with h
  · exact le_rfl
  · exact not_lt.mp (not_and.mp h hj)

theorem clean_nonneg (isEq : ι → Prop) [DecidablePred isEq] (raw : ι → ℝ) :
    ∀ j, ¬ isEq j → 0 ≤ clean isEq raw j := by
  intro j hj
  unfold clean
  split_ifs
  · exact le_rfl
  · exact clampIneq_nonneg isEq raw j hj

theorem clean_ne_zero (isEq : ι → Prop) [DecidablePred isEq] (raw : ι → ℝ) (j : ι)
    (h : clean isEq raw j ≠ 0) : raw j ≠ 0 := by
  unfold clean clampIneq at h
  split_ifs at h <;> first | exact absurd rfl h | exact h

/-- The cleaned vector of an LP solution over the rows of step `k` (alive and not `k`, 775) is a
certificate against those rows, whatever the LP returned. -/
theorem clean_cert (isEq : ι → Prop) [DecidablePred isEq] (raw : ι → ℝ) (rows : ι → Prop)
    (hraw : ∀ j, raw j ≠ 0 → rows j) : Cert isEq rows (clean isEq raw) :=
  ⟨clean_nonneg isEq raw, fun j h => hraw j (clean_ne_zero isEq raw j h)⟩

/-- **The step's guarantee.** When the check of 823-824 passes (`resid ≤ 1e-9`, `gap ≤ eps_k`),
every point of the box in the polytope of the rows alive at step `k` has
`a_k z ≤ b_k + n 1e-9 R + max(eps_k, 0)`. -/
theorem direct_sound {a : Matrix ι κ ℝ} {b : ι → ℝ} (isEq : ι → Prop) [DecidablePred isEq]
    (raw : ι → ℝ) (rows : ι → Prop) (hraw : ∀ j, raw j ≠ 0 → rows j) {k : ι} {eps : ℝ}
    (hcheck : resid a k (clean isEq raw) ≤ 1 / 10 ^ 9 ∧ gap b k (clean isEq raw) ≤ eps)
    {z : κ → ℝ} (hz : InPoly a b isEq rows z) {R : ℝ} (hR : 0 ≤ R) (hbox : ∀ r, |z r| ≤ R) :
    (a *ᵥ z) k ≤ b k + (Fintype.card κ : ℝ) * (1 / 10 ^ 9) * R + max eps 0 :=
  cert_sound_of_le (clean_cert isEq raw rows hraw) hz hR hbox
    (fun r => (abs_le_resid a k _ r).trans hcheck.1) hcheck.2

/-! ### (b) The composition pass (`program.rs` 842-864) -/

section Compose

variable [DecidableEq ι]

/-- The vector substituted for a support row `j` (845-853): its composed certificate when one is
stored (`composed.get(&j)` is `Some`, a row removed later), else the row itself. -/
noncomputable def subst (C : ι → Option (ι → ℝ)) (j : ι) : ι → ℝ := (C j).getD (Pi.single j 1)

/-- The accumulator of one row (844-854): `acc = Σ_j l_j subst_j`. -/
noncomputable def composeAcc (C : ι → Option (ι → ℝ)) (d : ι → ℝ) : ι → ℝ :=
  ∑ j, d j • subst C j

/-- The filter `|v| > 1e-12` (855). -/
noncomputable def dropSmall (v : ι → ℝ) : ι → ℝ := fun i => if 1 / 10 ^ 12 < |v i| then v i else 0

/-- The pass over the removed rows, given in the order they were pushed (ascending `k`): the tail
(the larger `k`) is composed first, and the composed vector of `k` is stored (863). -/
noncomputable def composePass (direct : ι → ι → ℝ) : List ι → ι → Option (ι → ℝ)
  | [] => fun _ => none
  | k :: ks => Function.update (composePass direct ks) k
      (some (dropSmall (composeAcc (composePass direct ks) (direct k))))

/-- **The residual composes.** `res_k(Σ_j d_j s_j) = res_k(d) + Σ_j d_j res_j(s_j)`. -/
theorem resVec_compose (a : Matrix ι κ ℝ) (k : ι) (d : ι → ℝ) (s : ι → ι → ℝ) :
    resVec a k (∑ j, d j • s j) = resVec a k d + ∑ j, d j • resVec a j (s j) := by
  have hd : d ᵥ* a = ∑ j, d j • a j := by
    ext q
    simp [vecMul, dotProduct, Finset.sum_apply]
  simp only [resVec, Matrix.sum_vecMul, smul_vecMul, smul_sub, Finset.sum_sub_distrib, hd]
  abel

/-- **The gap composes.** `gap_k(Σ_j d_j s_j) = gap_k(d) + Σ_j d_j gap_j(s_j)`. -/
theorem gap_compose (b : ι → ℝ) (k : ι) (d : ι → ℝ) (s : ι → ι → ℝ) :
    gap b k (∑ j, d j • s j) = gap b k d + ∑ j, d j * gap b j (s j) := by
  simp only [gap, sum_dotProduct, smul_dotProduct, smul_eq_mul, mul_sub, Finset.sum_sub_distrib]
  simp only [dotProduct]
  ring

theorem single_resVec (a : Matrix ι κ ℝ) (j : ι) : resVec a j (Pi.single j 1) = 0 := by
  have : Pi.single j 1 ᵥ* a = a j := by
    ext q
    simp [vecMul, dotProduct, Pi.single_apply]
  rw [resVec, this, sub_self]

theorem single_gap (b : ι → ℝ) (j : ι) : gap b j (Pi.single j 1) = 0 := by
  simp [gap, dotProduct, Pi.single_apply]

/-- **Exactness composes** (before the filter): exact step certificates (zero residual,
`gap ≤ 0`) give an exact composed one, when the step multipliers are nonnegative on the substituted
rows. -/
theorem exact_compose (a : Matrix ι κ ℝ) (b : ι → ℝ) (k : ι) (d : ι → ℝ) (s : ι → ι → ℝ)
    (hd : resVec a k d = 0) (hdg : gap b k d ≤ 0) (hs : ∀ j, resVec a j (s j) = 0)
    (hsg : ∀ j, d j * gap b j (s j) ≤ 0) :
    resVec a k (∑ j, d j • s j) = 0 ∧ gap b k (∑ j, d j • s j) ≤ 0 := by
  refine ⟨?_, ?_⟩
  · rw [resVec_compose, hd]
    simp [hs]
  · rw [gap_compose]
    have : ∑ j, d j * gap b j (s j) ≤ 0 := Finset.sum_nonpos fun j _ => hsg j
    linarith

theorem dropSmall_cert {isEq S : ι → Prop} {v : ι → ℝ} (h : Cert isEq S v) :
    Cert isEq S (dropSmall v) := by
  refine ⟨fun j hj => ?_, fun j hj => ?_⟩
  · unfold dropSmall; split_ifs
    · exact h.nonneg j hj
    · exact le_rfl
  · unfold dropSmall at hj; split_ifs at hj with h1
    · exact h.supp j hj
    · exact absurd rfl hj

theorem composePass_none (direct : ι → ι → ℝ) :
    ∀ (L : List ι) (j : ι), j ∉ L → composePass direct L j = none
  | [], _, _ => rfl
  | k :: ks, j, hj => by
      have hjk : j ≠ k := fun h => hj (h ▸ List.mem_cons_self)
      have hjs : j ∉ ks := fun h => hj (List.mem_cons_of_mem k h)
      simp only [composePass]
      rw [Function.update_of_ne hjk]
      exact composePass_none direct ks j hjs

/-- **(b) The pass keeps certificates.** Let the removed rows `L` be pushed in increasing row
index `idx` (the loop 771), be inequality rows (772), and let `Rm` be the removed set, with every
removed row above an element of `L` in `L`. If each step certificate is nonnegative on the
inequality rows (the clean-up) and supported in the rows alive at its step (775: kept rows, or
rows removed later, `idx k < idx j`), then every composed certificate is nonnegative on the
inequality rows and supported in the final kept rows. -/
theorem composePass_spec (direct : ι → ι → ℝ) (isEq : ι → Prop) (Rm : ι → Prop) (idx : ι → ℕ) :
    ∀ L : List ι, L.Pairwise (fun x y => idx x < idx y) →
      (∀ k ∈ L, Rm k ∧ ¬ isEq k) →
      (∀ j k, Rm j → k ∈ L → idx k < idx j → j ∈ L) →
      (∀ k ∈ L, ∀ j, ¬ isEq j → 0 ≤ direct k j) →
      (∀ k ∈ L, ∀ j, direct k j ≠ 0 → ¬ Rm j ∨ idx k < idx j) →
      ∀ k ∈ L, ∃ c, composePass direct L k = some c ∧ Cert isEq (fun i => ¬ Rm i) c
  | [], _, _, _, _, _ => fun k hk => absurd hk List.not_mem_nil
  | k :: ks, hsort, hrm, hup, hnn, hsupp => by
      rw [List.pairwise_cons] at hsort
      obtain ⟨hlt, hsort'⟩ := hsort
      have hup' : ∀ j k', Rm j → k' ∈ ks → idx k' < idx j → j ∈ ks := by
        intro j k' hj hk' hlt'
        rcases List.mem_cons.mp (hup j k' hj (List.mem_cons_of_mem k hk') hlt') with h | h
        · subst h; exact absurd (hlt k' hk') (by omega)
        · exact h
      have IH := composePass_spec direct isEq Rm idx ks hsort'
        (fun k' hk' => hrm k' (List.mem_cons_of_mem k hk')) hup'
        (fun k' hk' => hnn k' (List.mem_cons_of_mem k hk'))
        (fun k' hk' => hsupp k' (List.mem_cons_of_mem k hk'))
      set C := composePass direct ks with hC
      -- the substituted vector of a support row of `k`
      have hsub : ∀ j, direct k j ≠ 0 →
          (C j = none ∧ ¬ Rm j) ∨ (j ∈ ks ∧ ∃ v, C j = some v ∧ Cert isEq (fun i => ¬ Rm i) v) := by
        intro j hj
        by_cases hjs : j ∈ ks
        · obtain ⟨v, hv, hcv⟩ := IH j hjs
          exact Or.inr ⟨hjs, v, hv, hcv⟩
        · refine Or.inl ⟨composePass_none direct ks j hjs, fun hRj => ?_⟩
          rcases hsupp k List.mem_cons_self j hj with h | h
          · exact h hRj
          · rcases List.mem_cons.mp (hup j k hRj List.mem_cons_self h) with h' | h'
            · subst h'; omega
            · exact hjs h'
      have hacc : Cert isEq (fun i => ¬ Rm i) (composeAcc C (direct k)) := by
        refine ⟨fun i hi => ?_, fun i hi => ?_⟩
        · simp only [composeAcc, Finset.sum_apply, Pi.smul_apply, smul_eq_mul]
          refine Finset.sum_nonneg fun j _ => ?_
          by_cases hj : direct k j = 0
          · rw [hj, zero_mul]
          · rcases hsub j hj with ⟨hn, _⟩ | ⟨hjs, v, hv, hcv⟩
            · simp only [subst, hn, Option.getD_none, Pi.single_apply]
              split_ifs with hij
              · subst hij; rw [mul_one]; exact hnn k List.mem_cons_self i hi
              · rw [mul_zero]
            · simp only [subst, hv, Option.getD_some]
              exact mul_nonneg (hnn k List.mem_cons_self j (hrm j (List.mem_cons_of_mem k hjs)).2)
                (hcv.nonneg i hi)
        · show ¬ Rm i
          intro hRi
          apply hi
          simp only [composeAcc, Finset.sum_apply, Pi.smul_apply, smul_eq_mul]
          refine Finset.sum_eq_zero fun j _ => ?_
          by_cases hj : direct k j = 0
          · rw [hj, zero_mul]
          · rcases hsub j hj with ⟨hn, hRj⟩ | ⟨_, v, hv, hcv⟩
            · simp only [subst, hn, Option.getD_none, Pi.single_apply]
              split_ifs with hij
              · subst hij; exact absurd hRi hRj
              · rw [mul_zero]
            · simp only [subst, hv, Option.getD_some]
              have : v i = 0 := by
                by_contra hvi; exact hcv.supp i hvi hRi
              rw [this, mul_zero]
      intro k' hk'
      by_cases hkk : k' = k
      · subst hkk
        refine ⟨_, ?_, dropSmall_cert hacc⟩
        simp only [composePass]
        rw [Function.update_self]
      · have hk's : k' ∈ ks := (List.mem_cons.mp hk').resolve_left hkk
        obtain ⟨c, hc, hcc⟩ := IH k' hk's
        refine ⟨c, ?_, hcc⟩
        simp only [composePass]
        rw [Function.update_of_ne hkk]
        exact hc

/-- **(b) and (a): the reported bound holds against the final kept rows.** With the removed rows
`L` as in `composePass_spec` (here `Rm` is membership in `L`, the top-level call), every removed
row `k` has a composed certificate `c`, and every point of the box `|z_r| ≤ R` in the polytope of
the kept rows (those not in `L`) has `a_k z ≤ b_k + bound(c)`. -/
theorem removal_sound (a : Matrix ι κ ℝ) (b : ι → ℝ) (direct : ι → ι → ℝ) (isEq : ι → Prop)
    (idx : ι → ℕ) (L : List ι) (hsort : L.Pairwise (fun x y => idx x < idx y))
    (hineq : ∀ k ∈ L, ¬ isEq k) (hnn : ∀ k ∈ L, ∀ j, ¬ isEq j → 0 ≤ direct k j)
    (hsupp : ∀ k ∈ L, ∀ j, direct k j ≠ 0 → j ∉ L ∨ idx k < idx j) {R : ℝ} (hR : 0 ≤ R) :
    ∀ k ∈ L, ∃ c, composePass direct L k = some c ∧ ∀ z : κ → ℝ,
      InPoly a b isEq (fun i => i ∉ L) z → (∀ r, |z r| ≤ R) → (a *ᵥ z) k ≤ b k + bound a b k c R := by
  intro k hk
  obtain ⟨c, hc, hcc⟩ := composePass_spec direct isEq (fun i => i ∈ L) idx L hsort
    (fun k hk => ⟨hk, hineq k hk⟩) (fun j _ hj _ _ => hj) hnn hsupp k hk
  exact ⟨c, hc, fun z hz hbox => cert_sound hcc hz hR hbox⟩

end Compose

/-! ### (c) The exact case -/

/-- The weighted slack `Σ_j l_j s_j` is nonnegative on the polytope of the support. -/
theorem wslack_nonneg {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq S : ι → Prop} {l : ι → ℝ}
    (hc : Cert isEq S l) {z : κ → ℝ} (hz : InPoly a b isEq S z) :
    0 ≤ l ⬝ᵥ (b - a *ᵥ z) := by
  simp only [dotProduct, Pi.sub_apply]
  exact Finset.sum_nonneg fun j _ => cert_term_nonneg hc hz j

/-- With a zero residual the slack of row `k` is the weighted slack of the support minus the gap. -/
theorem exact_slack {a : Matrix ι κ ℝ} {b : ι → ℝ} {k : ι} {l : ι → ℝ}
    (hres : resVec a k l = 0) (z : κ → ℝ) :
    b k - (a *ᵥ z) k = l ⬝ᵥ (b - a *ᵥ z) - gap b k l := by
  rw [slack_identity, hres, zero_dotProduct, sub_zero]

/-- **(c) A zero residual and `gap ≤ 0`**: row `k` holds on the polytope of the support, with no
box. -/
theorem exact_implied {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq S : ι → Prop} {k : ι} {l : ι → ℝ}
    (hc : Cert isEq S l) (hres : resVec a k l = 0) (hgap : gap b k l ≤ 0) {z : κ → ℝ}
    (hz : InPoly a b isEq S z) : (a *ᵥ z) k ≤ b k := by
  have h1 := exact_slack (b := b) hres z
  have h2 := wslack_nonneg hc hz
  linarith

theorem wslack_eq_sum (a : Matrix ι κ ℝ) (b : ι → ℝ) (l : ι → ℝ) (z : κ → ℝ) :
    l ⬝ᵥ (b - a *ᵥ z) = ∑ j, l j * (b j - (a *ᵥ z) j) := by
  simp [dotProduct]

/-- **(c) Tight exactly where the support is tight.** With a zero residual and `gap = 0`, a point
of the polytope of the support puts row `k` at equality exactly when it puts every row with a
nonzero multiplier at equality. -/
theorem exact_tight_iff {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq S : ι → Prop} {k : ι} {l : ι → ℝ}
    (hc : Cert isEq S l) (hres : resVec a k l = 0) (hgap : gap b k l = 0) {z : κ → ℝ}
    (hz : InPoly a b isEq S z) :
    (a *ᵥ z) k = b k ↔ ∀ j, l j ≠ 0 → (a *ᵥ z) j = b j := by
  have h1 := exact_slack (b := b) hres z
  rw [hgap, sub_zero, wslack_eq_sum] at h1
  have hnn := cert_term_nonneg hc hz
  constructor
  · intro hk j hj
    have h0 : ∑ j, l j * (b j - (a *ᵥ z) j) = 0 := by linarith
    have := (Finset.sum_eq_zero_iff_of_nonneg (fun j _ => hnn j)).mp h0 j (Finset.mem_univ _)
    rcases mul_eq_zero.mp this with h | h
    · exact absurd h hj
    · linarith
  · intro hs
    have : ∑ j, l j * (b j - (a *ᵥ z) j) = 0 := Finset.sum_eq_zero fun j _ => by
      by_cases hj : l j = 0
      · rw [hj, zero_mul]
      · rw [hs j hj, sub_self, mul_zero]
    linarith

/-- **(c) Never tight** with a zero residual and `gap < 0`. -/
theorem exact_never_tight {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq S : ι → Prop} {k : ι}
    {l : ι → ℝ} (hc : Cert isEq S l) (hres : resVec a k l = 0) (hgap : gap b k l < 0)
    {z : κ → ℝ} (hz : InPoly a b isEq S z) : (a *ᵥ z) k < b k := by
  have h1 := exact_slack (b := b) hres z
  have h2 := wslack_nonneg hc hz
  linarith

theorem res_dot_le (a : Matrix ι κ ℝ) (k : ι) (l : ι → ℝ) {z : κ → ℝ} {R : ℝ} (hR : 0 ≤ R)
    (hbox : ∀ r, |z r| ≤ R) : resVec a k l ⬝ᵥ z ≤ (Fintype.card κ : ℝ) * resid a k l * R := by
  refine (dot_le_weighted _ z hbox).trans ?_
  calc ∑ r, |resVec a k l r| * R ≤ ∑ _r : κ, resid a k l * R :=
        Finset.sum_le_sum fun r _ => mul_le_mul_of_nonneg_right (abs_le_resid a k l r) hR
    _ = (Fintype.card κ : ℝ) * resid a k l * R := by
        rw [Finset.sum_const, Finset.card_univ, nsmul_eq_mul]; ring

/-- **The inexact case.** Where row `k` is tight (a point of the box in the polytope of the
support), each support row has `l_j s_j ≤ gap + n resid R`: nearly tight, not tight. The label
rule is then an empirical check, as review R5 says. -/
theorem support_nearly_tight {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq S : ι → Prop} {k : ι}
    {l : ι → ℝ} (hc : Cert isEq S l) {z : κ → ℝ} (hz : InPoly a b isEq S z) {R : ℝ}
    (hR : 0 ≤ R) (hbox : ∀ r, |z r| ≤ R) (hk : (a *ᵥ z) k = b k) (j : ι) :
    l j * (b j - (a *ᵥ z) j) ≤ gap b k l + (Fintype.card κ : ℝ) * resid a k l * R := by
  have h1 := slack_identity a b k l z
  rw [hk, sub_self, wslack_eq_sum] at h1
  have h3 := res_dot_le a k l hR hbox
  have h4 : l j * (b j - (a *ᵥ z) j) ≤ ∑ j, l j * (b j - (a *ᵥ z) j) :=
    Finset.single_le_sum (fun j _ => cert_term_nonneg hc hz j) (Finset.mem_univ j)
  linarith

/-! ### (c) and (d): the removal in the exact case -/

/-- The removed rows `Rm` with exact certificates against the kept rows: inequality rows (772),
nonnegative on the inequality rows and supported in the kept rows, zero residual, `gap ≤ 0`. -/
structure ExactRemoval (a : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) (Rm : Set ι)
    (cert : ι → ι → ℝ) : Prop where
  hineq : ∀ k ∈ Rm, ¬ isEq k
  hcert : ∀ k ∈ Rm, Cert isEq (fun i => i ∉ Rm) (cert k)
  hres : ∀ k ∈ Rm, resVec a k (cert k) = 0
  hgap : ∀ k ∈ Rm, gap b k (cert k) ≤ 0

/-- The tight rows at `z`. -/
def tightSet (a : Matrix ι κ ℝ) (b : ι → ℝ) (z : κ → ℝ) : Set ι := {i | (a *ᵥ z) i = b i}

/-- The label rule of `bench/dep_rows/compare_sets.py`: `S' = (S \ removed) ∪ supp(l_k)` over the
removed `k ∈ S`. -/
def labelRule (Rm : Set ι) (cert : ι → ι → ℝ) (S : Set ι) : Set ι :=
  (S \ Rm) ∪ {j | ∃ k ∈ S, k ∈ Rm ∧ cert k j ≠ 0}

namespace ExactRemoval

variable {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq : ι → Prop} {Rm : Set ι} {cert : ι → ι → ℝ}

/-- **(c) The feasible set is unchanged.** -/
theorem feasible_iff (h : ExactRemoval a b isEq Rm cert) (z : κ → ℝ) :
    InPoly a b isEq (fun _ => True) z ↔ InPoly a b isEq (fun i => i ∉ Rm) z := by
  constructor
  · intro hz i _; exact hz i trivial
  · intro hz i _
    by_cases hi : i ∈ Rm
    · exact ⟨exact_implied (h.hcert i hi) (h.hres i hi) (h.hgap i hi) hz,
        fun he => absurd he (h.hineq i hi)⟩
    · exact hz i hi

theorem feasible_eq (h : ExactRemoval a b isEq Rm cert) :
    {z | InPoly a b isEq (fun _ => True) z} = {z | InPoly a b isEq (fun i => i ∉ Rm) z} := by
  ext z; exact h.feasible_iff z

/-- **(d) Same optimizers.** For any objective and any slice `Z` (the points of one `θ`), the
minimizers over the original and the reduced polytope are the same; for a strictly convex
objective the minimizer is unique, so `x*(θ)` is unchanged. -/
theorem isMinOn_iff (h : ExactRemoval a b isEq Rm cert) (f : (κ → ℝ) → ℝ) (Z : Set (κ → ℝ))
    (z : κ → ℝ) :
    IsMinOn f ({z | InPoly a b isEq (fun _ => True) z} ∩ Z) z ↔
      IsMinOn f ({z | InPoly a b isEq (fun i => i ∉ Rm) z} ∩ Z) z := by
  rw [h.feasible_eq]

/-- A removed row is tight exactly when its gap is 0 and its support is tight. -/
theorem tight_iff (h : ExactRemoval a b isEq Rm cert) {z : κ → ℝ}
    (hz : InPoly a b isEq (fun _ => True) z) {k : ι} (hk : k ∈ Rm) :
    k ∈ tightSet a b z ↔ gap b k (cert k) = 0 ∧ ∀ j, cert k j ≠ 0 → j ∈ tightSet a b z \ Rm := by
  have hz' : InPoly a b isEq (fun i => i ∉ Rm) z := fun i _ => hz i trivial
  rcases (h.hgap k hk).lt_or_eq with hlt | heq
  · have := exact_never_tight (h.hcert k hk) (h.hres k hk) hlt hz'
    constructor
    · intro ht
      have ht' : (a *ᵥ z) k = b k := ht
      linarith
    · rintro ⟨h0, _⟩; linarith
  · have e := exact_tight_iff (h.hcert k hk) (h.hres k hk) heq hz'
    constructor
    · intro hs
      exact ⟨heq, fun j hj => ⟨e.mp hs j hj, (h.hcert k hk).supp j hj⟩⟩
    · rintro ⟨_, hs⟩
      exact e.mpr fun j hj => (hs j hj).1

/-- **(c) The label rule on tight sets**: it maps the tight set of the original problem to the
tight set of the reduced one, `T \ removed`. -/
theorem labelRule_tight (h : ExactRemoval a b isEq Rm cert) {z : κ → ℝ}
    (hz : InPoly a b isEq (fun _ => True) z) :
    labelRule Rm cert (tightSet a b z) = tightSet a b z \ Rm := by
  ext j
  constructor
  · rintro (hj | ⟨k, hkT, hkR, hkj⟩)
    · exact hj
    · exact ((h.tight_iff hz hkR).mp hkT).2 j hkj
  · intro hj; exact Or.inl hj

/-- On a basis (a subset of the tight set) the rule gives a subset of the reduced tight set; it
need not be the basis the reduced run reports (review R5). -/
theorem labelRule_sub (h : ExactRemoval a b isEq Rm cert) {z : κ → ℝ}
    (hz : InPoly a b isEq (fun _ => True) z) {B : Set ι} (hB : B ⊆ tightSet a b z) :
    labelRule Rm cert B ⊆ tightSet a b z \ Rm := by
  rw [← h.labelRule_tight hz]
  rintro j (hj | ⟨k, hkB, hkR, hkj⟩)
  · exact Or.inl ⟨hB hj.1, hj.2⟩
  · exact Or.inr ⟨k, hB hkB, hkR, hkj⟩

/-- **The inverse map.** The original tight set is the reduced one plus the removed rows with
`gap = 0` whose support it contains. -/
theorem tight_recover (h : ExactRemoval a b isEq Rm cert) {z : κ → ℝ}
    (hz : InPoly a b isEq (fun _ => True) z) :
    tightSet a b z = (tightSet a b z \ Rm) ∪
      {k | k ∈ Rm ∧ gap b k (cert k) = 0 ∧ ∀ j, cert k j ≠ 0 → j ∈ tightSet a b z \ Rm} := by
  ext k
  constructor
  · intro hk
    by_cases hR : k ∈ Rm
    · exact Or.inr ⟨hR, (h.tight_iff hz hR).mp hk⟩
    · exact Or.inl ⟨hk, hR⟩
  · rintro (hk | ⟨hR, hrest⟩)
    · exact hk.1
    · exact (h.tight_iff hz hR).mpr hrest

/-- **(d) The partition is unchanged.** Two points have the same tight set in the original
problem exactly when they have the same tight set in the reduced one (tight sets over all rows of
the joint polytope, the theta rows included). -/
theorem partition_eq (h : ExactRemoval a b isEq Rm cert) {z z' : κ → ℝ}
    (hz : InPoly a b isEq (fun _ => True) z) (hz' : InPoly a b isEq (fun _ => True) z') :
    tightSet a b z = tightSet a b z' ↔ tightSet a b z \ Rm = tightSet a b z' \ Rm := by
  constructor
  · intro e; rw [e]
  · intro e
    calc tightSet a b z = (tightSet a b z \ Rm) ∪
          {k | k ∈ Rm ∧ gap b k (cert k) = 0 ∧ ∀ j, cert k j ≠ 0 → j ∈ tightSet a b z \ Rm} :=
          h.tight_recover hz
      _ = (tightSet a b z' \ Rm) ∪
          {k | k ∈ Rm ∧ gap b k (cert k) = 0 ∧ ∀ j, cert k j ≠ 0 → j ∈ tightSet a b z' \ Rm} := by
          rw [e]
      _ = tightSet a b z' := (h.tight_recover hz').symm

/-- **(d) for tight sets of `A` rows**, as solvers report them: the same holds at points where no
theta row (a row outside `isA`) of a removed row's support is tight. `theta_support_boundary`
shows a point of the boundary of `Θ` where it fails. -/
theorem partition_eq_A (h : ExactRemoval a b isEq Rm cert) (isA : Set ι) (hRA : Rm ⊆ isA)
    {z z' : κ → ℝ} (hz : InPoly a b isEq (fun _ => True) z)
    (hz' : InPoly a b isEq (fun _ => True) z')
    (hθ : ∀ k ∈ Rm, ∀ j, cert k j ≠ 0 → j ∉ isA → j ∉ tightSet a b z ∧ j ∉ tightSet a b z') :
    tightSet a b z ∩ isA = tightSet a b z' ∩ isA ↔
      (tightSet a b z \ Rm) ∩ isA = (tightSet a b z' \ Rm) ∩ isA := by
  constructor
  · intro e
    ext j
    have := congrArg (j ∈ ·) e
    simp only [Set.mem_inter_iff, Set.mem_sdiff, eq_iff_iff] at this ⊢
    tauto
  · intro e
    have eA : ∀ j, j ∈ isA → (j ∈ tightSet a b z \ Rm ↔ j ∈ tightSet a b z' \ Rm) := by
      intro j hj
      have := congrArg (j ∈ ·) e
      simp only [Set.mem_inter_iff, eq_iff_iff] at this
      tauto
    ext k
    simp only [Set.mem_inter_iff]
    by_cases hR : k ∈ Rm
    · have hkA := hRA hR
      rw [h.tight_iff hz hR, h.tight_iff hz' hR]
      have hsupp : ∀ j, cert k j ≠ 0 →
          (j ∈ tightSet a b z \ Rm ↔ j ∈ tightSet a b z' \ Rm) := by
        intro j hj
        by_cases hjA : j ∈ isA
        · exact eA j hjA
        · obtain ⟨h1, h2⟩ := hθ k hR j hj hjA
          exact ⟨fun h' => absurd h'.1 h1, fun h' => absurd h'.1 h2⟩
      constructor
      · rintro ⟨⟨hg, hs⟩, _⟩
        exact ⟨⟨hg, fun j hj => (hsupp j hj).mp (hs j hj)⟩, hkA⟩
      · rintro ⟨⟨hg, hs⟩, _⟩
        exact ⟨⟨hg, fun j hj => (hsupp j hj).mpr (hs j hj)⟩, hkA⟩
    · constructor
      · rintro ⟨hk, hkA⟩
        exact ⟨((eA k hkA).mp ⟨hk, hR⟩).1, hkA⟩
      · rintro ⟨hk, hkA⟩
        exact ⟨((eA k hkA).mpr ⟨hk, hR⟩).1, hkA⟩

end ExactRemoval

/-! ### (d) Bases: the original problem has a segment of multipliers where a removed row is tight -/

section Mult

variable {κx : Type*} [Fintype κx] [DecidableEq ι]

/-- A multiplier vector at `z`: stationarity in the `x` part (`Σ_i ν_i A_i = g`, with `g` minus the
gradient of the objective at `x`; theta rows have a zero `x` part), signs, support on the `A`
rows, complementarity. -/
structure Mult (ax : Matrix ι κx ℝ) (g : κx → ℝ) (a : Matrix ι κ ℝ) (b : ι → ℝ)
    (isEq isA : ι → Prop) (z : κ → ℝ) (ν : ι → ℝ) : Prop where
  stat : ν ᵥ* ax = g
  nonneg : ∀ i, ¬ isEq i → 0 ≤ ν i
  onA : ∀ i, ν i ≠ 0 → isA i
  comp : ∀ i, ν i * (b i - (a *ᵥ z) i) = 0

/-- `ν + t (e_k - l_A)`, with `l_A` the certificate on the `A` rows. -/
noncomputable def shiftMult (isA : ι → Prop) [DecidablePred isA] (ν l : ι → ℝ) (k : ι) (t : ℝ) :
    ι → ℝ :=
  fun i => ν i + t * (Pi.single k 1 : ι → ℝ) i - t * (if isA i then l i else 0)

/-- **(d) The multiplier segment.** Let row `k` be removed through `l` (the `x` part of the
residual zero, `l_k = 0`), and let `k` and the support of `l` be tight at `z`. Then for every
multiplier `ν` of the original problem at `z` and every `t ≥ 0` with `t l_j ≤ ν_j` on the
inequality `A` rows, `ν + t (e_k - l_A)` is a multiplier too. The reduced problem has no row `k`;
the original one has these multipliers, whose supports (bases) differ: `k` enters, and at
`t = ν_j / l_j` the row `j` leaves (`shiftMult_self`, `shiftMult_leaves`). -/
theorem mult_shift (isA : ι → Prop) [DecidablePred isA] {ax : Matrix ι κx ℝ} {g : κx → ℝ}
    {a : Matrix ι κ ℝ} {b : ι → ℝ} {isEq : ι → Prop} {z : κ → ℝ} {ν l : ι → ℝ} {k : ι} {t : ℝ}
    (hν : Mult ax g a b isEq isA z ν) (hx : l ᵥ* ax = ax k) (hθ : ∀ j, ¬ isA j → ax j = 0)
    (hkA : isA k) (hlk : l k = 0) (hk : (a *ᵥ z) k = b k)
    (hsupp : ∀ j, l j ≠ 0 → (a *ᵥ z) j = b j) (ht : 0 ≤ t)
    (hle : ∀ j, ¬ isEq j → isA j → t * l j ≤ ν j) :
    Mult ax g a b isEq isA z (shiftMult isA ν l k t) := by
  have hlA : ∀ q, ∑ i, (if isA i then l i else 0) * ax i q = ax k q := by
    intro q
    have e := congrFun hx q
    simp only [vecMul, dotProduct] at e
    rw [← e]
    refine Finset.sum_congr rfl fun i _ => ?_
    by_cases hi : isA i
    · simp [hi]
    · simp [hi, hθ i hi]
  refine ⟨?_, ?_, ?_, ?_⟩
  · ext q
    have e0 := congrFun hν.stat q
    simp only [vecMul, dotProduct] at e0 ⊢
    simp only [shiftMult, add_mul, sub_mul, Finset.sum_add_distrib, Finset.sum_sub_distrib,
      mul_assoc, ← Finset.mul_sum, hlA, e0]
    simp [Pi.single_apply]
  · intro i hi
    simp only [shiftMult]
    by_cases hik : i = k
    · subst hik
      simp [hkA, hlk]
      linarith [hν.nonneg i hi]
    · rw [Pi.single_eq_of_ne hik, mul_zero, add_zero]
      by_cases hiA : isA i
      · simp only [hiA, ↓reduceIte]; linarith [hle i hi hiA]
      · simp only [hiA, ↓reduceIte, mul_zero, sub_zero]; exact hν.nonneg i hi
  · intro i hi
    by_contra hiA
    apply hi
    have hν0 : ν i = 0 := by
      by_contra h0; exact hiA (hν.onA i h0)
    have hik : i ≠ k := fun e => hiA (e ▸ hkA)
    simp only [shiftMult, hν0, Pi.single_eq_of_ne hik, hiA, ↓reduceIte]
    ring
  · intro i
    simp only [shiftMult]
    have h1 := hν.comp i
    by_cases hik : i = k
    · subst hik
      rw [hk, sub_self, mul_zero]
    · rw [Pi.single_eq_of_ne hik]
      by_cases hl : (if isA i then l i else 0) = 0
      · rw [hl]; linear_combination h1
      · have hli : l i ≠ 0 := by
          intro h0; apply hl; split_ifs <;> simp [h0]
        rw [hsupp i hli, sub_self, mul_zero]

theorem shiftMult_self (isA : ι → Prop) [DecidablePred isA] (ν l : ι → ℝ) {k : ι} (t : ℝ)
    (hlk : l k = 0) : shiftMult isA ν l k t k = ν k + t := by
  simp [shiftMult, hlk]

theorem shiftMult_leaves (isA : ι → Prop) [DecidablePred isA] (ν l : ι → ℝ) {k j : ι}
    (hjk : j ≠ k) (hjA : isA j) (hlj : l j ≠ 0) : shiftMult isA ν l k (ν j / l j) j = 0 := by
  simp only [shiftMult, Pi.single_eq_of_ne hjk, hjA, ↓reduceIte]
  field_simp
  ring

end Mult

/-! ### Counterexamples -/

/-- Rows `z ≤ 0` (kept) and `-z ≤ 0` (the candidate, row 1); the multiplier `-1` on row 0. -/
noncomputable def negA : Matrix (Fin 2) (Fin 1) ℝ := !![1; -1]
noncomputable def negB : Fin 2 → ℝ := ![0, 0]
noncomputable def negL : Fin 2 → ℝ := ![-1, 0]

/-- **Why the clamp is needed (review R1).** The multiplier `-1` on the inequality row `z ≤ 0`
gives a zero residual and a zero gap, so bound 0 for every `R`; yet `z = -1` satisfies the kept
row and violates row 1 by 1. -/
theorem neg_multiplier_unsound (R : ℝ) :
    resVec negA 1 negL = 0 ∧ gap negB 1 negL = 0 ∧ bound negA negB 1 negL R = 0 ∧
      InPoly negA negB (fun _ => False) (fun i => i = 0) ![-1] ∧
      (negA *ᵥ ![-1]) 1 = negB 1 + 1 := by
  have h1 : resVec negA 1 negL = 0 := by
    ext r; fin_cases r
    simp [resVec, negA, negL, vecMul, dotProduct, Fin.sum_univ_two]
  have h2 : gap negB 1 negL = 0 := by
    simp [gap, negB, negL, dotProduct, Fin.sum_univ_two]
  refine ⟨h1, h2, ?_, ?_, ?_⟩
  · unfold bound; rw [resid_of_resVec_zero h1, h2]; simp
  · intro i hi; subst hi
    refine ⟨?_, fun h => h.elim⟩
    simp [negA, negB, mulVec, dotProduct]
  · simp [negA, negB, mulVec, dotProduct]

/-- The clamp sets that multiplier to 0, and the check then sees the residual 1 of row 1 against
the cap `1e-9`: the row is kept. -/
theorem clean_refuses :
    clean (fun _ => False) negL = 0 ∧ resid negA 1 (clean (fun _ => False) negL) = 1 := by
  have hc : clean (fun _ => False) negL = 0 := by
    ext j; fin_cases j <;> norm_num [clean, clampIneq, negL]
  refine ⟨hc, ?_⟩
  rw [hc]
  have hr : ∀ r, |resVec negA 1 0 r| = 1 := by
    intro r; fin_cases r; simp [resVec, negA]
  apply le_antisymm
  · exact resid_le zero_le_one fun r => (hr r).le
  · have := abs_le_resid negA 1 0 0
    rw [hr 0] at this; exact this

/-- Rows `z ≤ R` (kept) and `(1 + r) z ≤ R` (row 1). -/
noncomputable def slackA (r : ℝ) : Matrix (Fin 2) (Fin 1) ℝ := !![1; 1 + r]

/-- **The bound has no slack.** With the multiplier 1 on row 0, `resid = r`, `gap = 0` and the
point `z = R` of the box puts row 1 at `b_1 + bound` exactly. So a computed `resid` or `gap` that
rounds below the exact value gives a bound that is exceeded (the floating-point assumption of
`cert_sound_of_le`). -/
theorem bound_tight {r R : ℝ} (hr : 0 ≤ r) (hR : 0 ≤ R) :
    InPoly (slackA r) ![R, R] (fun _ => False) (fun i => i = 0) ![R] ∧
      (∀ q, |(![R] : Fin 1 → ℝ) q| ≤ R) ∧
      ((slackA r) *ᵥ ![R]) 1 = R + bound (slackA r) ![R, R] 1 ![1, 0] R := by
  have hres : ∀ q, |resVec (slackA r) 1 ![1, 0] q| = r := by
    intro q; fin_cases q
    simp [resVec, slackA, vecMul, dotProduct, Fin.sum_univ_two, abs_of_nonneg hr]
  have hresid : resid (slackA r) 1 ![1, 0] = r := by
    apply le_antisymm
    · exact resid_le hr fun q => (hres q).le
    · have := abs_le_resid (slackA r) 1 ![1, 0] 0
      rw [hres 0] at this; exact this
  have hgap : gap ![R, R] 1 ![1, 0] = 0 := by
    simp [gap, dotProduct, Fin.sum_univ_two]
  refine ⟨?_, ?_, ?_⟩
  · intro i hi; subst hi
    refine ⟨?_, fun h => h.elim⟩
    simp [slackA, mulVec, dotProduct]
  · intro q; fin_cases q; simp [abs_of_nonneg hR]
  · unfold bound
    rw [hresid, hgap]
    simp [slackA, mulVec, dotProduct]
    ring

/-- Rows `z₂ ≤ 0` (kept) and `r z₁ + z₂ ≤ 0` (row 1). -/
noncomputable def boxA (r : ℝ) : Matrix (Fin 2) (Fin 2) ℝ := !![0, 1; r, 1]

/-- **The box is needed.** The certificate `l = (1, 0)` has residual `(r, 0)` and gap 0; outside
the box row 1 is violated by more than any bound. -/
theorem outside_box {r : ℝ} (hr : 0 < r) (M : ℝ) :
    resVec (boxA r) 1 ![1, 0] = ![r, 0] ∧ gap ![0, 0] 1 ![1, 0] = 0 ∧
      ∃ z, InPoly (boxA r) ![0, 0] (fun _ => False) (fun i => i = 0) z ∧
        M < ((boxA r) *ᵥ z) 1 := by
  refine ⟨?_, ?_, ![(|M| + 1) / r, 0], ?_, ?_⟩
  · ext q; fin_cases q <;> simp [resVec, boxA, vecMul, dotProduct, Fin.sum_univ_two]
  · simp [gap, dotProduct, Fin.sum_univ_two]
  · intro i hi; subst hi
    refine ⟨?_, fun h => h.elim⟩
    simp [boxA, mulVec, dotProduct, Fin.sum_univ_two]
  · have e : ((boxA r) *ᵥ ![(|M| + 1) / r, 0]) 1 = |M| + 1 := by
      simp [boxA, mulVec, dotProduct, Fin.sum_univ_two]
      field_simp
    rw [e]
    linarith [le_abs_self M]

/-- **A gap inside the margin changes the feasible set (review F6).** Rows `z ≤ 1` (kept) and
`z ≤ 1 - δ` (row 1): the certificate `l = (1, 0)` has residual 0 and gap `δ`, so it passes the
check for `δ ≤ eps_k`, yet `z = 1` is a kept point that the original rows exclude. -/
theorem margin_changes_set {δ : ℝ} (hδ : 0 < δ) :
    resVec (!![1; 1] : Matrix (Fin 2) (Fin 1) ℝ) 1 ![1, 0] = 0 ∧
      gap ![1, 1 - δ] 1 ![1, 0] = δ ∧
      InPoly (!![1; 1] : Matrix (Fin 2) (Fin 1) ℝ) ![1, 1 - δ] (fun _ => False)
        (fun i => i = 0) ![1] ∧
      ¬ InPoly (!![1; 1] : Matrix (Fin 2) (Fin 1) ℝ) ![1, 1 - δ] (fun _ => False)
        (fun _ => True) ![1] := by
  refine ⟨?_, ?_, ?_, ?_⟩
  · ext q; fin_cases q; simp [resVec, vecMul, dotProduct, Fin.sum_univ_two]
  · simp [gap, dotProduct, Fin.sum_univ_two]
  · intro i hi; subst hi
    refine ⟨?_, fun h => h.elim⟩
    simp [mulVec, dotProduct]
  · intro h
    have := (h 1 trivial).1
    simp [mulVec, dotProduct] at this
    linarith

/-- Rows `x ≤ 1` (an `A` row), `θ ≤ 1` (a theta row) and `x + θ ≤ 2` (an `A` row, removed: the sum
of the other two). -/
noncomputable def thA : Matrix (Fin 3) (Fin 2) ℝ := !![1, 0; 0, 1; 1, 1]
noncomputable def thB : Fin 3 → ℝ := ![1, 1, 2]
noncomputable def thL : Fin 3 → ℝ := ![1, 1, 0]

/-- **(d) for `A`-row tight sets needs the interior of `Θ`.** The certificate of row 2 is exact
(residual 0, gap 0) and uses the theta row 1. At `(1, 1)` (on the boundary `θ = 1`) and at
`(1, 1/2)` the kept `A` row 0 is tight at both, so the reduced `A`-row tight sets agree (`{0}`),
while row 2 is tight only at the first point: the original `A`-row tight sets differ (`{0, 2}`
and `{0}`). -/
theorem theta_support_boundary :
    resVec thA 2 thL = 0 ∧ gap thB 2 thL = 0 ∧
      InPoly thA thB (fun _ => False) (fun _ => True) ![1, 1] ∧
      InPoly thA thB (fun _ => False) (fun _ => True) ![1, 1 / 2] ∧
      (thA *ᵥ ![1, 1]) 0 = thB 0 ∧ (thA *ᵥ ![1, 1 / 2]) 0 = thB 0 ∧
      (thA *ᵥ ![1, 1]) 2 = thB 2 ∧ (thA *ᵥ ![1, 1 / 2]) 2 < thB 2 := by
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · ext q; fin_cases q <;> simp [resVec, thA, thL, vecMul, dotProduct, Fin.sum_univ_three]
  · simp [gap, thB, thL, dotProduct, Fin.sum_univ_three]; norm_num
  · intro i _
    refine ⟨?_, fun h => h.elim⟩
    fin_cases i <;> simp [thA, thB, mulVec, dotProduct, Fin.sum_univ_two] <;> norm_num
  · intro i _
    refine ⟨?_, fun h => h.elim⟩
    fin_cases i <;> simp [thA, thB, mulVec, dotProduct, Fin.sum_univ_two] <;> norm_num
  · simp [thA, thB, mulVec, dotProduct, Fin.sum_univ_two]
  · simp [thA, thB, mulVec, dotProduct, Fin.sum_univ_two]
  · simp [thA, thB, mulVec, dotProduct, Fin.sum_univ_two]; norm_num
  · simp [thA, thB, mulVec, dotProduct, Fin.sum_univ_two]; norm_num

end DepRows

end Rpopt
