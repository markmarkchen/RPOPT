/-
The reason-3 fix (merged in main 05e7aee): `rank1_case2` and the branch `tve <= PTOL` of the Case-1
fast path in `adjacent` ask the rows (`refined_dependency`, `rho = r' Q⁻¹ r / M_cc` with
`r = a_c - Σ_j μ_j a_j` and `μ` from the Gram system `M_AA μ = M_Ac`) for any pivot measure up to
`MEASURE_RHO_MAX`. A facet decided zero goes to `rank1_case2`, and to the walk if rank-1 refuses.

`rhoQ` is the numerator `r' Q⁻¹ r`; the code divides it by `M_cc > 0`, which changes no sign.

* `pivot_eq_quad`, `pivot_eq_rho_tableau`: the pivot `T c c` of a slack row is `r' Q⁻¹ r` for the
  residual with the multipliers of the tableau column (`μ_i = -T i c`).
* `gram_eq_column`, `rho_eq_pivot`: with independent active rows the Gram solution is that column,
  so in exact arithmetic `rho · M_cc = T c c`. `pivot_pos_iff_rho_pos`,
  `toggle_tableau_iff_rho_pos`: the pivot is positive, and the toggle `A + {c}` has a tableau,
  exactly when `rho > 0`.
* Q1, `rho = 0` (any `μ`): `dependent_toggle_no_tableau` (no tableau of `A + {c}`),
  `dependent_toggle_cols` (its columns of `M` are dependent: a singular KKT system) and
  `dependent_toggle_flat` (all its rows are tight only on the facet hyperplane, so it has no
  full-dimensional region). The old toggle of such a facet could only be refused.
* Q2: `single_row_route`: near a relative-interior point of a single-row facet, every
  lexico-feasible basis across lies in `routeCand`: the toggle when `rho > 0`, a member
  `A + {c} - {j}`, `j ∈ P⁻`, when `rho = 0` (strict argmin; nothing when `P⁻` is empty).
  `route_cover_ray`: the same for a basis lexico-feasible on a ray leaving that point, which is what
  the walk returns. This is the `hcover` hypothesis of `reach_mixed_facets` on these facets.
-/
import RpoptProofs.Optimizations.MixedSearch
import RpoptProofs.Optimizations.PivotGap

open Matrix Filter Topology

set_option linter.unusedSectionVars false

namespace Rpopt

section Rho

variable {ι κ : Type*} [Fintype ι] [DecidableEq ι] [Fintype κ]

/-- The residual `a_c - Σ_{j ∈ A} μ_j a_j` of `refined_dependency`. -/
def resid (Ax : Matrix ι κ ℝ) (A : Finset ι) (c : ι) (μ : ι → ℝ) : κ → ℝ :=
  Ax c - ∑ j ∈ A, μ j • Ax j

/-- `r' Q⁻¹ r`, the numerator of `rho` (the code divides by `M_cc`). -/
def rhoQ (Ax : Matrix ι κ ℝ) (Hinv : Matrix κ κ ℝ) (A : Finset ι) (c : ι) (μ : ι → ℝ) : ℝ :=
  resid Ax A c μ ⬝ᵥ (Hinv *ᵥ resid Ax A c μ)

theorem psd_of_posDef {Hinv : Matrix κ κ ℝ} (hH : Hinv.PosDef) (Ax : Matrix ι κ ℝ) :
    (Ax * Hinv * Axᵀ).PosSemidef := by
  have := hH.posSemidef.mul_mul_conjTranspose_same Ax
  rwa [conjTranspose_eq_transpose_of_trivial] at this

theorem rhoQ_nonneg {Hinv : Matrix κ κ ℝ} (hH : Hinv.PosDef) (Ax : Matrix ι κ ℝ) (A : Finset ι)
    (c : ι) (μ : ι → ℝ) : 0 ≤ rhoQ Ax Hinv A c μ := by
  simpa [rhoQ] using hH.posSemidef.dotProduct_mulVec_nonneg (resid Ax A c μ)

theorem toggle_of_not_mem {A : Finset ι} {c : ι} (hc : c ∉ A) : toggle A c = insert c A := by
  simp [toggle, hc]

