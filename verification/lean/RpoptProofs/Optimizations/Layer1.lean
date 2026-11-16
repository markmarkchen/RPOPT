/-
Layer 1 (`mplcp_decide.rs`, merged in main 6a44485). Under the defaults it is a fallback for the rank-1
refusals of reason 5: main's pass refuses when row `c` of the tableau fails its symmetry test against
column `c`. The fallback decides the facet again from the data. The pivot and the multipliers of
`a_c = Σ_j μ_j a_j` come from the Gram system of the original rows (`decide::dependency`, through
`refined_dependency`), and the facet law of the active multipliers from the KKT system of the active
set (`kkt_lambda`). It then enumerates the members `A + {c} - {j}`, `j ∈ P⁻`.

* `tableau_sign_symm`: an exact tableau of a symmetric `M` is sign-symmetric, `T a b = σ T b a` with
  `σ = -1` exactly when one of `a`, `b` lies in `A`. So the asymmetry that layer 2 reads as the error of
  a tableau is 0 in exact arithmetic, and the reason-5 test never fails there (`reason5_exact`): the
  fallback is entered only in floating point.
* `pivotMeasure`, `measure_pos_iff`, `tableau_nonzero_sound`, `layer_verdict_exact`: the scale-free
  measure is positive exactly when the pivot is, so a tableau verdict "nonzero" above any threshold
  `τ ≥ 0` agrees with the rows. The floor `NONZERO_FLOOR`, `K`, `E_MIN` and the error estimate are
  vacuous in the model.
* `KKTFacet`, `kkt_facet_law`, `kkt_facet_exists`, `kkt_facet_kernel`, `KKTFacet.affine`: the KKT
  system that `kkt_lambda` solves, with the active rows scaled, has exactly one solution when the
  active set has a tableau. Its multipliers, unscaled, are the tableau's law on `A`, its `x` is the
  region's primal law, and the solves per column combine to the solution at `θ`.
* `layer_law_eq`, `layer_piece_iff`, `layer_tie_iff`, `layer1_route`, `layer1_cover_ray`: so the pieces,
  the tie test and the strict argmin read from the KKT law are those of the rank-1 lemmas, and the
  fallback's candidates are `routeCand`, the `hcover` of `reach_mixed_facets`.
-/
import RpoptProofs.Optimizations.RhoRouting

open Matrix Filter Topology

set_option linter.unusedSectionVars false

namespace Rpopt

/-! ### Exact tableaux are sign-symmetric (layer 2's error is 0; reason 5 never fires) -/

section SignSymm

variable {ι : Type*} [Fintype ι] [DecidableEq ι]

/-- The change of a solution when the nonbasic variables move by `y`: `w` by `wOf A (T y) y`, `z` by
`zOf A (T y) y`, and the two are related by `M`. -/
theorem tableau_change {M : Matrix ι ι ℝ} {r : ι → ℝ} {A : Finset ι} {ρ : ι → ℝ}
    {T : Matrix ι ι ℝ} (h : IsTableau M r A ρ T) (y : ι → ℝ) :
    wOf A (T *ᵥ y) y = M *ᵥ zOf A (T *ᵥ y) y := by
  have s1 : wOf A (ρ + T *ᵥ y) y = r + M *ᵥ zOf A (ρ + T *ᵥ y) y := (h _ _).mpr (by simp)
  have s0 : wOf A ρ 0 = r + M *ᵥ zOf A ρ 0 := (h _ _).mpr (by simp)
  have ew : wOf A (T *ᵥ y) y = wOf A (ρ + T *ᵥ y) y - wOf A ρ 0 := by
    funext i; by_cases hi : i ∈ A <;> simp [wOf, hi]
  have ez : zOf A (T *ᵥ y) y = zOf A (ρ + T *ᵥ y) y - zOf A ρ 0 := by
    funext i; by_cases hi : i ∈ A <;> simp [zOf, hi]
  rw [ew, ez, mulVec_sub, s1, s0]
  abel

/-- The pairing of the multiplier change along `y_a` with the slack change along `y_b`. -/
theorem pair_single (A : Finset ι) (T : Matrix ι ι ℝ) (a b : ι) :
    zOf A (T *ᵥ Pi.single a 1) (Pi.single a 1) ⬝ᵥ wOf A (T *ᵥ Pi.single b 1) (Pi.single b 1) =
      (if b ∈ A then T b a else 0) + (if a ∈ A then 0 else T a b) := by
  have hT : ∀ k i, (T *ᵥ Pi.single k (1 : ℝ)) i = T i k := fun k i => by
    simp [mulVec, dotProduct, Pi.single_apply]
  have e : zOf A (T *ᵥ Pi.single a 1) (Pi.single a 1) ⬝ᵥ wOf A (T *ᵥ Pi.single b 1) (Pi.single b 1) =
      (fun i => if i ∈ A then T i a else 0) ⬝ᵥ Pi.single b 1 +
        Pi.single a 1 ⬝ᵥ (fun i => if i ∈ A then 0 else T i b) := by
    simp only [dotProduct, ← Finset.sum_add_distrib]
    refine Finset.sum_congr rfl fun i _ => ?_
    by_cases hi : i ∈ A <;> simp [zOf, wOf, hi, hT]
  rw [e, dotProduct_single, single_dotProduct]
  simp

