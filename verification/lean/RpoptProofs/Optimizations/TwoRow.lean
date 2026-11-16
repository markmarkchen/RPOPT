/-
The two-row emptiness test of rank1-cost (bit 2 of `MPLCP_R1COST`, on by default; lines at 5ab53dc):
mplcp.rs `two_row_empty` (2569-2591), called in `rank1_members_flat` (2502-2513) before the DAQP
filter, only when `coord_bound >= 0`.

A member's polytope is the facet polytope of the region in facet coordinates `θ = N θ_f - b g`
(rows normalised, 2381-2399) with the member's cuts appended (2430-2466, normalised by `nrm`), so
every row is a unit vector. A Chebyshev ball `(c, r)` of unit rows has `e_i·c + r ≤ f_i`.

* `row_of_ball`: a Euclidean ball inside the half-space of a unit row gives that row inequality.
* `one_row_radius`, `two_row_radius`: on `|c|_∞ ≤ B`, `r ≤ f_i + |e_i|₁ B` and
  `2 r ≤ f_i + f_j + |e_i + e_j|₁ B`.
* `two_row_skip_exact`: the `continue` on `f_i + f_j ≥ 2ρ` (2580-2582) skips no proof when `B ≥ 0`.
* `two_row_empty_sound`: when the test fires, every ball with centre in the box has `r < ρ`.
* `facet_coord_abs_le`: a facet point whose parameter lies in the box `lo ≤ θ ≤ hi` has
  `|θ_f,k| ≤ coord_bound` (the chain of `daqp_box_certificate`).
* `two_row_no_ball`: if the member's piece lies in the box and in the tested rows, the test at
  `ρ = 5e-10` leaves it no Euclidean ball of radius above `1e-9`: the LP rule
  (`s.x[d1] > 1e-9`, 2535) discards the same members in exact arithmetic.
-/
import RpoptProofs.Foundations.Farkas

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

variable {δ : Type*} [Fintype δ]

/-- **A ball inside a unit row's half-space.** If every point within `r` of `c` satisfies
`e·x ≤ f` and `e·e = 1`, then `e·c + r ≤ f` (the point `c + r e`). -/
theorem row_of_ball {e : δ → ℝ} {f : ℝ} (hunit : e ⬝ᵥ e = 1) {c : δ → ℝ} {r : ℝ}
    (hball : ∀ x : δ → ℝ, (x - c) ⬝ᵥ (x - c) ≤ r ^ 2 → e ⬝ᵥ x ≤ f) : e ⬝ᵥ c + r ≤ f := by
  have hx : (c + r • e - c) ⬝ᵥ (c + r • e - c) ≤ r ^ 2 := by
    rw [add_sub_cancel_left, smul_dotProduct, dotProduct_smul, hunit]
    simp only [smul_eq_mul]; nlinarith
  have := hball (c + r • e) hx
  rw [dotProduct_add, dotProduct_smul, hunit, smul_eq_mul, mul_one] at this
  exact this

/-- **One row.** On `|c|_∞ ≤ B`, a ball of a unit row has `r ≤ f + |e|₁ B`. -/
theorem one_row_radius {e c : δ → ℝ} {f B r : ℝ} (hrow : e ⬝ᵥ c + r ≤ f)
    (hc : ∀ k, |c k| ≤ B) : r ≤ f + (∑ k, |e k|) * B := by
  have := dot_le_l1_mul_bound e c hc
  linarith

/-- **Two rows.** On `|c|_∞ ≤ B`, a ball of two unit rows has `2 r ≤ f_i + f_j + |e_i + e_j|₁ B`. -/
theorem two_row_radius {ei ej c : δ → ℝ} {fi fj B r : ℝ} (hi : ei ⬝ᵥ c + r ≤ fi)
    (hj : ej ⬝ᵥ c + r ≤ fj) (hc : ∀ k, |c k| ≤ B) :
    2 * r ≤ fi + fj + (∑ k, |ei k + ej k|) * B := by
  have h := dot_le_l1_mul_bound (ei + ej) c hc
  rw [add_dotProduct] at h
  simp only [Pi.add_apply] at h
  linarith

/-- `two_row_empty` (2569-2591): a cut row `i ≥ base` proves the bound alone, or with an earlier
row `j < i` whose offsets satisfy `f_i + f_j < 2ρ` (the others are skipped). -/
def TwoRowFires {m : ℕ} (e : Fin m → δ → ℝ) (f : Fin m → ℝ) (base : ℕ) (B ρ : ℝ) : Prop :=
  ∃ i : Fin m, base ≤ i.val ∧ (f i + (∑ k, |e i k|) * B < ρ ∨
    ∃ j : Fin m, j < i ∧ f i + f j < 2 * ρ ∧ f i + f j + (∑ k, |e i k + e j k|) * B < 2 * ρ)

