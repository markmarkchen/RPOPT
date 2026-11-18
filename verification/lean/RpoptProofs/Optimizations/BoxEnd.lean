/-
Round 36, item 3: finding 59 (task #166), the end of the box chain's box on a capped side. With bit 2
of `MPLCP_CHAIN_THIN` a gap above the cap is replaced by `min(g, outer_g)` (boxlp.rs 699-703, at
6cd9b982), `outer_g = max(fl(hi_k - x_k), 0)`, and the end is rebuilt as `fl(x_k + gap)` (1054; the
lower end `fl(x_k - gap)` at 1053). `engine_bound` (311, 335) does the same. In exact arithmetic the end
is `hi_k` (finding 57); in floating point it can fall below `hi_k`.

The model of rounding is the standard one: an operation returns its exact result times `1 + δ`,
`|δ| ≤ u` (`Rounds`), with no underflow and no overflow.
* `capped_hi_err`, `capped_lo_err`: `|e - hi| ≤ (2u + u²)(|x| + |hi|)`; `capped_hi_clamp`: with the
  clamp at 0 of `outer_g` the shortfall `hi - e` has the same bound for every `x`.
* `shortfall_example`: the shortfall is not zero (`x = -3`, `hi = 2^-60`: the end is 0).
* `boxMax_shortfall`, `reject_sound_rounded`: a computed box whose ends fall short of a valid box by
  `s_k`, and a computed `box_max` within `η` of the exact one, reject only rows strictly slack on the
  region whenever `Σ_k |a_k| s_k + η ≤ tol`; `l1_le_sqrt_card`: for a unit row `Σ |a_k| ≤ √n`.
* `capped_screen_sound`: the screen (`reject_by`, mplcp_build.rs 1164, `tol = 1e-7 ru (1 + |f|)`) with
  the capped ends rejects no row that touches the region under that scale condition.
* `exact_form_eq`, `exact_form_le`, `exact_form_valid`, `exact_form_rounded`: the exact form
  `min(x_k + g, hi_k)` of the finding is `x_k + min(g, outer_g)` in exact arithmetic when `x_k ≤ hi_k`,
  never looser, valid, and its only rounding is the uncapped side's.
-/
import RpoptProofs.Optimizations.ChainThin

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

namespace BoxEnd

open ChainThin

/-- The standard model of one floating-point operation: `r` is the exact result `v` rounded with
relative error at most `u` (`u = 2^-53` for round to nearest in binary64), no underflow or overflow. -/
def Rounds (u r v : ℝ) : Prop := |r - v| ≤ u * |v|

/-- **The capped upper end** (1054 with the gap `outer_g`): `d = fl(hi - x)`, `e = fl(x + d)`. -/
theorem capped_hi_err {u x hi d e : ℝ} (hu : 0 ≤ u) (hd : Rounds u d (hi - x))
    (he : Rounds u e (x + d)) : |e - hi| ≤ (2 * u + u ^ 2) * (|x| + |hi|) := by
  unfold Rounds at hd he
  have hhx : |hi - x| ≤ |x| + |hi| := by
    have := abs_sub hi x; linarith [abs_nonneg x]
  have hxd : |x + d| ≤ |hi| + u * |hi - x| := by
    have : x + d = hi + (d - (hi - x)) := by ring
    rw [this]; exact le_trans (abs_add_le _ _) (by linarith)
  have hsplit : e - hi = (e - (x + d)) + (d - (hi - x)) := by ring
  rw [hsplit]
  calc |(e - (x + d)) + (d - (hi - x))| ≤ |e - (x + d)| + |d - (hi - x)| := abs_add_le _ _
    _ ≤ u * |x + d| + u * |hi - x| := add_le_add he hd
    _ ≤ u * (|hi| + u * |hi - x|) + u * |hi - x| := by gcongr
    _ ≤ (2 * u + u ^ 2) * (|x| + |hi|) := by
        have h1 : u * (u * |hi - x|) ≤ u * (u * (|x| + |hi|)) := by gcongr
        have h2 : u * |hi - x| ≤ u * (|x| + |hi|) := by gcongr
        nlinarith [abs_nonneg x, abs_nonneg hi]

/-- **The capped lower end** (1053): `d = fl(x - lo)`, `e = fl(x - d)`. -/
theorem capped_lo_err {u x lo d e : ℝ} (hu : 0 ≤ u) (hd : Rounds u d (x - lo))
    (he : Rounds u e (x - d)) : |e - lo| ≤ (2 * u + u ^ 2) * (|x| + |lo|) := by
  have h := capped_hi_err (x := -x) (hi := -lo) (d := d) (e := -e) hu
    (by unfold Rounds at hd ⊢; rwa [show -lo - -x = x - lo by ring])
    (by unfold Rounds at he ⊢
        rw [show -e - (-x + d) = -(e - (x - d)) by ring, show -x + d = -(x - d) by ring, abs_neg,
          abs_neg]
        exact he)
  rw [show -e - -lo = -(e - lo) by ring, abs_neg, abs_neg, abs_neg] at h
  exact h

/-- **With the clamp at 0** (`outer_g = max(fl(hi - x), 0)`, 699): the end `e = fl(x + outer_g)` falls
below `hi` by at most `(2u + u²)(|x| + |hi|)`, wherever `x` lies (`u < 1`). -/
theorem capped_hi_clamp {u x hi d e : ℝ} (hu : 0 ≤ u) (hu1 : u < 1) (hd : Rounds u d (hi - x))
    (he : Rounds u e (x + max d 0)) : hi - e ≤ (2 * u + u ^ 2) * (|x| + |hi|) := by
  by_cases h0 : 0 ≤ d
  · rw [max_eq_left h0] at he
    have := capped_hi_err hu hd he
    have := neg_abs_le (e - hi)
    linarith
  · push Not at h0
    rw [max_eq_right h0.le, add_zero] at he
    -- d < 0 forces hi < x: rounding keeps the sign
    have hlt : hi - x < 0 := by
      by_contra hge
      push Not at hge
      unfold Rounds at hd
      rw [abs_of_nonneg hge] at hd
      have := neg_abs_le (d - (hi - x))
      nlinarith
    unfold Rounds at he
    have := neg_abs_le (e - x)
    have hb : 0 ≤ (2 * u + u ^ 2) * (|x| + |hi|) - u * |x| := by
      nlinarith [abs_nonneg x, abs_nonneg hi, sq_nonneg u]
    linarith

/-- **The shortfall is not zero.** At `x = -3`, `hi = 2^-60`, `d = 3` is a correct rounding of
`hi - x = 3 + 2^-60` (round to nearest gives it: `2^-60` is below half an ulp of 3, `2^-52`) and
`e = 0 = x + d` is exact, so the end is `0 < hi`. -/
theorem shortfall_example :
    Rounds (1 / 2 ^ 53) 3 (1 / 2 ^ 60 - (-3)) ∧ Rounds (1 / 2 ^ 53) 0 (-3 + 3) ∧
      (0 : ℝ) < 1 / 2 ^ 60 := by
  refine ⟨?_, ?_, by positivity⟩
  · unfold Rounds
    rw [show (3:ℝ) - (1 / 2 ^ 60 - -3) = -(1 / 2 ^ 60) by ring, abs_neg,
      abs_of_pos (by positivity), abs_of_pos (by positivity)]
    norm_num
  · unfold Rounds; norm_num

variable {κ : Type*} [Fintype κ]

/-- **A box whose ends fall short.** If `x` lies in the box `[lo, hi]` and the computed ends satisfy
`lo'_k ≤ lo_k + s_k`, `hi'_k ≥ hi_k - s_k` (`s ≥ 0`), then `a · x ≤ box_max(a, lo', hi') + Σ |a_k| s_k`. -/
theorem boxMax_shortfall {a lo hi lo' hi' s x : κ → ℝ} (hx : InBox lo hi x)
    (hlo : ∀ k, lo' k ≤ lo k + s k) (hhi : ∀ k, hi k - s k ≤ hi' k) :
    a ⬝ᵥ x ≤ boxMax a lo' hi' + ∑ k, |a k| * s k := by
  simp only [dotProduct, boxMax]
  rw [← Finset.sum_add_distrib]
  refine Finset.sum_le_sum fun k _ => ?_
  obtain ⟨h1, h2⟩ := hx k
  have hl := hlo k
  have hh := hhi k
  split_ifs with hp hn
  · rw [abs_of_pos hp]
    nlinarith
  · rw [abs_of_neg hn]
    nlinarith
  · have : a k = 0 := le_antisymm (not_lt.mp hp) (not_lt.mp hn)
    rw [this]; simp

/-- **The screen with rounded ends and a rounded `box_max`** rejects only rows strictly slack at every
point of the valid box: the computed maximum `bm` is within `η` of `box_max(a, lo', hi')` (from below
is what matters), and `Σ |a_k| s_k + η ≤ tol`. -/
theorem reject_sound_rounded {a lo hi lo' hi' s x : κ → ℝ} {f tol η bm : ℝ} (hx : InBox lo hi x)
    (hlo : ∀ k, lo' k ≤ lo k + s k) (hhi : ∀ k, hi k - s k ≤ hi' k)
    (hbm : boxMax a lo' hi' - η ≤ bm) (hscale : ∑ k, |a k| * s k + η ≤ tol)
    (hrej : bm < f - tol) : a ⬝ᵥ x < f := by
  have := boxMax_shortfall (a := a) hx hlo hhi
  linarith

/-- For a unit row (`a · a = 1`, the rows of `lp_path` are normalised), `Σ |a_k| ≤ √n`: here as
`(Σ |a_k|)² ≤ n (a · a)`. -/
theorem l1_le_sqrt_card (a : κ → ℝ) : (∑ k, |a k|) ^ 2 ≤ Fintype.card κ * (a ⬝ᵥ a) := by
  have h := Finset.sum_mul_sq_le_sq_mul_sq Finset.univ (fun k => |a k|) (fun _ => (1:ℝ))
  simp only [mul_one, one_pow, Finset.sum_const, Finset.card_univ, nsmul_eq_mul] at h
  have : ∑ k, |a k| ^ 2 = a ⬝ᵥ a := by
    simp only [dotProduct, sq, abs_mul_abs_self]
  rw [this] at h
  linarith

/-- **The capped side is absorbed by the screen's margin** (finding 59 closed under a scale
condition). The region `P` lies in a valid box `[lo, hi]` (`widened_contains`; on a capped side the end
is the outer bound). The computed box is `[lo', hi']`: on a capped side the end of `capped_hi_clamp`
(or `capped_lo_err`), with `s_k = (2u + u²)(|x_k| + |hi_k|)`; on any other side an end within its own
`s_k` (the uncapped `p_k ± g` and its rounding). If `Σ |a_k| s_k + η ≤ 1e-7 ru (1 + |f|)`, a row that
`reject_by` rejects touches `P` nowhere. -/
theorem capped_screen_sound {P : (κ → ℝ) → Prop} {a lo hi lo' hi' s : κ → ℝ} {f ru η bm : ℝ}
    (hP : ∀ z, P z → InBox lo hi z)
    (hlo : ∀ k, lo' k ≤ lo k + s k) (hhi : ∀ k, hi k - s k ≤ hi' k)
    (hbm : boxMax a lo' hi' - η ≤ bm)
    (hscale : ∑ k, |a k| * s k + η ≤ 1 / 10 ^ 7 * ru * (1 + |f|))
    (hrej : bm < f - 1 / 10 ^ 7 * ru * (1 + |f|)) :
    ¬ ∃ z, P z ∧ a ⬝ᵥ z = f := by
  rintro ⟨z, hz, he⟩
  have := reject_sound_rounded (hP z hz) hlo hhi hbm hscale hrej
  linarith