/-- **Exact tableaux are sign-symmetric.** For a symmetric `M`, `T a b = σ T b a` with `σ = 1` when
`a` and `b` are both in `A` or both outside, and `σ = -1` otherwise. In the code's terms (row `a`
holds `z_a` for `a ∈ A` and `w_a` otherwise; column `b` holds `w_b` for `b ∈ A` and `z_b` otherwise),
`σ = -1` exactly when the row and the column variable are of the same kind: the rule of
`row_check_aligned` and `pair_error`. So their asymmetry is 0 on an exact tableau. -/
theorem tableau_sign_symm {M : Matrix ι ι ℝ} {r : ι → ℝ} {A : Finset ι} {ρ : ι → ℝ}
    {T : Matrix ι ι ℝ} (h : IsTableau M r A ρ T) (hM : Mᵀ = M) (a b : ι) :
    T a b = (if (a ∈ A ↔ b ∈ A) then 1 else -1) * T b a := by
  have key : zOf A (T *ᵥ Pi.single a 1) (Pi.single a 1) ⬝ᵥ wOf A (T *ᵥ Pi.single b 1) (Pi.single b 1) =
      zOf A (T *ᵥ Pi.single b 1) (Pi.single b 1) ⬝ᵥ wOf A (T *ᵥ Pi.single a 1) (Pi.single a 1) := by
    rw [tableau_change h, tableau_change h, dotProduct_mulVec, ← mulVec_transpose, hM,
      dotProduct_comm]
  rw [pair_single, pair_single] at key
  by_cases ha : a ∈ A <;> by_cases hb : b ∈ A <;> simp [ha, hb] at key ⊢ <;> linarith

/-- **Reason 5 is a floating-point event.** The rank-1 symmetry test compares row `c` with column `c`
on the active pairs, `T c j = -T j c` for `j ∈ A` (mplcp.rs 1905, `T[c, col w_j]` against
`mi = -T[i, kk]`). Every exact tableau of a symmetric `M` passes it, at any pivot. -/
theorem reason5_exact {M : Matrix ι ι ℝ} {r : ι → ℝ} {A : Finset ι} {ρ : ι → ℝ}
    {T : Matrix ι ι ℝ} (h : IsTableau M r A ρ T) (hM : Mᵀ = M) {c j : ι} (hc : c ∉ A)
    (hj : j ∈ A) : T c j = -T j c := by
  rw [tableau_sign_symm h hM c j]
  simp [hc, hj]

end SignSymm

/-! ### Q2: the floor of a tableau verdict is vacuous in exact arithmetic -/

section Floor

variable {ι : Type*} [Fintype ι] [DecidableEq ι]

/-- The scale-free pivot measure of `pivot_measure` (column `c` holds `z_c`): the largest of
`|T c c| / M_cc` and `|T k c| / √(M_kk M_cc)` over the other slack rows `k ∉ A`. -/
noncomputable def pivotMeasure (M T : Matrix ι ι ℝ) (A : Finset ι) (c : ι) : ℝ :=
  (Finset.univ.filter fun k => k ∉ A ∧ k ≠ c).fold max (|T c c| / M c c)
    fun k => |T k c| / Real.sqrt (M k k * M c c)

/-- The pivot part, the cheap path's first reading, is a lower bound of the measure. -/
theorem pivotPart_le_measure (M T : Matrix ι ι ℝ) (A : Finset ι) (c : ι) :
    |T c c| / M c c ≤ pivotMeasure M T A c :=
  (Finset.le_fold_max _).mpr (Or.inl le_rfl)

/-- Every column entry is a lower bound of the measure (the argmax entry of `measure_argmax`). -/
theorem column_le_measure (M T : Matrix ι ι ℝ) (A : Finset ι) {c k : ι} (hk : k ∉ A)
    (hkc : k ≠ c) : |T k c| / Real.sqrt (M k k * M c c) ≤ pivotMeasure M T A c :=
  (Finset.le_fold_max _).mpr (Or.inr ⟨k, Finset.mem_filter.mpr ⟨Finset.mem_univ k, hk, hkc⟩, le_rfl⟩)