/-- `x' (A Q⁻¹ Aᵀ) x = (Aᵀ x)' Q⁻¹ (Aᵀ x)`. -/
theorem quad_mul_transpose (Ax : Matrix ι κ ℝ) (Hinv : Matrix κ κ ℝ) (x : ι → ℝ) :
    x ⬝ᵥ ((Ax * Hinv * Axᵀ) *ᵥ x) = (Axᵀ *ᵥ x) ⬝ᵥ (Hinv *ᵥ (Axᵀ *ᵥ x)) := by
  rw [← mulVec_mulVec, ← mulVec_mulVec, dotProduct_mulVec, ← mulVec_transpose]

/-- `Aᵀ (e_c - μ_A) = a_c - Σ_{j ∈ A} μ_j a_j`. -/
theorem transpose_mulVec_resid (Ax : Matrix ι κ ℝ) (A : Finset ι) (c : ι) (μ : ι → ℝ) :
    Axᵀ *ᵥ (Pi.single c 1 - fun i => if i ∈ A then μ i else 0) = resid Ax A c μ := by
  funext p
  simp only [resid, mulVec_sub, Pi.sub_apply, Finset.sum_apply, Pi.smul_apply, smul_eq_mul]
  congr 1
  · simp [mulVec, dotProduct, Pi.single_apply, transpose_apply]
  · simp only [mulVec, dotProduct, transpose_apply]
    rw [show (∑ i, Ax i p * (if i ∈ A then μ i else 0)) = ∑ i, (if i ∈ A then μ i * Ax i p else 0)
      from Finset.sum_congr rfl fun i _ => by split_ifs <;> ring]
    rw [Finset.sum_ite_mem, Finset.univ_inter]

/-- The change of the multipliers along `z_c`: `e_c` plus the tableau column on `A`. -/
theorem dz_single {A : Finset ι} {T : Matrix ι ι ℝ} {c : ι} (hc : c ∉ A) :
    dz A T (Pi.single c 1) = Pi.single c 1 - fun i => if i ∈ A then -T i c else 0 := by
  funext i
  by_cases hi : i ∈ A
  · have hic : i ≠ c := fun e => hc (e ▸ hi)
    simp [dz, hi, hic, mulVec, dotProduct, Pi.single_apply]
  · simp [dz, hi]

/-- **The pivot is a quadratic form.** For a slack row `c ∉ A`, `T c c = dz' M dz` with `dz` the
change of the multipliers along `z_c`. -/
theorem pivot_eq_quad {M : Matrix ι ι ℝ} {r : ι → ℝ} {A : Finset ι} {ρ : ι → ℝ}
    {T : Matrix ι ι ℝ} (h : IsTableau M r A ρ T) {c : ι} (hc : c ∉ A) :
    T c c = dz A T (Pi.single c 1) ⬝ᵥ (M *ᵥ dz A T (Pi.single c 1)) := by
  have hec : ∀ i ∈ A, (Pi.single c (1 : ℝ) : ι → ℝ) i = 0 := fun i hi => by
    have hic : i ≠ c := fun e => hc (e ▸ hi)
    simp [hic]
  rw [← single_T T c c, tableau_bilin h hec hec]

/-- **The pivot is `rho` of the tableau's own multipliers.** With `M = A Q⁻¹ Aᵀ`,
`T c c = r' Q⁻¹ r` for `r = a_c - Σ_{j ∈ A} μ_j a_j`, `μ_j = -T j c`. -/
theorem pivot_eq_rho_tableau {Ax : Matrix ι κ ℝ} {Hinv : Matrix κ κ ℝ} {r : ι → ℝ}
    {A : Finset ι} {ρ : ι → ℝ} {T : Matrix ι ι ℝ} (h : IsTableau (Ax * Hinv * Axᵀ) r A ρ T)
    {c : ι} (hc : c ∉ A) : T c c = rhoQ Ax Hinv A c (fun i => -T i c) := by
  have e := transpose_mulVec_resid Ax A c (fun i => -T i c)
  rw [pivot_eq_quad h hc, dz_single hc, quad_mul_transpose, e, rhoQ]

