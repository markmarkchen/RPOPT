/-
Neighbours across a facet with several vanishing rows (parked question): do they differ from `A` only
inside the set `Z` of rows vanishing on the facet?

`basis_change_in_Z`: let `A` be valid at a facet point `θ₀` with every row outside `Z` positive there,
and let `A'` be any complementary basis valid at `θ₀` (for example one valid at points converging to
`θ₀`, by continuity of its rows). Then:
* `A' \ A ⊆ Z` always: added rows come from `Z`, because the slacks `w` are unique (`lcp_w_unique`);
* `A \ A' ⊆ Z` when `A'`'s basic multipliers at `θ₀` equal `A`'s, in particular when the multipliers at
  `θ₀` are unique (independent tight rows). Without that, a row of `A` outside `Z` can leave, and the
  rank-1 members `A + {c} - {j}`, `j ∈ P⁻`, are exactly such neighbours.
-/
import RpoptProofs.Tableau
import RpoptProofs.Foundations.LCP

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

variable {ι : Type*} [Fintype ι] [DecidableEq ι]

/-- **A basis valid at a relative-interior facet point differs from `A` inside `Z` on the slack side
always, and on the multiplier side when the multipliers agree.** -/
theorem basis_change_in_Z {M : Matrix ι ι ℝ} (hM : M.PosSemidef) {r : ι → ℝ} {A A' : Finset ι}
    {ρ ρ' : ι → ℝ} {T T' : Matrix ι ι ℝ} (hA : IsTableau M r A ρ T) (hρ : ∀ i, 0 ≤ ρ i)
    (hA' : IsTableau M r A' ρ' T') (hρ' : ∀ i, 0 ≤ ρ' i) {Z : Finset ι}
    (hpos : ∀ i, i ∉ Z → 0 < ρ i) :
    (∀ i, i ∈ A' → i ∉ A → i ∈ Z) ∧
      (basicZ A' ρ' = basicZ A ρ → ∀ j, j ∈ A → j ∉ A' → j ∈ Z) := by
  have hw := lcp_w_unique hM (basic_solves hA hρ) (basic_solves hA' hρ')
  refine ⟨fun i hi hiA => ?_, fun hz j hj hjA' => ?_⟩
  · by_contra hZ
    have h1 := congrFun hw i
    simp only [basicW, wOf, hiA, hi, ↓reduceIte, Pi.zero_apply] at h1
    exact (hpos i hZ).ne' h1
  · by_contra hZ
    have h1 := congrFun hz j
    simp only [basicZ, zOf, hj, hjA', ↓reduceIte, Pi.zero_apply] at h1
    exact (hpos j hZ).ne' h1.symm

end Rpopt