/-! ### The exact form -/

/-- **The exact form equals the capped gap in exact arithmetic** when `x` lies below the outer bound:
`min(x + g, hi) = x + min(g, max(hi - x, 0))`. -/
theorem exact_form_eq {x g hi : ℝ} (hx : x ≤ hi) :
    min (x + g) hi = x + min g (max (hi - x) 0) := by
  rw [max_eq_left (by linarith), ← min_add_add_left, add_sub_cancel]

/-- It is never looser: for `x > hi` the capped gap gives `x`, the exact form `hi`. -/
theorem exact_form_le {x g hi : ℝ} (hg : 0 ≤ g) :
    min (x + g) hi ≤ x + min g (max (hi - x) 0) := by
  by_cases hx : x ≤ hi
  · rw [exact_form_eq hx]
  · push Not at hx
    rw [max_eq_right (by linarith), min_eq_right hg, add_zero]
    exact le_trans (min_le_right _ _) hx.le

/-- And it is valid: a point of the region below both bounds is below their minimum. -/
theorem exact_form_valid {P : (κ → ℝ) → Prop} {k : κ} {x g hi : ℝ}
    (h1 : ∀ z, P z → z k ≤ x + g) (h2 : ∀ z, P z → z k ≤ hi) : ∀ z, P z → z k ≤ min (x + g) hi :=
  fun z hz => le_min (h1 z hz) (h2 z hz)

/-- **Its only rounding is the uncapped side's**: with `e = fl(x + g)`, the end `min(e, hi)` falls
below the valid end `min(x + g, hi)` by at most `u |x + g|`, and the outer bound enters unrounded. -/
theorem exact_form_rounded {u x g hi e : ℝ} (he : Rounds u e (x + g)) :
    min (x + g) hi - u * |x + g| ≤ min e hi := by
  unfold Rounds at he
  have := neg_abs_le (e - (x + g))
  rcases le_total e hi with h | h
  · rw [min_eq_left h]
    have := min_le_left (x + g) hi
    linarith
  · rw [min_eq_right h]
    have := min_le_right (x + g) hi
    have : 0 ≤ u * |x + g| := le_trans (abs_nonneg _) he
    linarith

end BoxEnd

end Rpopt