/-- **The Gram solution is the tableau column.** With independent active rows, a solution of
`M_AA μ = M_Ac` (the Gram system of `refined_dependency`) is `μ_i = -T i c` on `A`. -/
theorem gram_eq_column {M : Matrix ι ι ℝ} {r : ι → ℝ} {A : Finset ι} {ρ : ι → ℝ}
    {T : Matrix ι ι ℝ} (h : IsTableau M r A ρ T) {c : ι} (hc : c ∉ A)
    (hinjA : ∀ u : ι → ℝ, (∀ i, i ∉ A → u i = 0) → (∀ k ∈ A, (M *ᵥ u) k = 0) → u = 0)
    {μ : ι → ℝ} (hgram : ∀ k ∈ A, ∑ j ∈ A, M k j * μ j = M k c) :
    ∀ i ∈ A, μ i = -T i c := by
  have hec : ∀ i ∈ A, (Pi.single c (1 : ℝ) : ι → ℝ) i = 0 := fun i hi => by
    have hic : i ≠ c := fun e => hc (e ▸ hi)
    simp [hic]
  have hd := tableau_delta h _ hec
  rw [dz_single hc] at hd
  set v : ι → ℝ := fun i => if i ∈ A then μ i + T i c else 0 with hvdef
  have hv : v = (fun i => if i ∈ A then μ i else 0) +
      (Pi.single c 1 - fun i => if i ∈ A then -T i c else 0) - Pi.single c 1 := by
    funext i
    by_cases hi : i ∈ A
    · have hic : i ≠ c := fun e => hc (e ▸ hi)
      simp [v, hi, hic]
    · simp [v, hi]
  have hMv : ∀ k ∈ A, (M *ᵥ v) k = 0 := by
    intro k hk
    have h1 : (M *ᵥ fun i => if i ∈ A then μ i else 0) k = M k c := by
      rw [← hgram k hk]
      simp only [mulVec, dotProduct]
      rw [show (∑ i, M k i * (if i ∈ A then μ i else 0)) = ∑ i, (if i ∈ A then M k i * μ i else 0)
        from Finset.sum_congr rfl fun i _ => by split_ifs <;> ring]
      rw [Finset.sum_ite_mem, Finset.univ_inter]
    have h2 : dw A T (Pi.single c 1) k = 0 := by simp [dw, hk]
    have h3 : (M *ᵥ Pi.single c 1) k = M k c := by
      simp [mulVec, dotProduct, Pi.single_apply]
    rw [hv, mulVec_sub, mulVec_add, Pi.sub_apply, Pi.add_apply, ← hd, h1, h2, h3]
    ring
  have hv0 := hinjA v (fun i hi => by simp [v, hi]) hMv
  intro i hi
  have := congrFun hv0 i
  simp only [v, hi, Pi.zero_apply, ↓reduceIte] at this
  linarith

/-- **`rho` is the pivot** (exact arithmetic): with the Gram solution `μ` and independent active rows,
`r' Q⁻¹ r = T c c`, so `rho = T c c / M_cc`, the pivot part of the scale-free measure. -/
theorem rho_eq_pivot {Ax : Matrix ι κ ℝ} {Hinv : Matrix κ κ ℝ} {r : ι → ℝ} {A : Finset ι}
    {ρ : ι → ℝ} {T : Matrix ι ι ℝ} (h : IsTableau (Ax * Hinv * Axᵀ) r A ρ T) {c : ι} (hc : c ∉ A)
    (hinjA : ∀ u : ι → ℝ, (∀ i, i ∉ A → u i = 0) →
      (∀ k ∈ A, ((Ax * Hinv * Axᵀ) *ᵥ u) k = 0) → u = 0)
    {μ : ι → ℝ} (hgram : ∀ k ∈ A, ∑ j ∈ A, (Ax * Hinv * Axᵀ) k j * μ j = (Ax * Hinv * Axᵀ) k c) :
    rhoQ Ax Hinv A c μ = T c c := by
  have hμ := gram_eq_column h hc hinjA hgram
  have e : resid Ax A c μ = resid Ax A c (fun i => -T i c) := by
    unfold resid
    rw [Finset.sum_congr rfl fun j hj => by rw [hμ j hj]]
  rw [pivot_eq_rho_tableau h hc, rhoQ, rhoQ, e]

