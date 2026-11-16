/-
A per-facet mix of two ways of settling a facet (proposal, no code): (F) the facet search, and (C) a
test of the facet's candidate bases (the toggle `A xor {v}` of a single-row facet, the members
`A + {c} - {j}` of a rank-1 facet) for a certified nonempty, lexico-feasible region. Facets with two or
more vanishing rows keep (F).

* `reach_mixed_facets`: if (C) is chosen only on facets where it returns every neighbour (F) would,
  and both return only regions of a set `G`, then any per-facet choice explores at least what (F)
  explores and nothing outside `G`. So the mix inherits (F)'s completeness, with no new condition.
* `reach_mixed`: the per-region choice, a special case.
* `no_toggle_tableau_of_zero_pivot`: a zero pivot on pair `c` leaves `A xor {c}` without a tableau, so it
  is no region. This is the case split of a single-row facet: a nonzero pivot (Case 1, neighbour
  `A xor {c}`) or a zero one (rank 1, `A + {c}` dependent, neighbours among `A + {c} - {j}`).
-/
import RpoptProofs.Optimizations.IndexFirst

namespace Rpopt

/-- **A per-facet mix is complete when (C) covers (F) wherever it is chosen.** `nbr x F y`: the facet
search of facet `F` of region `x` returns `y`; `cand x F y`: the test of facet `F` returns `y`;
`choose x F`: facet `F` of `x` is settled by the test. -/
theorem reach_mixed_facets {α φ : Type*} {nbr cand : α → φ → α → Prop} {G : Set α} {s : α}
    (choose : α → φ → Prop) [∀ x F, Decidable (choose x F)]
    (hcover : ∀ x F y, choose x F → nbr x F y → cand x F y)
    (hFG : ∀ x F y, nbr x F y → y ∈ G) (hCG : ∀ x F y, cand x F y → y ∈ G) (hs : s ∈ G) :
    Reach (fun x y => ∃ F, nbr x F y) s ⊆
        Reach (fun x y => ∃ F, if choose x F then cand x F y else nbr x F y) s ∧
      Reach (fun x y => ∃ F, if choose x F then cand x F y else nbr x F y) s ⊆ G := by
  constructor
  · intro x hx
    induction hx with
    | refl => exact start_mem_reach _ _
    | @tail b c _ hab ih =>
      obtain ⟨F, hF⟩ := hab
      refine reach_closed ih ⟨F, ?_⟩
      by_cases hc : choose b F
      · rw [if_pos hc]; exact hcover b F c hc hF
      · rw [if_neg hc]; exact hF
  · intro x hx
    induction hx with
    | refl => exact hs
    | @tail b c _ hab _ =>
      obtain ⟨F, hF⟩ := hab
      by_cases hc : choose b F
      · rw [if_pos hc] at hF; exact hCG b F c hF
      · rw [if_neg hc] at hF; exact hFG b F c hF

/-- **The per-region choice** (every facet of `x` settled the same way). -/
theorem reach_mixed {α : Type*} {adjF adjC : α → α → Prop} {G : Set α} {s : α} (choose : α → Prop)
    [DecidablePred choose] (hsub : ∀ x y, adjF x y → adjC x y)
    (hFG : ∀ x y, adjF x y → y ∈ G) (hCG : ∀ x y, adjC x y → y ∈ G) (hs : s ∈ G) :
    Reach adjF s ⊆ Reach (fun x y => if choose x then adjC x y else adjF x y) s ∧
      Reach (fun x y => if choose x then adjC x y else adjF x y) s ⊆ G := by
  constructor
  · intro x hx
    induction hx with
    | refl => exact start_mem_reach _ _
    | @tail b c _ hab ih =>
      refine reach_closed ih ?_
      by_cases hc : choose b
      · rw [if_pos hc]; exact hsub b c hab
      · rw [if_neg hc]; exact hab
  · intro x hx
    induction hx with
    | refl => exact hs
    | @tail b c _ hab _ =>
      by_cases hc : choose b
      · rw [if_pos hc] at hab; exact hCG b c hab
      · rw [if_neg hc] at hab; exact hFG b c hab

/-- **A zero pivot leaves the toggled basis without a tableau** (the contrapositive of
`pivot_ne_zero_of_toggle`): then `A xor {c}` is no region, and the facet's candidates are the subsets
`A + {c} - {j}`. -/
theorem no_toggle_tableau_of_zero_pivot {ι : Type*} [Fintype ι] [DecidableEq ι]
    {M : Matrix ι ι ℝ} {r : ι → ℝ} {B : Finset ι} {ρ : ι → ℝ} {T : Matrix ι ι ℝ} {c : ι}
    (h : IsTableau M r B ρ T) (h0 : T c c = 0) :
    ¬ ∃ (ρ' : ι → ℝ) (T' : Matrix ι ι ℝ), IsTableau M r (toggle B c) ρ' T' := by
  rintro ⟨ρ', T', h'⟩
  exact pivot_ne_zero_of_toggle h h' h0

end Rpopt