/-- **The measure is positive exactly when the pivot is nonzero** (`M` positive semidefinite): a zero
pivot forces a zero slack column (`slack_column_zero_of_pivot_zero`), and a nonzero pivot is
positive with `0 < T c c ≤ M_cc`. -/
theorem measure_pos_iff {M : Matrix ι ι ℝ} {r : ι → ℝ} {A : Finset ι} {ρ : ι → ℝ}
    {T : Matrix ι ι ℝ} (h : IsTableau M r A ρ T) (hM : M.PosSemidef) {c : ι} (hc : c ∉ A) :
    0 < pivotMeasure M T A c ↔ T c c ≠ 0 := by
  constructor
  · intro hpos h0
    have hcol := slack_column_zero_of_pivot_zero h hM hc h0
    have hle : pivotMeasure M T A c ≤ 0 := by
      unfold pivotMeasure
      rw [Finset.fold_max_le]
      refine ⟨by simp [h0], fun k hk => ?_⟩
      have hk' := (Finset.mem_filter.mp hk).2
      simp [hcol k hk'.1]
    linarith
  · intro hne
    have hpos : 0 < T c c := lt_of_le_of_ne (pivot_nonneg h hM hc) (Ne.symm hne)
    have hMcc : 0 < M c c := lt_of_lt_of_le hpos (tableau_diag_le h hM hc)
    exact lt_of_lt_of_le (div_pos (abs_pos.mpr hne) hMcc) (pivotPart_le_measure M T A c)

variable {κ : Type*} [Fintype κ]

/-- **A tableau verdict "nonzero" is sound for any threshold `τ ≥ 0`.** If a lower bound `ℓ` of the
measure (the pivot part, a column entry, or the measure itself) exceeds `τ`, then `rho > 0`. In the
code `τ = max(K max(err, E_MIN), NONZERO_FLOOR)`; in the model only `τ ≥ 0` is used. -/
theorem tableau_nonzero_sound {Ax : Matrix ι κ ℝ} {Hinv : Matrix κ κ ℝ} (hH : Hinv.PosDef)
    {r : ι → ℝ} {A : Finset ι} {ρ : ι → ℝ} {T : Matrix ι ι ℝ}
    (h : IsTableau (Ax * Hinv * Axᵀ) r A ρ T) {c : ι} (hc : c ∉ A)
    (hinjA : ∀ u : ι → ℝ, (∀ i, i ∉ A → u i = 0) →
      (∀ k ∈ A, ((Ax * Hinv * Axᵀ) *ᵥ u) k = 0) → u = 0)
    {μ : ι → ℝ} (hgram : ∀ k ∈ A, ∑ j ∈ A, (Ax * Hinv * Axᵀ) k j * μ j = (Ax * Hinv * Axᵀ) k c)
    {τ ℓ : ℝ} (hτ : 0 ≤ τ) (hℓ : ℓ ≤ pivotMeasure (Ax * Hinv * Axᵀ) T A c) (hcl : τ < ℓ) :
    0 < rhoQ Ax Hinv A c μ := by
  have hM := psd_of_posDef hH Ax
  have hne := (measure_pos_iff h hM hc).mp (by linarith)
  exact (pivot_pos_iff_rho_pos h hc hinjA hgram).mp
    (lt_of_le_of_ne (pivot_nonneg h hM hc) (Ne.symm hne))

/-- **Q2: the verdict of `dependency` is the exact one for every threshold.** "Nonzero from the
tableau when `τ < ℓ`, else the rows decide" says nonzero exactly when `rho > 0` and zero exactly when
`rho = 0`, whatever `τ ≥ 0` is. So the floor 1e-3 only chooses which of two equal verdicts is read. -/
theorem layer_verdict_exact {Ax : Matrix ι κ ℝ} {Hinv : Matrix κ κ ℝ} (hH : Hinv.PosDef)
    {r : ι → ℝ} {A : Finset ι} {ρ : ι → ℝ} {T : Matrix ι ι ℝ}
    (h : IsTableau (Ax * Hinv * Axᵀ) r A ρ T) {c : ι} (hc : c ∉ A)
    (hinjA : ∀ u : ι → ℝ, (∀ i, i ∉ A → u i = 0) →
      (∀ k ∈ A, ((Ax * Hinv * Axᵀ) *ᵥ u) k = 0) → u = 0)
    {μ : ι → ℝ} (hgram : ∀ k ∈ A, ∑ j ∈ A, (Ax * Hinv * Axᵀ) k j * μ j = (Ax * Hinv * Axᵀ) k c)
    {τ ℓ : ℝ} (hτ : 0 ≤ τ) (hℓ : ℓ ≤ pivotMeasure (Ax * Hinv * Axᵀ) T A c) :
    ((τ < ℓ ∨ 0 < rhoQ Ax Hinv A c μ) ↔ 0 < rhoQ Ax Hinv A c μ) ∧
      ((¬ τ < ℓ ∧ rhoQ Ax Hinv A c μ = 0) ↔ rhoQ Ax Hinv A c μ = 0) := by
  have sound := fun hcl => tableau_nonzero_sound hH h hc hinjA hgram hτ hℓ hcl
  refine ⟨⟨fun hv => hv.elim sound id, Or.inr⟩, ⟨fun hv => hv.2, fun h0 => ⟨fun hcl => ?_, h0⟩⟩⟩
  have := sound hcl
  linarith

end Floor

/-! ### The KKT facet law of `kkt_lambda` -/

section KKT

variable {n m p : Type*} [Fintype n] [Fintype m] [Fintype p] [DecidableEq n] [DecidableEq m]

/-- The KKT system of the active set `B` that `kkt_lambda` solves at `θ`, with the rows of `A`
scaled by `s` (the code takes `s_i = 1 / ‖a_i‖` and returns `s_i λ̃_i`):
`H x + (Fθ + c) + (D_s A)ᵀ λ̃ = 0`, `(D_s A x)_i = (D_s (b + Sθ))_i` for `i ∈ B`, and `λ̃ = 0` off
`B` (the code's unknowns are `λ̃` on `B` only). -/
structure KKTFacet (H : Matrix n n ℝ) (A : Matrix m n ℝ) (b : m → ℝ) (c : n → ℝ)
    (S : Matrix m p ℝ) (F : Matrix n p ℝ) (B : Finset m) (s : m → ℝ) (θ : p → ℝ)
    (x : n → ℝ) (lt : m → ℝ) : Prop where
  stat : H *ᵥ x + (F *ᵥ θ + c) + (diagonal s * A)ᵀ *ᵥ lt = 0
  tight : ∀ i ∈ B, ((diagonal s * A) *ᵥ x) i = (diagonal s *ᵥ (b + S *ᵥ θ)) i
  off : ∀ i, i ∉ B → lt i = 0

theorem scaled_mulVec_transpose (s : m → ℝ) (A : Matrix m n ℝ) (l : m → ℝ) :
    (diagonal s * A)ᵀ *ᵥ l = Aᵀ *ᵥ fun i => s i * l i := by
  rw [transpose_mul, diagonal_transpose, ← mulVec_mulVec]
  congr 1
  funext i
  exact mulVec_diagonal s l i

theorem scaled_mulVec (s : m → ℝ) (A : Matrix m n ℝ) (x : n → ℝ) (i : m) :
    ((diagonal s * A) *ᵥ x) i = s i * (A *ᵥ x) i := by
  rw [← mulVec_mulVec, mulVec_diagonal]

variable {H : Matrix n n ℝ} {A : Matrix m n ℝ} {b : m → ℝ} {c : n → ℝ} {S : Matrix m p ℝ}
  {F : Matrix n p ℝ} {B : Finset m} {s : m → ℝ}

/-- **The KKT facet law is the region's law.** If the active set `B` has a tableau at `θ`, every
solution of the scaled KKT system has `s_i λ̃_i = ρ_i` on `B` (the tableau's multipliers, which
`law_eq_kkt` reads) and `x = x(λ)`, the region's primal law. No row scaling with `s_i ≠ 0` changes
the result. -/
theorem kkt_facet_law (hH : IsUnit H.det) (hs : ∀ i ∈ B, s i ≠ 0) {θ : p → ℝ} {ρ : m → ℝ}
    {T : Matrix m m ℝ} (htab : IsTableau (lcpM H A) (lcpRhs H A b c S F θ) B ρ T) {x : n → ℝ}
    {lt : m → ℝ} (hk : KKTFacet H A b c S F B s θ x lt) :
    (∀ i ∈ B, s i * lt i = ρ i) ∧ x = primalOf H A F c θ (basicZ B ρ) := by
  set lam : m → ℝ := fun i => s i * lt i with hlam
  have hst : H *ᵥ x + (F *ᵥ θ + c) + Aᵀ *ᵥ lam = 0 := by
    rw [hlam, ← scaled_mulVec_transpose]; exact hk.stat
  have hx : x = primalOf H A F c θ lam := by
    have e1 : H *ᵥ x = -(F *ᵥ θ + c + Aᵀ *ᵥ lam) := by linear_combination hst
    have e2 := congrArg (fun v => H⁻¹ *ᵥ v) e1
    simp only [mulVec_mulVec, nonsing_inv_mul H hH, one_mulVec] at e2
    rw [e2, primalOf, mulVec_neg]
  have hz : ∀ i, i ∉ B → lam i = 0 := fun i hi => by simp [lam, hk.off i hi]
  have hw : ∀ i ∈ B, (lcpRhs H A b c S F θ + lcpM H A *ᵥ lam) i = 0 := by
    intro i hi
    rw [← slack_primalOf, ← hx]
    have e := hk.tight i hi
    rw [scaled_mulVec, mulVec_diagonal] at e
    have e' := mul_left_cancel₀ (hs i hi) e
    simp [e']
  obtain ⟨h1, -⟩ := law_eq_kkt htab hz hw
  have hlamB : lam = basicZ B ρ := by
    funext i
    by_cases hi : i ∈ B
    · simp only [basicZ, zOf, hi, ↓reduceIte]; exact h1 i hi
    · simp only [basicZ, zOf, hi, ↓reduceIte, Pi.zero_apply]; exact hz i hi
  exact ⟨fun i hi => h1 i hi, hx.trans (by rw [hlamB])⟩

/-- **The KKT system has a solution**: the region's primal law with the tableau multipliers, scaled. -/
theorem kkt_facet_exists (hH : IsUnit H.det) (hs : ∀ i ∈ B, s i ≠ 0) {θ : p → ℝ} {ρ : m → ℝ}
    {T : Matrix m m ℝ} (htab : IsTableau (lcpM H A) (lcpRhs H A b c S F θ) B ρ T) :
    KKTFacet H A b c S F B s θ (primalOf H A F c θ (basicZ B ρ))
      (fun i => if i ∈ B then ρ i / s i else 0) where
  stat := by
    rw [scaled_mulVec_transpose]
    have e : (fun i => s i * (if i ∈ B then ρ i / s i else 0)) = basicZ B ρ := by
      funext i
      by_cases hi : i ∈ B
      · simp only [hi, ↓reduceIte, basicZ, zOf]; field_simp [hs i hi]
      · simp [basicZ, zOf, hi]
    rw [e]
    exact stationarity_primalOf hH A F c θ _
  tight := by
    intro i hi
    rw [scaled_mulVec, mulVec_diagonal]
    congr 1
    have e := congrFun (slack_primalOf H A b c S F θ (basicZ B ρ)) i
    have hb := congrFun (basic_eq htab) i
    have hw0 : basicW B ρ i = 0 := by simp [basicW, wOf, hi]
    simp only [Pi.sub_apply] at e
    linarith
  off := fun i hi => by simp [hi]

/-- Adding a solution of the homogeneous system (`b = 0`, `c = 0`, `θ = 0`). -/
theorem KKTFacet.add {θ : p → ℝ} {x lt x0 l0} (h : KKTFacet H A b c S F B s θ x lt)
    (h0 : KKTFacet H A 0 0 S F B s 0 x0 l0) :
    KKTFacet H A b c S F B s θ (x + x0) (lt + l0) where
  stat := by
    have e1 := h.stat
    have e0 := h0.stat
    rw [mulVec_zero, add_zero, add_zero] at e0
    rw [mulVec_add, mulVec_add]
    calc H *ᵥ x + H *ᵥ x0 + (F *ᵥ θ + c) + ((diagonal s * A)ᵀ *ᵥ lt + (diagonal s * A)ᵀ *ᵥ l0)
        = (H *ᵥ x + (F *ᵥ θ + c) + (diagonal s * A)ᵀ *ᵥ lt) +
            (H *ᵥ x0 + (diagonal s * A)ᵀ *ᵥ l0) := by abel
      _ = 0 := by rw [e1, e0, add_zero]
  tight := by
    intro i hi
    have e1 := h.tight i hi
    have e0 := h0.tight i hi
    rw [mulVec_zero, add_zero, mulVec_zero, Pi.zero_apply] at e0
    rw [mulVec_add, Pi.add_apply, e1, e0, add_zero]
  off := fun i hi => by simp [h.off i hi, h0.off i hi]

/-- **The KKT matrix of an active set with a tableau is nonsingular.** A solution of the homogeneous
system is zero, in `x` and in the multipliers. So in exact arithmetic the LU of `kkt_lambda` does not
fail and its solution is unique: the fallback's refusal on a singular KKT system is a floating-point
event. -/
theorem kkt_facet_kernel (hH : IsUnit H.det) (hs : ∀ i ∈ B, s i ≠ 0) {θ : p → ℝ} {ρ : m → ℝ}
    {T : Matrix m m ℝ} (htab : IsTableau (lcpM H A) (lcpRhs H A b c S F θ) B ρ T) {x0 : n → ℝ}
    {l0 : m → ℝ} (h0 : KKTFacet H A 0 0 S F B s 0 x0 l0) : x0 = 0 ∧ l0 = 0 := by
  have e := kkt_facet_exists hH hs htab
  obtain ⟨l1, x1⟩ := kkt_facet_law hH hs htab e
  obtain ⟨l2, x2⟩ := kkt_facet_law hH hs htab (e.add h0)
  refine ⟨?_, funext fun i => ?_⟩
  · have := x2.trans x1.symm
    simpa using this
  · by_cases hi : i ∈ B
    · have e2 := (l2 i hi).trans (l1 i hi).symm
      simp only [Pi.add_apply, mul_add] at e2
      have e3 : s i * l0 i = 0 := by linarith
      exact (mul_eq_zero.mp e3).resolve_left (hs i hi)
    · exact h0.off i hi

theorem mulVec_eq_sum_single [DecidableEq p] {q : Type*} [Fintype q] (F : Matrix q p ℝ)
    (θ : p → ℝ) : F *ᵥ θ = ∑ k, θ k • F *ᵥ Pi.single k 1 := by
  conv_lhs => rw [← Finset.univ_sum_single θ]
  rw [mulVec_sum]
  refine Finset.sum_congr rfl fun k _ => ?_
  rw [← mulVec_smul]
  congr 1
  funext i
  by_cases hik : i = k
  · subst hik; simp
  · simp [hik]

/-- **The solves per column combine to the law.** If `(x₀, λ̃₀)` solves the system of the constant
column (`θ = 0`) and `(x_k, λ̃_k)` the system of column `k` (`b = 0`, `c = 0`, `θ = e_k`), the
combination `x₀ + Σ θ_k x_k`, `λ̃₀ + Σ θ_k λ̃_k` solves the system at `θ`. So the row
`(λ₀, λ₁, …)` that `kkt_lambda` returns for an active row is the affine law
`θ ↦ λ₀ + Σ θ_k λ_k`, the layout of `Tab::rho`. -/
theorem KKTFacet.affine [DecidableEq p] {x0 : n → ℝ} {l0 : m → ℝ} {xk : p → n → ℝ}
    {lk : p → m → ℝ} (h0 : KKTFacet H A b c S F B s 0 x0 l0)
    (hk : ∀ k, KKTFacet H A 0 0 S F B s (Pi.single k 1) (xk k) (lk k)) (θ : p → ℝ) :
    KKTFacet H A b c S F B s θ (x0 + ∑ k, θ k • xk k) (l0 + ∑ k, θ k • lk k) where
  stat := by
    have e0 := h0.stat
    rw [mulVec_zero, zero_add] at e0
    have ek : ∀ k, H *ᵥ xk k + F *ᵥ Pi.single k 1 + (diagonal s * A)ᵀ *ᵥ lk k = 0 := fun k => by
      have := (hk k).stat
      rwa [add_zero] at this
    rw [mulVec_eq_sum_single F θ]
    simp only [mulVec_add, mulVec_sum, mulVec_smul]
    calc H *ᵥ x0 + ∑ k, θ k • H *ᵥ xk k + (∑ k, θ k • F *ᵥ Pi.single k 1 + c) +
          ((diagonal s * A)ᵀ *ᵥ l0 + ∑ k, θ k • (diagonal s * A)ᵀ *ᵥ lk k)
        = (H *ᵥ x0 + c + (diagonal s * A)ᵀ *ᵥ l0) +
            ∑ k, θ k • (H *ᵥ xk k + F *ᵥ Pi.single k 1 + (diagonal s * A)ᵀ *ᵥ lk k) := by
          simp only [smul_add, Finset.sum_add_distrib]; abel
      _ = 0 := by
          rw [e0, zero_add]
          exact Finset.sum_eq_zero fun k _ => by rw [ek k, smul_zero]
  tight := by
    intro i hi
    have e0 := h0.tight i hi
    rw [mulVec_zero, add_zero] at e0
    have ek : ∀ k, ((diagonal s * A) *ᵥ xk k) i = (diagonal s *ᵥ (S *ᵥ Pi.single k 1)) i :=
      fun k => by
        have := (hk k).tight i hi
        rwa [zero_add] at this
    rw [mulVec_eq_sum_single S θ]
    simp only [mulVec_add, mulVec_sum, mulVec_smul, Pi.add_apply, Finset.sum_apply,
      Pi.smul_apply, smul_eq_mul, e0, ek]
  off := fun i hi => by
    simp [Finset.sum_apply, h0.off i hi, fun k => (hk k).off i hi]

end KKT

/-! ### Q1: the fallback's members, pieces and ties are those of the rank-1 lemmas -/

section Layer

variable {n m p : Type*} [Fintype n] [Fintype m] [Fintype p] [DecidableEq n] [DecidableEq m]

/-- **The law the layer reads is the tableau's law on `A`.** With a tableau of `B` at every `θ` and a
solution of the scaled KKT system at every `θ`, the unscaled multipliers `s_i λ̃_i(θ)` are `ρ_i(θ)`
on `B`. -/
theorem layer_law_eq {H : Matrix n n ℝ} (hH : IsUnit H.det) {A : Matrix m n ℝ} {b : m → ℝ}
    {cq : n → ℝ} {S : Matrix m p ℝ} {F : Matrix n p ℝ} {B : Finset m} {ρ : (p → ℝ) → m → ℝ}
    {T : Matrix m m ℝ} (htab : ∀ θ, IsTableau (lcpM H A) (lcpRhs H A b cq S F θ) B (ρ θ) T)
    {s : m → ℝ} (hs : ∀ i ∈ B, s i ≠ 0) {lt : (p → ℝ) → m → ℝ}
    (hkkt : ∀ θ, ∃ x, KKTFacet H A b cq S F B s θ x (lt θ)) :
    ∀ θ, ∀ i ∈ B, s i * lt θ i = ρ θ i := by
  intro θ i hi
  obtain ⟨x, hx⟩ := hkkt θ
  exact (kkt_facet_law hH hs (htab θ) hx).1 i hi

variable {ι : Type*} [Fintype ι] [DecidableEq ι] {Θ : Type*}

/-- **The layer's cut is the piece.** On the facet (`D = 0`, in the region), for a law `lam` equal to
`ρ` on `A` (the KKT law, `layer_law_eq`), the code's cuts `μ_k λ_j - μ_j λ_k ≤ 0` for all `k ∈ P⁻`
(mplcp.rs 2109, 2139-2153) hold exactly on the piece `CRj` of `on_facet`. -/
theorem layer_piece_iff {M : Matrix ι ι ℝ} {r : Θ → ι → ℝ} {A : Finset ι} {ρ : Θ → ι → ℝ}
    {T : Matrix ι ι ℝ} {c : ι} {μ : ι → ℝ} (H : DepFacet M r A ρ T c μ) {j : ι} (hj : j ∈ A)
    (hμj : 0 < μ j) {θ : Θ} (hD : DepFacet.D ρ c θ = 0) (hR : ∀ i, 0 ≤ ρ θ i) {lam : ι → ℝ}
    (hlam : ∀ i ∈ A, lam i = ρ θ i) :
    θ ∈ DepFacet.CRj ρ T c μ j ↔ ∀ k ∈ A, 0 < μ k → μ k * lam j - μ j * lam k ≤ 0 := by
  rw [H.on_facet hj hμj hD hR]
  refine forall₂_congr fun k hk => imp_congr_right fun hμk => ?_
  rw [hlam j hj, hlam k hk, div_le_div_iff₀ hμj hμk]
  constructor <;> intro hh <;> nlinarith

/-- **The tie test reads the same functions.** On any set `E` of parameters where the law `lam`
equals `ρ` on `A`, two members tie (`μ_k λ_j = μ_j λ_k`, the test of reasons 7 and 8) with the KKT law
exactly when they tie with the tableau law. So a whole-facet tie still goes to the walk. -/
theorem layer_tie_iff {E : Set Θ} {A : Finset ι} {ρ lam : Θ → ι → ℝ}
    (hlam : ∀ θ ∈ E, ∀ i ∈ A, lam θ i = ρ θ i) {μ : ι → ℝ} {j k : ι} (hj : j ∈ A) (hk : k ∈ A) :
    (∀ θ ∈ E, μ k * lam θ j = μ j * lam θ k) ↔ (∀ θ ∈ E, μ k * ρ θ j = μ j * ρ θ k) := by
  refine forall₂_congr fun θ hθ => ?_
  rw [hlam θ hθ j hj, hlam θ hθ k hk]

/-- The members of a rank-1 facet in `routeCand` are the set `S` of `returned_mem_S`. -/
theorem routeCand_zero {N : ℕ} (A : Finset (Fin N)) (c : Fin N) (μ : Fin N → ℝ) :
    routeCand A c μ 0 = ↑((A.filter fun k => 0 < μ k).image (DepFacet.Bj A c)) := by
  ext C
  simp only [routeCand, lt_irrefl, ↓reduceIte, Set.mem_ofPred_eq, Finset.coe_image,
    Finset.coe_filter, Set.mem_image]
  constructor
  · rintro ⟨j, hj, hμ, rfl⟩
    exact ⟨j, ⟨hj, hμ⟩, rfl⟩
  · rintro ⟨j, ⟨hj, hμ⟩, rfl⟩
    exact ⟨j, hj, hμ, rfl⟩

end Layer

section Route

variable {N : ℕ} {nx p : Type*} [Fintype nx] [DecidableEq nx] [Fintype p] [DecidableEq p]

/-- **Q1: the fallback returns the rank-1 members.** The setting of `single_row_route` for the QP
`min ½ xᵀHx + (Fθ + cq)ᵀx, Ax x ≤ b + Sθ` (`M = Ax H⁻¹ Axᵀ`, `r = lcpRhs`), with the decisions the
layer takes from the data: `μ` the Gram solution (`hgram`, `refined_dependency`), and the strict argmin
read from the KKT law `s_i λ̃_i(θ₀)` of `kkt_lambda` (`hkkt`). Near `θ₀`, every basis that is
lexico-feasible at a point across the facet is in `routeCand`; at `rho = 0` that is a member
`A + {c} - {j}`, `j ∈ P⁻` (`routeCand_zero`). -/
theorem layer1_route {H : Matrix nx nx ℝ} (hH : H.PosDef) {Ax : Matrix (Fin N) nx ℝ}
    {b : Fin N → ℝ} {cq : nx → ℝ} {S : Matrix (Fin N) p ℝ} {F : Matrix nx p ℝ}
    {A : Finset (Fin N)} {ρ : (p → ℝ) → Fin N → ℝ} {T : Matrix (Fin N) (Fin N) ℝ}
    (htab : ∀ θ, IsTableau (lcpM H Ax) (lcpRhs H Ax b cq S F θ) A (ρ θ) T)
    (hcont : ∀ i, Continuous fun θ => ρ θ i) {c : Fin N} (hc : c ∉ A) {h : (p → ℝ) → ℝ}
    {γc : ℝ} (hcrow : ∀ θ, ρ θ c = γc * h θ) (hγ : γc < 0)
    (hinjA : ∀ u : Fin N → ℝ, (∀ i, i ∉ A → u i = 0) →
      (∀ k ∈ A, ((Ax * H⁻¹ * Axᵀ) *ᵥ u) k = 0) → u = 0)
    {μ : Fin N → ℝ}
    (hgram : ∀ k ∈ A, ∑ j ∈ A, (Ax * H⁻¹ * Axᵀ) k j * μ j = (Ax * H⁻¹ * Axᵀ) k c)
    {θ₁ : p → ℝ} (hP : LexFeasible (lexRows A (ρ θ₁) T)) {θ₀ : p → ℝ} (h0 : h θ₀ = 0)
    (hrel : ∀ i, i ≠ c → 0 < ρ θ₀ i) {s : Fin N → ℝ} (hs : ∀ i ∈ A, s i ≠ 0)
    {lt : (p → ℝ) → Fin N → ℝ} (hkkt : ∀ θ, ∃ x, KKTFacet H Ax b cq S F A s θ x (lt θ))
    (hmin : rhoQ Ax H⁻¹ A c μ = 0 → (∃ j ∈ A, 0 < μ j) →
      ∃ j ∈ A, 0 < μ j ∧ ∀ i ∈ A, i ≠ j → 0 < μ i →
        s j * lt θ₀ j / μ j < s i * lt θ₀ i / μ i) :
    ∀ᶠ θ in 𝓝 θ₀, 0 < h θ → ∀ (C : Finset (Fin N)) (LC : Fin N → Fin (N + 1) → ℝ)
      (TC : Matrix (Fin N) (Fin N) ℝ), IsLexTableau (lcpM H Ax) (lcpRhs H Ax b cq S F θ) C LC TC →
        LexFeasible LC → C ∈ routeCand A c μ (rhoQ Ax H⁻¹ A c μ) := by
  have hlaw := layer_law_eq ((isUnit_iff_isUnit_det H).mp hH.isUnit) htab hs hkkt
  have hmin' : rhoQ Ax H⁻¹ A c μ = 0 → (∃ j ∈ A, 0 < μ j) →
      ∃ j ∈ A, 0 < μ j ∧ ∀ i ∈ A, i ≠ j → 0 < μ i → ρ θ₀ j / μ j < ρ θ₀ i / μ i := by
    intro h1 h2
    obtain ⟨j, hj, hμj, hlt⟩ := hmin h1 h2
    refine ⟨j, hj, hμj, fun i hi hij hμi => ?_⟩
    have := hlt i hi hij hμi
    rwa [hlaw θ₀ j hj, hlaw θ₀ i hi] at this
  exact single_row_route hH.inv htab hcont hc hcrow hγ hinjA hgram hP h0 hrel hmin'

/-- **Q1 in the form `reach_mixed_facets` needs.** A basis lexico-feasible on a ray leaving `θ₀` across
the facet (what the walk returns) is in `routeCand` with the layer's `μ` and the strict argmin of the
KKT law: the `hcover` hypothesis on the facets the fallback settles. -/
theorem layer1_cover_ray {H : Matrix nx nx ℝ} (hH : H.PosDef) {Ax : Matrix (Fin N) nx ℝ}
    {b : Fin N → ℝ} {cq : nx → ℝ} {S : Matrix (Fin N) p ℝ} {F : Matrix nx p ℝ}
    {A : Finset (Fin N)} {ρ : (p → ℝ) → Fin N → ℝ} {T : Matrix (Fin N) (Fin N) ℝ}
    (htab : ∀ θ, IsTableau (lcpM H Ax) (lcpRhs H Ax b cq S F θ) A (ρ θ) T)
    (hcont : ∀ i, Continuous fun θ => ρ θ i) {c : Fin N} (hc : c ∉ A) {h : (p → ℝ) → ℝ}
    {γc : ℝ} (hcrow : ∀ θ, ρ θ c = γc * h θ) (hγ : γc < 0)
    (hinjA : ∀ u : Fin N → ℝ, (∀ i, i ∉ A → u i = 0) →
      (∀ k ∈ A, ((Ax * H⁻¹ * Axᵀ) *ᵥ u) k = 0) → u = 0)
    {μ : Fin N → ℝ}
    (hgram : ∀ k ∈ A, ∑ j ∈ A, (Ax * H⁻¹ * Axᵀ) k j * μ j = (Ax * H⁻¹ * Axᵀ) k c)
    {θ₁ : p → ℝ} (hP : LexFeasible (lexRows A (ρ θ₁) T)) {θ₀ : p → ℝ} (h0 : h θ₀ = 0)
    (hrel : ∀ i, i ≠ c → 0 < ρ θ₀ i) {s : Fin N → ℝ} (hs : ∀ i ∈ A, s i ≠ 0)
    {lt : (p → ℝ) → Fin N → ℝ} (hkkt : ∀ θ, ∃ x, KKTFacet H Ax b cq S F A s θ x (lt θ))
    (hmin : rhoQ Ax H⁻¹ A c μ = 0 → (∃ j ∈ A, 0 < μ j) →
      ∃ j ∈ A, 0 < μ j ∧ ∀ i ∈ A, i ≠ j → 0 < μ i →
        s j * lt θ₀ j / μ j < s i * lt θ₀ i / μ i)
    {φ : ℝ → p → ℝ} (hφ : Tendsto φ (𝓝[>] 0) (𝓝 θ₀)) (hφh : ∀ᶠ t in 𝓝[>] (0 : ℝ), 0 < h (φ t))
    {C : Finset (Fin N)}
    (hC : ∀ᶠ t in 𝓝[>] (0 : ℝ), ∃ (LC : Fin N → Fin (N + 1) → ℝ) (TC : Matrix (Fin N) (Fin N) ℝ),
      IsLexTableau (lcpM H Ax) (lcpRhs H Ax b cq S F (φ t)) C LC TC ∧ LexFeasible LC) :
    C ∈ routeCand A c μ (rhoQ Ax H⁻¹ A c μ) := by
  have e := hφ.eventually (layer1_route hH htab hcont hc hcrow hγ hinjA hgram hP h0 hrel hs hkkt
    hmin)
  obtain ⟨t, ht, hth, LC, TC, hL, hF⟩ := (e.and (hφh.and hC)).exists
  exact ht hth C LC TC hL hF

end Route

end Rpopt