/-- The pivot is positive exactly when `rho` is (`Case1.piv_pos`). -/
theorem pivot_pos_iff_rho_pos {Ax : Matrix ι κ ℝ} {Hinv : Matrix κ κ ℝ} {r : ι → ℝ}
    {A : Finset ι} {ρ : ι → ℝ} {T : Matrix ι ι ℝ} (h : IsTableau (Ax * Hinv * Axᵀ) r A ρ T)
    {c : ι} (hc : c ∉ A)
    (hinjA : ∀ u : ι → ℝ, (∀ i, i ∉ A → u i = 0) →
      (∀ k ∈ A, ((Ax * Hinv * Axᵀ) *ᵥ u) k = 0) → u = 0)
    {μ : ι → ℝ} (hgram : ∀ k ∈ A, ∑ j ∈ A, (Ax * Hinv * Axᵀ) k j * μ j = (Ax * Hinv * Axᵀ) k c) :
    0 < T c c ↔ 0 < rhoQ Ax Hinv A c μ := by
  rw [rho_eq_pivot h hc hinjA hgram]

/-- **Case 1 exactly when `rho > 0`.** The toggled basis `A + {c}` has a tableau if and only if
`rho > 0`. -/
theorem toggle_tableau_iff_rho_pos {Ax : Matrix ι κ ℝ} {Hinv : Matrix κ κ ℝ} (hH : Hinv.PosDef)
    {r : ι → ℝ} {A : Finset ι} {ρ : ι → ℝ} {T : Matrix ι ι ℝ}
    (h : IsTableau (Ax * Hinv * Axᵀ) r A ρ T) {c : ι} (hc : c ∉ A)
    (hinjA : ∀ u : ι → ℝ, (∀ i, i ∉ A → u i = 0) →
      (∀ k ∈ A, ((Ax * Hinv * Axᵀ) *ᵥ u) k = 0) → u = 0)
    {μ : ι → ℝ} (hgram : ∀ k ∈ A, ∑ j ∈ A, (Ax * Hinv * Axᵀ) k j * μ j = (Ax * Hinv * Axᵀ) k c) :
    (∃ (ρ' : ι → ℝ) (T' : Matrix ι ι ℝ), IsTableau (Ax * Hinv * Axᵀ) r (toggle A c) ρ' T') ↔
      0 < rhoQ Ax Hinv A c μ := by
  rw [rho_eq_pivot h hc hinjA hgram]
  constructor
  · rintro ⟨ρ', T', h'⟩
    exact lt_of_le_of_ne (pivot_nonneg h (psd_of_posDef hH Ax) hc)
      (Ne.symm (pivot_ne_zero_of_toggle h h'))
  · intro hpos
    exact ⟨_, _, pivot_isTableau h hpos.ne'⟩

/-! ### Q1: at `rho = 0` the toggle `A + {c}` is no region -/

/-- `rho = 0` is the exact dependency `a_c = Σ_{j ∈ A} μ_j a_j`, entrywise. -/
theorem dep_of_rho_zero {Ax : Matrix ι κ ℝ} {Hinv : Matrix κ κ ℝ} (hH : Hinv.PosDef)
    {A : Finset ι} {c : ι} {μ : ι → ℝ} (hrho : rhoQ Ax Hinv A c μ = 0) :
    ∀ p, Ax c p = ∑ j ∈ A, μ j * Ax j p := by
  have hres := residual_zero_of_rho (v := resid Ax A c μ) hH hrho
  intro p
  have := congrFun hres p
  rw [resid, Pi.sub_apply, Finset.sum_apply, Pi.zero_apply, sub_eq_zero] at this
  rw [this]
  exact Finset.sum_congr rfl fun j _ => by rw [Pi.smul_apply, smul_eq_mul]

/-- **Q1, no tableau.** On a facet whose pivot is decided zero by the rows (`rho = 0`, for any `μ`),
the toggled basis `A + {c}` has no tableau at any parameter. -/
theorem dependent_toggle_no_tableau {Θ : Type*} [Nonempty Θ] {Ax : Matrix ι κ ℝ}
    {Hinv : Matrix κ κ ℝ} (hH : Hinv.PosDef) {r : Θ → ι → ℝ} {A : Finset ι} {ρ : Θ → ι → ℝ}
    {T : Matrix ι ι ℝ} {c : ι} {μ : ι → ℝ}
    (htab : ∀ θ, IsTableau (Ax * Hinv * Axᵀ) (r θ) A (ρ θ) T) (hc : c ∉ A)
    (hrho : rhoQ Ax Hinv A c μ = 0)
    (hinjA : ∀ u : ι → ℝ, (∀ i, i ∉ A → u i = 0) →
      (∀ k ∈ A, ((Ax * Hinv * Axᵀ) *ᵥ u) k = 0) → u = 0) (θ : Θ) :
    ¬ ∃ (ρ' : ι → ℝ) (T' : Matrix ι ι ℝ),
      IsTableau (Ax * Hinv * Axᵀ) (r θ) (insert c A) ρ' T' := by
  have H := depFacet_of_rho_zero hH htab hc hrho hinjA
  have h0 : T c c = 0 := by simp [H.row_c c, hc]
  rw [← toggle_of_not_mem hc]
  exact no_toggle_tableau_of_zero_pivot (htab θ) h0

/-- **Q1, dependent columns.** At `rho = 0`, `u = e_c - μ_A` is a nonzero vector supported on
`A + {c}` with `M u = 0`: the KKT system of `A + {c}` is singular (the builder's `Singular`). -/
theorem dependent_toggle_cols {Ax : Matrix ι κ ℝ} {Hinv : Matrix κ κ ℝ} (hH : Hinv.PosDef)
    {A : Finset ι} {c : ι} (hc : c ∉ A) {μ : ι → ℝ} (hrho : rhoQ Ax Hinv A c μ = 0) :
    ∃ u : ι → ℝ, u ≠ 0 ∧ (∀ i, i ∉ insert c A → u i = 0) ∧ (Ax * Hinv * Axᵀ) *ᵥ u = 0 := by
  have hres := residual_zero_of_rho (v := resid Ax A c μ) hH hrho
  refine ⟨Pi.single c 1 - fun i => if i ∈ A then μ i else 0, fun h0 => ?_, fun i hi => ?_, ?_⟩
  · have := congrFun h0 c
    simp [hc] at this
  · rw [Finset.mem_insert, not_or] at hi
    simp [hi.1, hi.2]
  · rw [← mulVec_mulVec, ← mulVec_mulVec, transpose_mulVec_resid, hres, mulVec_zero, mulVec_zero]

/-- **Q1, no full-dimensional region.** At `rho = 0`, every parameter at which some solution of
`w = r + M z` has all slacks of `A + {c}` zero lies on the facet hyperplane `D = 0`. -/
theorem dependent_toggle_flat {Θ : Type*} [Nonempty Θ] {Ax : Matrix ι κ ℝ}
    {Hinv : Matrix κ κ ℝ} (hH : Hinv.PosDef) {r : Θ → ι → ℝ} {A : Finset ι} {ρ : Θ → ι → ℝ}
    {T : Matrix ι ι ℝ} {c : ι} {μ : ι → ℝ}
    (htab : ∀ θ, IsTableau (Ax * Hinv * Axᵀ) (r θ) A (ρ θ) T) (hc : c ∉ A)
    (hrho : rhoQ Ax Hinv A c μ = 0)
    (hinjA : ∀ u : ι → ℝ, (∀ i, i ∉ A → u i = 0) →
      (∀ k ∈ A, ((Ax * Hinv * Axᵀ) *ᵥ u) k = 0) → u = 0)
    {θ : Θ} {w z : ι → ℝ} (hsol : w = r θ + (Ax * Hinv * Axᵀ) *ᵥ z)
    (htight : ∀ i ∈ insert c A, w i = 0) : DepFacet.D ρ c θ = 0 := by
  have H := depFacet_of_rho_zero hH htab hc hrho hinjA
  have e := H.identity hsol
  rw [htight c (Finset.mem_insert_self c A),
    Finset.sum_eq_zero fun j hj => by rw [htight j (Finset.mem_insert_of_mem hj), mul_zero],
    add_zero] at e
  simp only [DepFacet.D]
  linarith

end Rho

/-! ### Q2: the routing of a single-row facet -/

section Route

variable {n : ℕ}

/-- A lexicographic tableau at `ε = 0` is a tableau with the numeric column. -/
theorem isTableau_of_isLexTableau {M : Matrix (Fin n) (Fin n) ℝ} {r : Fin n → ℝ}
    {C : Finset (Fin n)} {LC : Fin n → Fin (n + 1) → ℝ} {TC : Matrix (Fin n) (Fin n) ℝ}
    (h : IsLexTableau M r C LC TC) : IsTableau M r C (fun i => LC i 0) TC := by
  have h0 := h 0
  have e1 : r + pw (n := n) 0 = r := by funext i; simp [pw]
  have e2 : (fun i => evalPoly (LC i) 0) = fun i => LC i 0 := by
    funext i; rw [evalPoly_succ]; simp
  rwa [e1, e2] at h0

/-- The candidates of a single-row facet after the routing: the toggle when `rho > 0`, the
rank-1 members `A + {c} - {j}`, `j ∈ P⁻`, when `rho = 0`. -/
noncomputable def routeCand (A : Finset (Fin n)) (c : Fin n) (μ : Fin n → ℝ) (ρQ : ℝ) :
    Set (Finset (Fin n)) :=
  if 0 < ρQ then {toggle A c} else {C | ∃ j ∈ A, 0 < μ j ∧ C = DepFacet.Bj A c j}

variable {Θ : Type*} [TopologicalSpace Θ] {κ : Type*} [Fintype κ]

/-- **Q2, the routing is complete on a single-row facet.** Let `c ∉ A` be the only row vanishing on
the facet `h = 0` (`ρ_c = γ_c h`, `γ_c < 0`, every other row positive at `θ₀`), with independent
active rows, the Gram solution `μ`, and `A` lexico-feasible somewhere. Near `θ₀`, every basis that
is lexico-feasible at a point across the facet is in `routeCand`: the toggle if `rho > 0`
(`entry_facet_unique_neighbour`), the member of the strict argmin `j` if `rho = 0`
(`returned_mem_S`), and none at all if `rho = 0` and `P⁻` is empty (`no_solution_of_empty`). The
strict argmin is assumed only when `rho = 0` and `P⁻` is nonempty: a tie on the whole facet keeps
the walk. -/
theorem single_row_route {Ax : Matrix (Fin n) κ ℝ} {Hinv : Matrix κ κ ℝ} (hH : Hinv.PosDef)
    {r : Θ → Fin n → ℝ} {A : Finset (Fin n)} {ρ : Θ → Fin n → ℝ} {T : Matrix (Fin n) (Fin n) ℝ}
    (htab : ∀ θ, IsTableau (Ax * Hinv * Axᵀ) (r θ) A (ρ θ) T)
    (hcont : ∀ i, Continuous fun θ => ρ θ i) {c : Fin n} (hc : c ∉ A) {h : Θ → ℝ} {γc : ℝ}
    (hcrow : ∀ θ, ρ θ c = γc * h θ) (hγ : γc < 0)
    (hinjA : ∀ u : Fin n → ℝ, (∀ i, i ∉ A → u i = 0) →
      (∀ k ∈ A, ((Ax * Hinv * Axᵀ) *ᵥ u) k = 0) → u = 0)
    {μ : Fin n → ℝ}
    (hgram : ∀ k ∈ A, ∑ j ∈ A, (Ax * Hinv * Axᵀ) k j * μ j = (Ax * Hinv * Axᵀ) k c)
    {θ₁ : Θ} (hP : LexFeasible (lexRows A (ρ θ₁) T)) {θ₀ : Θ} (h0 : h θ₀ = 0)
    (hrel : ∀ i, i ≠ c → 0 < ρ θ₀ i)
    (hmin : rhoQ Ax Hinv A c μ = 0 → (∃ j ∈ A, 0 < μ j) →
      ∃ j ∈ A, 0 < μ j ∧ ∀ i ∈ A, i ≠ j → 0 < μ i → ρ θ₀ j / μ j < ρ θ₀ i / μ i) :
    ∀ᶠ θ in 𝓝 θ₀, 0 < h θ → ∀ (C : Finset (Fin n)) (LC : Fin n → Fin (n + 1) → ℝ)
      (TC : Matrix (Fin n) (Fin n) ℝ), IsLexTableau (Ax * Hinv * Axᵀ) (r θ) C LC TC →
        LexFeasible LC → C ∈ routeCand A c μ (rhoQ Ax Hinv A c μ) := by
  have hM := psd_of_posDef hH Ax
  have hDpos : ∀ θ, 0 < h θ → 0 < DepFacet.D ρ c θ := fun θ hh => by
    simp only [DepFacet.D, hcrow]; nlinarith
  rcases (rhoQ_nonneg hH Ax A c μ).lt_or_eq with hpos | hzero
  · -- rho > 0: Case 1 with `Z = {c}`
    have hpiv : 0 < T c c := by rw [← rho_eq_pivot (htab θ₀) hc hinjA hgram]; exact hpos
    have H1 : Case1 (Ax * Hinv * Axᵀ) r A ρ T h {c} (fun _ => γc) c :=
      { tab := htab
        v_mem := Finset.mem_singleton_self c
        zero_rows := fun i hi θ => by rw [Finset.mem_singleton.mp hi]; exact hcrow θ
        gam_v := hγ
        gam_others := fun _ hi hic => absurd (Finset.mem_singleton.mp hi) hic
        piv_pos := hpiv
        not_blocked := fun _ hi hic => absurd (Finset.mem_singleton.mp hi) hic }
    have hβ : Fin.tail (H1.L θ₀ c) ≠ 0 := by
      intro h'
      have := congrFun h' c
      simp [Case1.L, lexRows, Fin.tail, hc] at this
    have hrel' : ∀ i, i ∉ ({c} : Finset (Fin n)) → 0 < ρ θ₀ i :=
      fun i hi => hrel i fun e => hi (Finset.mem_singleton.mpr e)
    filter_upwards [entry_facet_unique_neighbour hM H1 hcont h0 hrel'
      (fun _ hi hic => absurd (Finset.mem_singleton.mp hi) hic) (θ₁ := θ₁) hP hβ]
      with θ hθ hh C LC TC hC fC
    simp only [routeCand, hpos, ↓reduceIte, Set.mem_singleton_iff]
    exact (hθ C LC TC hC fC).2.2 hh
  · -- rho = 0: the rank-1 facet
    have hrho : rhoQ Ax Hinv A c μ = 0 := hzero.symm
    have : Nonempty Θ := ⟨θ₀⟩
    have H := depFacet_of_rho_zero hH htab hc hrho hinjA
    have hD₀ : DepFacet.D ρ c θ₀ = 0 := by simp [DepFacet.D, hcrow, h0]
    by_cases hne : ∃ j ∈ A, 0 < μ j
    · obtain ⟨j, hj, hμj, hstrict⟩ := hmin hrho hne
      have hdep := dep_of_rho_zero hH hrho
      have hcolM : ∀ k, (Ax * Hinv * Axᵀ) k c = ∑ i ∈ A, μ i * (Ax * Hinv * Axᵀ) k i :=
        fun k => dep_col_of (Ax * Hinv) Ax hdep k
      have hinj := DepFacet.hinj_of_dependency hc hj hμj.ne' hcolM
        (fun u hu hMu => hinjA u hu fun k _ => by rw [hMu]; rfl)
      filter_upwards [H.returned_mem_S hM hcont hj hμj hD₀
        (fun i hi => hrel i fun e => hc (e ▸ hi)) (fun i _ hic => hrel i hic) hstrict hinj]
        with θ hθ hh C LC TC hC fC
      have hmem := hθ (hDpos θ hh) C (fun i => LC i 0) TC (isTableau_of_isLexTableau hC)
        fun i => (fC i).zero_nonneg
      simp only [routeCand, hrho, lt_irrefl, ↓reduceIte, Set.mem_ofPred_eq]
      obtain ⟨k, hk, hkC⟩ := Finset.mem_image.mp hmem
      obtain ⟨hkA, hμk⟩ := Finset.mem_filter.mp hk
      exact ⟨k, hkA, hμk, hkC.symm⟩
    · simp only [not_exists, not_and, not_lt] at hne
      refine Eventually.of_forall fun θ hh C LC TC hC fC => absurd ?_ (H.no_solution_of_empty hne
        (hDpos θ hh))
      have sol := basic_solves (isTableau_of_isLexTableau hC) fun i => (fC i).zero_nonneg
      exact ⟨_, fun i => by rw [← sol.eq]; exact sol.w_nonneg i⟩

/-- **Q2 in the form `reach_mixed_facets` needs.** A basis that is lexico-feasible on a ray leaving
`θ₀` across the facet (what the walk returns: `walk_sound`, `ray_lexFeasible`, through the
work-tableau link) is in `routeCand`. So on every single-row facet where the routing settles the
facet (`rho > 0`, or `rho = 0` without a tie), the routed result covers the walk's result: the
`hcover` hypothesis. -/
theorem route_cover_ray {Ax : Matrix (Fin n) κ ℝ} {Hinv : Matrix κ κ ℝ} (hH : Hinv.PosDef)
    {r : Θ → Fin n → ℝ} {A : Finset (Fin n)} {ρ : Θ → Fin n → ℝ} {T : Matrix (Fin n) (Fin n) ℝ}
    (htab : ∀ θ, IsTableau (Ax * Hinv * Axᵀ) (r θ) A (ρ θ) T)
    (hcont : ∀ i, Continuous fun θ => ρ θ i) {c : Fin n} (hc : c ∉ A) {h : Θ → ℝ} {γc : ℝ}
    (hcrow : ∀ θ, ρ θ c = γc * h θ) (hγ : γc < 0)
    (hinjA : ∀ u : Fin n → ℝ, (∀ i, i ∉ A → u i = 0) →
      (∀ k ∈ A, ((Ax * Hinv * Axᵀ) *ᵥ u) k = 0) → u = 0)
    {μ : Fin n → ℝ}
    (hgram : ∀ k ∈ A, ∑ j ∈ A, (Ax * Hinv * Axᵀ) k j * μ j = (Ax * Hinv * Axᵀ) k c)
    {θ₁ : Θ} (hP : LexFeasible (lexRows A (ρ θ₁) T)) {θ₀ : Θ} (h0 : h θ₀ = 0)
    (hrel : ∀ i, i ≠ c → 0 < ρ θ₀ i)
    (hmin : rhoQ Ax Hinv A c μ = 0 → (∃ j ∈ A, 0 < μ j) →
      ∃ j ∈ A, 0 < μ j ∧ ∀ i ∈ A, i ≠ j → 0 < μ i → ρ θ₀ j / μ j < ρ θ₀ i / μ i)
    {φ : ℝ → Θ} (hφ : Tendsto φ (𝓝[>] 0) (𝓝 θ₀)) (hφh : ∀ᶠ t in 𝓝[>] (0 : ℝ), 0 < h (φ t))
    {C : Finset (Fin n)}
    (hC : ∀ᶠ t in 𝓝[>] (0 : ℝ), ∃ (LC : Fin n → Fin (n + 1) → ℝ) (TC : Matrix (Fin n) (Fin n) ℝ),
      IsLexTableau (Ax * Hinv * Axᵀ) (r (φ t)) C LC TC ∧ LexFeasible LC) :
    C ∈ routeCand A c μ (rhoQ Ax Hinv A c μ) := by
  have e := hφ.eventually (single_row_route hH htab hcont hc hcrow hγ hinjA hgram hP h0 hrel hmin)
  obtain ⟨t, ht, hth, LC, TC, hL, hF⟩ := (e.and (hφh.and hC)).exists
  exact ht hth C LC TC hL hF

end Route

end Rpopt