/-- **The skip loses nothing.** With `B ≥ 0`, a pair with `f_i + f_j ≥ 2ρ` cannot pass the
two-row test. -/
theorem two_row_skip_exact {ei ej : δ → ℝ} {fi fj B ρ : ℝ} (hB : 0 ≤ B) (hgap : 2 * ρ ≤ fi + fj) :
    ¬ fi + fj + (∑ k, |ei k + ej k|) * B < 2 * ρ := by
  have : 0 ≤ (∑ k, |ei k + ej k|) * B :=
    mul_nonneg (Finset.sum_nonneg fun k _ => abs_nonneg _) hB
  linarith

/-- **Soundness of `two_row_empty`.** When the test fires, every ball of the rows whose centre
satisfies `|c|_∞ ≤ B` has radius below `ρ`. -/
theorem two_row_empty_sound {m : ℕ} {e : Fin m → δ → ℝ} {f : Fin m → ℝ} {base : ℕ} {B ρ : ℝ}
    (hfire : TwoRowFires e f base B ρ) {c : δ → ℝ} {r : ℝ} (hrows : ∀ i, e i ⬝ᵥ c + r ≤ f i)
    (hc : ∀ k, |c k| ≤ B) : r < ρ := by
  obtain ⟨i, _, h | ⟨j, _, _, h⟩⟩ := hfire
  · exact lt_of_le_of_lt (one_row_radius (hrows i) hc) h
  · have := two_row_radius (hrows i) (hrows j) hc
    linarith

/-- **Facet coordinates in the box.** If `θ = N θ_f + b₀ g` (`Nᵀ N = 1`, `Nᵀ g = 0`) lies in
`lo ≤ θ ≤ hi`, every coordinate of `θ_f` is at most `coord_bound = √(Σ_k max(lo_k², hi_k²))`. -/
theorem facet_coord_abs_le {π : Type*} [Fintype π] [DecidableEq δ] (N : Matrix π δ ℝ) (g : π → ℝ)
    (hN : Nᵀ * N = 1) (hNg : Nᵀ *ᵥ g = 0) (b0 : ℝ) (lo hi : π → ℝ) (θf : δ → ℝ)
    (hbox : ∀ k, lo k ≤ (N *ᵥ θf + b0 • g) k ∧ (N *ᵥ θf + b0 • g) k ≤ hi k) :
    ∀ k, |θf k| ≤ Real.sqrt (∑ k, max (lo k ^ 2) (hi k ^ 2)) := by
  intro k
  have hs : θf ⬝ᵥ θf ≤ ∑ k, max (lo k ^ 2) (hi k ^ 2) :=
    (facet_coord_le N g hN hNg θf b0).trans (box_sq_le lo hi _ hbox)
  have hk : θf k ^ 2 ≤ θf ⬝ᵥ θf := by
    simp only [dotProduct]
    have := Finset.single_le_sum (f := fun j => θf j * θf j)
      (fun j _ => mul_self_nonneg (θf j)) (Finset.mem_univ k)
    simpa [sq] using this
  exact Real.abs_le_sqrt (hk.trans hs)

/-- **The member the test discards has no ball of radius above `1e-9`.** Let `P` be the member's
piece in facet coordinates: its points satisfy the tested unit rows, and their parameters lie in the
box (`theta_bbox`). If `two_row_empty` fires with `B = coord_bound` and `ρ = 5e-10`, no Euclidean
ball of radius above `1e-9` lies in `P`. The LP emits a member only for a radius above `1e-9`, so in
exact arithmetic it discards the same member. -/
theorem two_row_no_ball {π : Type*} [Fintype π] [DecidableEq δ] (N : Matrix π δ ℝ) (g : π → ℝ)
    (hN : Nᵀ * N = 1) (hNg : Nᵀ *ᵥ g = 0) (b0 : ℝ) (lo hi : π → ℝ) {m : ℕ}
    (e : Fin m → δ → ℝ) (f : Fin m → ℝ) (hunit : ∀ i, e i ⬝ᵥ e i = 1) (base : ℕ)
    (hfire : TwoRowFires e f base (Real.sqrt (∑ k, max (lo k ^ 2) (hi k ^ 2))) (5 / 10 ^ 10))
    (P : Set (δ → ℝ)) (hProws : ∀ x ∈ P, ∀ i, e i ⬝ᵥ x ≤ f i)
    (hPbox : ∀ x ∈ P, ∀ k, lo k ≤ (N *ᵥ x + b0 • g) k ∧ (N *ᵥ x + b0 • g) k ≤ hi k) :
    ¬ ∃ c : δ → ℝ, ∃ r : ℝ, 1 / 10 ^ 9 < r ∧ ∀ x : δ → ℝ, (x - c) ⬝ᵥ (x - c) ≤ r ^ 2 → x ∈ P := by
  rintro ⟨c, r, hr, hball⟩
  have hcP : c ∈ P := hball c (by rw [sub_self, zero_dotProduct]; positivity)
  have hrows : ∀ i, e i ⬝ᵥ c + r ≤ f i := fun i =>
    row_of_ball (hunit i) fun x hx => hProws x (hball x hx) i
  have hc := facet_coord_abs_le N g hN hNg b0 lo hi c (hPbox c hcP)
  have := two_row_empty_sound hfire hrows hc
  linarith

end Rpopt
