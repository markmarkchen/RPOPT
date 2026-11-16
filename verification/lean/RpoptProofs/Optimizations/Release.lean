/-
Release of undecided candidates (builder v3, merged at 2b2412f; mplcp.rs `seen_claim` 3731,
`undecided_done` 3747, the candidate loops of `pivot_solve` 5448-5511 and `pivot_solve_par` 5648-5698).

Before v3 a claimed candidate whose build failed stayed `Rejected` in `Seen` for good, and
`reach_of_claims` (`SeenClaims.lean`) needs every such set to be a non-region. Since v3 a build ends
in one of three ways: a region, a final refusal (Empty, Singular, Thin of retry class 5, margin), or
undecided. An undecided set is released (removed from `Seen`) and built again on a later arrival, at
most `L` builds in all (`UNDECIDED_TRIES_A`, 3). The sets whose last build was undecided are the keys
of the `Undecided` map, counted by `undecided_sets().3`.

* The final sets, `E` built, `F` finally refused, `U` undecided:
  - `reach_avoid_sub_built`: every region reachable from the start without entering `U` is built;
  - `built_eq_reach_avoid`: the built set is exactly that set;
  - `built_eq_reach_iff`: the exploration is complete if and only if no undecided set is a
    reachable region (in particular when `U` is empty);
  - `missed_behind_undecided`: every missed region lies behind an undecided reachable region;
  - `reach_of_claims_release`: with `U = ∅` this is `reach_of_claims`.
* The loop as a transition system (`LoopStep`). Claims and the end of a build are separate steps, so
  the serial order (each build right after its claim) and the parallel waves (claim a wave, build it,
  then release) are both runs.
  - `LoopInv` holds on every run (`loopInv_of_run`): release keeps the claim and visit invariants.
  - `release_complete`: on a final state the hypotheses of the static theorems hold, and no set was
    built more than `L` times.
  - `final_of_terminal`, `terminal_of_final`: a run stops exactly at a final state.
* The gap of review Q1:
  - `no_new_arrival`: a parent that has expanded never offers a set again;
  - `release_retried`: a set released while a neighbour of it is still queued is built again, or
    ends decided or exhausted;
  - `release_not_rescued`: a run on the path `0 - 1 - 2` in which `1` is undecided once and the run
    then ends: `1` is never built again and `2`, next to it, is never reached.
-/
import RpoptProofs.Coverage

set_option linter.unusedSectionVars false

namespace Rpopt

section Static

variable {α : Type*}

/-- A chain of `r` steps is a chain of `p` steps when every `r` step is a `p` step. -/
theorem rtg_mono {β : Type*} {r p : β → β → Prop} (h : ∀ a b, r a b → p a b) {a b : β}
    (hab : Relation.ReflTransGen r a b) : Relation.ReflTransGen p a b := by
  induction hab with
  | refl => exact Relation.ReflTransGen.refl
  | tail _ hbc ih => exact ih.tail (h _ _ hbc)

/-- Neighbour steps that do not enter `U`. -/
def avoid (adj : α → α → Prop) (U : Set α) : α → α → Prop := fun x y => adj x y ∧ y ∉ U

theorem reach_avoid_sub (adj : α → α → Prop) (U : Set α) (s : α) :
    Reach (avoid adj U) s ⊆ Reach adj s := by
  intro x hx
  induction hx with
  | refl => exact start_mem_reach _ _
  | tail _ h ih => exact reach_closed ih h.1

/-- **Completeness up to the undecided sets.** `E` built, `F` finally refused, `U` undecided at the
end. If the start is built, every neighbour of a built region is built, refused or undecided, and no
refused set is a neighbour of a built region, then every region reachable without entering `U` is
built. -/
theorem reach_avoid_sub_built {adj : α → α → Prop} {s : α} {E F U : Set α} (hs : s ∈ E)
    (hcl : ∀ x ∈ E, ∀ y, adj x y → y ∈ E ∨ y ∈ F ∨ y ∈ U)
    (hF : ∀ y ∈ F, ∀ x ∈ E, ¬ adj x y) : Reach (avoid adj U) s ⊆ E :=
  reach_least hs fun x hx y hxy => by
    rcases hcl x hx y hxy.1 with h | h | h
    · exact h
    · exact absurd hxy.1 (hF y h x hx)
    · exact absurd h hxy.2

/-- **The built set is exactly the regions reachable without entering `U`**, when every built region
is reached through regions outside `U` (as the loop builds only neighbours of built regions, and a
built set is never undecided). -/
theorem built_eq_reach_avoid {adj : α → α → Prop} {s : α} {E F U : Set α} (hs : s ∈ E)
    (hcl : ∀ x ∈ E, ∀ y, adj x y → y ∈ E ∨ y ∈ F ∨ y ∈ U)
    (hF : ∀ y ∈ F, ∀ x ∈ E, ¬ adj x y) (hE : E ⊆ Reach (avoid adj U) s) :
    E = Reach (avoid adj U) s :=
  Set.Subset.antisymm hE (reach_avoid_sub_built hs hcl hF)

/-- **Complete if and only if no undecided set is a reachable region.** -/
theorem built_eq_reach_iff {adj : α → α → Prop} {s : α} {E F U : Set α} (hs : s ∈ E)
    (hcl : ∀ x ∈ E, ∀ y, adj x y → y ∈ E ∨ y ∈ F ∨ y ∈ U)
    (hF : ∀ y ∈ F, ∀ x ∈ E, ¬ adj x y) (hE : E ⊆ Reach adj s) (hEU : ∀ y ∈ E, y ∉ U) :
    E = Reach adj s ↔ ∀ u ∈ U, u ∉ Reach adj s := by
  constructor
  · intro h u hu hr
    have : u ∈ E := by rw [h]; exact hr
    exact hEU u this hu
  · intro hU
    refine Set.Subset.antisymm hE (reach_least hs fun x hx y hxy => ?_)
    rcases hcl x hx y hxy with h | h | h
    · exact h
    · exact absurd hxy (hF y h x hx)
    · exact absurd (reach_closed (hE hx) hxy) (hU y h)

/-- **Every missed region lies behind an undecided region**: a reachable region is built, or some
undecided set is a reachable region from which it can be reached. -/
theorem missed_behind_undecided {adj : α → α → Prop} {s : α} {E F U : Set α} (hs : s ∈ E)
    (hcl : ∀ x ∈ E, ∀ y, adj x y → y ∈ E ∨ y ∈ F ∨ y ∈ U)
    (hF : ∀ y ∈ F, ∀ x ∈ E, ¬ adj x y) {z : α} (hz : z ∈ Reach adj s) :
    z ∈ E ∨ ∃ u ∈ U, u ∈ Reach adj s ∧ Relation.ReflTransGen adj u z := by
  induction hz with
  | refl => exact Or.inl hs
  | @tail x y hsx hxy ih =>
    rcases ih with hx | ⟨u, hu, hur, hux⟩
    · rcases hcl x hx y hxy with h | h | h
      · exact Or.inl h
      · exact absurd hxy (hF y h x hx)
      · exact Or.inr ⟨y, h, reach_closed hsx hxy, Relation.ReflTransGen.refl⟩
    · exact Or.inr ⟨u, hu, hur, hux.tail hxy⟩

/-- **`reach_of_claims` is the case without undecided sets.** -/
theorem reach_of_claims_release {adj : α → α → Prop} {s : α} {E F : Set α} (hs : s ∈ E)
    (hcl : ∀ x ∈ E, ∀ y, adj x y → y ∈ E ∨ y ∈ F) (hF : ∀ y ∈ F, ∀ x ∈ E, ¬ adj x y)
    (hE : E ⊆ Reach adj s) : E = Reach adj s :=
  (built_eq_reach_iff (U := ∅) hs (fun x hx y h => (hcl x hx y h).elim Or.inl
    fun h' => Or.inr (Or.inl h')) hF hE (fun _ _ h => h)).mpr fun _ h => h.elim

end Static

section Loop

/-- A `Seen` entry (seen_set.rs `Slot`, without the region index of `Built`). -/
inductive SeenSlot
  | built
  | rejected
  deriving DecidableEq

/-- The state of the exploration loop. `tries` is the `Undecided` map (0 when the set is absent) and
`builds` a ghost counter of the builds of each set. `expanded` holds the regions whose search has run;
the queue is the built regions not yet expanded. `pending` holds the pairs (parent, candidate) that a
search returned and that are not yet claimed; `busy y = some x` says that `y` was claimed from `x`
and its build has not ended (one set at a time in the serial loop, a wave in the parallel one). -/
structure LoopState (α : Type*) where
  seen : α → Option SeenSlot
  tries : α → ℕ
  builds : α → ℕ
  expanded : Set α
  pending : Set (α × α)
  busy : α → Option α

namespace LoopState

variable {α : Type*}

/-- The start region built, nothing else known. -/
def init [DecidableEq α] (s : α) : LoopState α where
  seen := fun y => if y = s then some .built else none
  tries := fun _ => 0
  builds := fun _ => 0
  expanded := ∅
  pending := ∅
  busy := fun _ => none

/-- Built regions. -/
def E (σ : LoopState α) : Set α := {y | σ.seen y = some .built}

/-- Finally refused sets: `Rejected`, not in the `Undecided` map, no build running. -/
def F (σ : LoopState α) : Set α :=
  {y | σ.seen y = some .rejected ∧ σ.tries y = 0 ∧ σ.busy y = none}

/-- Undecided sets: the keys of the `Undecided` map (`undecided_sets().3` is their number). -/
def U (σ : LoopState α) : Set α := {y | 0 < σ.tries y}

/-- The loop has ended: every built region has expanded, no candidate waits, no build runs. -/
def Final (σ : LoopState α) : Prop :=
  (∀ y, σ.seen y = some .built → y ∈ σ.expanded) ∧ σ.pending = ∅ ∧ ∀ y, σ.busy y = none

end LoopState

variable {α : Type*} [DecidableEq α]

/-- One step of the loop. `adj` is the neighbour relation of the partition, `R` the set of its
regions and `L` the build limit.
* `pop`: a built region `x` that has not expanded runs its facet search. `C` holds every neighbour of
  `x` except, possibly, sets already in `Seen` (the shortcuts skip only those).
* `dup`: a candidate already in `Seen` is dropped.
* `exhaust`: a released set with `L` builds is claimed as rejected without a build.
* `claim`: a released or new set is claimed (`Rejected` in `Seen`) and its build starts.
* `built`, `refused`, `undecided`: the build ends. A built set is a neighbour of the parent that
  claimed it; a refused one is no region; an undecided one leaves `Seen` (the release). -/
inductive LoopStep (adj : α → α → Prop) (R : Set α) (L : ℕ) : LoopState α → LoopState α → Prop
  | pop (σ : LoopState α) (x : α) (C : Set α) (hx : σ.seen x = some .built)
      (hnx : x ∉ σ.expanded) (hC : ∀ y, adj x y → y ∈ C ∨ σ.seen y ≠ none) :
      LoopStep adj R L σ
        { σ with
          expanded := insert x σ.expanded
          pending := σ.pending ∪ (fun y => (x, y)) '' C }
  | dup (σ : LoopState α) (p : α × α) (hp : p ∈ σ.pending) (hk : σ.seen p.2 ≠ none) :
      LoopStep adj R L σ { σ with pending := σ.pending \ {p} }
  | exhaust (σ : LoopState α) (p : α × α) (hp : p ∈ σ.pending) (hn : σ.seen p.2 = none)
      (hL : L ≤ σ.tries p.2) :
      LoopStep adj R L σ
        { σ with
          pending := σ.pending \ {p}
          seen := Function.update σ.seen p.2 (some .rejected) }
  | claim (σ : LoopState α) (p : α × α) (hp : p ∈ σ.pending) (hn : σ.seen p.2 = none)
      (hL : σ.tries p.2 < L) :
      LoopStep adj R L σ
        { σ with
          pending := σ.pending \ {p}
          seen := Function.update σ.seen p.2 (some .rejected)
          busy := Function.update σ.busy p.2 (some p.1) }
  | built (σ : LoopState α) (y x : α) (hb : σ.busy y = some x) (hadj : adj x y) :
      LoopStep adj R L σ
        { σ with
          seen := Function.update σ.seen y (some .built)
          tries := Function.update σ.tries y 0
          builds := Function.update σ.builds y (σ.builds y + 1)
          busy := Function.update σ.busy y none }
  | refused (σ : LoopState α) (y x : α) (hb : σ.busy y = some x) (hR : y ∉ R) :
      LoopStep adj R L σ
        { σ with
          tries := Function.update σ.tries y 0
          builds := Function.update σ.builds y (σ.builds y + 1)
          busy := Function.update σ.busy y none }
  | undecided (σ : LoopState α) (y x : α) (hb : σ.busy y = some x) :
      LoopStep adj R L σ
        { σ with
          seen := Function.update σ.seen y none
          tries := Function.update σ.tries y (σ.tries y + 1)
          builds := Function.update σ.builds y (σ.builds y + 1)
          busy := Function.update σ.busy y none }

/-- The invariant of the loop. -/
structure LoopInv (adj : α → α → Prop) (R : Set α) (L : ℕ) (s : α) (σ : LoopState α) : Prop where
  start : σ.seen s = some .built
  expanded_built : ∀ x ∈ σ.expanded, σ.seen x = some .built
  pending_parent : ∀ p ∈ σ.pending, p.1 ∈ σ.expanded
  busy_parent : ∀ y x, σ.busy y = some x → x ∈ σ.expanded
  busy_seen : ∀ y, σ.busy y ≠ none → σ.seen y = some .rejected
  /-- every neighbour of an expanded region waits, is in `Seen`, or is undecided -/
  closure : ∀ x ∈ σ.expanded, ∀ y, adj x y → (x, y) ∈ σ.pending ∨ σ.seen y ≠ none ∨ 0 < σ.tries y
  /-- a finally refused set is no region -/
  refused_sound : ∀ y, σ.seen y = some .rejected → σ.tries y = 0 → σ.busy y = none → y ∉ R
  built_tries : ∀ y, σ.seen y = some .built → σ.tries y = 0
  /-- every built region is reached from the start through built regions -/
  built_reach : ∀ y, σ.seen y = some .built →
    Relation.ReflTransGen (fun a b => adj a b ∧ σ.seen b = some .built) s y
  builds_le : ∀ y, σ.builds y ≤ L
  builds_free : ∀ y, σ.seen y = none → σ.builds y = σ.tries y
  builds_busy : ∀ y, σ.busy y ≠ none → σ.builds y = σ.tries y ∧ σ.tries y < L

variable {adj : α → α → Prop} {R : Set α} {L : ℕ} {s : α}

theorem loopInv_init : LoopInv adj R L s (LoopState.init s) where
  start := by simp [LoopState.init]
  expanded_built x hx := absurd hx (Set.notMem_empty x)
  pending_parent p hp := absurd hp (Set.notMem_empty p)
  busy_parent y x h := by simp [LoopState.init] at h
  busy_seen y h := by simp [LoopState.init] at h
  closure x hx := absurd hx (Set.notMem_empty x)
  refused_sound y h := by simp [LoopState.init] at h
  built_tries y _ := rfl
  built_reach y h := by
    have : y = s := by simpa [LoopState.init] using h
    rw [this]
  builds_le y := Nat.zero_le L
  builds_free y _ := rfl
  builds_busy y h := by simp [LoopState.init] at h

namespace LoopInv

variable {σ : LoopState α}

theorem pop (I : LoopInv adj R L s σ) {x : α} {C : Set α} (hx : σ.seen x = some .built)
    (hC : ∀ y, adj x y → y ∈ C ∨ σ.seen y ≠ none) :
    LoopInv adj R L s
      { σ with
        expanded := insert x σ.expanded
        pending := σ.pending ∪ (fun y => (x, y)) '' C } where
  start := I.start
  expanded_built z hz := by
    rcases Set.mem_insert_iff.mp hz with rfl | hz
    · exact hx
    · exact I.expanded_built z hz
  pending_parent p hp := by
    rcases Set.mem_union _ _ _ |>.mp hp with hp | ⟨y, -, rfl⟩
    · exact Set.mem_insert_of_mem _ (I.pending_parent p hp)
    · exact Set.mem_insert _ _
  busy_parent y x' h := Set.mem_insert_of_mem _ (I.busy_parent y x' h)
  busy_seen := I.busy_seen
  closure z hz y hzy := by
    rcases Set.mem_insert_iff.mp hz with rfl | hz
    · rcases hC y hzy with h | h
      · exact Or.inl (Or.inr ⟨y, h, rfl⟩)
      · exact Or.inr (Or.inl h)
    · rcases I.closure z hz y hzy with h | h
      · exact Or.inl (Or.inl h)
      · exact Or.inr h
  refused_sound := I.refused_sound
  built_tries := I.built_tries
  built_reach := I.built_reach
  builds_le := I.builds_le
  builds_free := I.builds_free
  builds_busy := I.builds_busy

theorem dup (I : LoopInv adj R L s σ) {p : α × α} (hk : σ.seen p.2 ≠ none) :
    LoopInv adj R L s { σ with pending := σ.pending \ {p} } where
  start := I.start
  expanded_built := I.expanded_built
  pending_parent q hq := I.pending_parent q hq.1
  busy_parent := I.busy_parent
  busy_seen := I.busy_seen
  closure z hz y hzy := by
    rcases I.closure z hz y hzy with h | h
    · by_cases e : (z, y) = p
      · subst e; exact Or.inr (Or.inl hk)
      · exact Or.inl ⟨h, e⟩
    · exact Or.inr h
  refused_sound := I.refused_sound
  built_tries := I.built_tries
  built_reach := I.built_reach
  builds_le := I.builds_le
  builds_free := I.builds_free
  builds_busy := I.builds_busy

/-- `Seen` entries other than `y` keep their slot when `y` is set. -/
private theorem upd_ne {β : Type*} {f : α → β} {y z : α} {b : β} (h : z ≠ y) :
    Function.update f y b z = f z := Function.update_of_ne h b f

theorem exhaust (hL0 : 0 < L) (I : LoopInv adj R L s σ) {p : α × α} (hn : σ.seen p.2 = none)
    (hL : L ≤ σ.tries p.2) :
    LoopInv adj R L s
      { σ with
        pending := σ.pending \ {p}
        seen := Function.update σ.seen p.2 (some .rejected) } := by
  have hb : ∀ z, σ.seen z = some .built → z ≠ p.2 := fun z h e => by rw [e, hn] at h; cases h
  exact {
    start := by simp only; rw [upd_ne (hb s I.start)]; exact I.start
    expanded_built := fun z hz => by
      simp only; rw [upd_ne (hb z (I.expanded_built z hz))]; exact I.expanded_built z hz
    pending_parent := fun q hq => I.pending_parent q hq.1
    busy_parent := I.busy_parent
    busy_seen := fun y h => by
      simp only
      by_cases e : y = p.2
      · subst e; simp
      · rw [upd_ne e]; exact I.busy_seen y h
    closure := fun z hz y hzy => by
      simp only
      rcases I.closure z hz y hzy with h | h | h
      · by_cases e : (z, y) = p
        · subst e; exact Or.inr (Or.inl (by simp))
        · exact Or.inl ⟨h, e⟩
      · by_cases e : y = p.2
        · subst e; exact Or.inr (Or.inl (by simp))
        · rw [upd_ne e]; exact Or.inr (Or.inl h)
      · exact Or.inr (Or.inr h)
    refused_sound := fun y h ht hb' => by
      simp only at h ht hb'
      by_cases e : y = p.2
      · subst e; omega
      · rw [upd_ne e] at h; exact I.refused_sound y h ht hb'
    built_tries := fun y h => by
      simp only at h
      by_cases e : y = p.2
      · subst e; simp at h
      · rw [upd_ne e] at h; exact I.built_tries y h
    built_reach := fun y h => by
      simp only at h
      have e : y ≠ p.2 := fun e => by subst e; simp at h
      rw [upd_ne e] at h
      refine rtg_mono (fun a b hab => ⟨hab.1, ?_⟩) (I.built_reach y h)
      simp only; rw [upd_ne (hb b hab.2)]; exact hab.2
    builds_le := I.builds_le
    builds_free := fun y h => by
      simp only at h
      by_cases e : y = p.2
      · subst e; simp at h
      · rw [upd_ne e] at h; exact I.builds_free y h
    builds_busy := I.builds_busy }

theorem claim (I : LoopInv adj R L s σ) {p : α × α} (hp : p ∈ σ.pending)
    (hn : σ.seen p.2 = none) (hL : σ.tries p.2 < L) :
    LoopInv adj R L s
      { σ with
        pending := σ.pending \ {p}
        seen := Function.update σ.seen p.2 (some .rejected)
        busy := Function.update σ.busy p.2 (some p.1) } := by
  have hb : ∀ z, σ.seen z = some .built → z ≠ p.2 := fun z h e => by rw [e, hn] at h; cases h
  exact {
    start := by simp only; rw [upd_ne (hb s I.start)]; exact I.start
    expanded_built := fun z hz => by
      simp only; rw [upd_ne (hb z (I.expanded_built z hz))]; exact I.expanded_built z hz
    pending_parent := fun q hq => I.pending_parent q hq.1
    busy_parent := fun y x h => by
      simp only at h
      by_cases e : y = p.2
      · subst e; simp at h; rw [← h]; exact I.pending_parent p hp
      · rw [upd_ne e] at h; exact I.busy_parent y x h
    busy_seen := fun y h => by
      simp only at h ⊢
      by_cases e : y = p.2
      · subst e; simp
      · rw [upd_ne e] at h ⊢; exact I.busy_seen y h
    closure := fun z hz y hzy => by
      simp only
      rcases I.closure z hz y hzy with h | h | h
      · by_cases e : (z, y) = p
        · subst e; exact Or.inr (Or.inl (by simp))
        · exact Or.inl ⟨h, e⟩
      · by_cases e : y = p.2
        · subst e; exact Or.inr (Or.inl (by simp))
        · rw [upd_ne e]; exact Or.inr (Or.inl h)
      · exact Or.inr (Or.inr h)
    refused_sound := fun y h ht hb' => by
      simp only at h ht hb'
      by_cases e : y = p.2
      · subst e; simp at hb'
      · rw [upd_ne e] at h hb'; exact I.refused_sound y h ht hb'
    built_tries := fun y h => by
      simp only at h
      by_cases e : y = p.2
      · subst e; simp at h
      · rw [upd_ne e] at h; exact I.built_tries y h
    built_reach := fun y h => by
      simp only at h
      have e : y ≠ p.2 := fun e => by subst e; simp at h
      rw [upd_ne e] at h
      refine rtg_mono (fun a b hab => ⟨hab.1, ?_⟩) (I.built_reach y h)
      simp only; rw [upd_ne (hb b hab.2)]; exact hab.2
    builds_le := I.builds_le
    builds_free := fun y h => by
      simp only at h
      by_cases e : y = p.2
      · subst e; simp at h
      · rw [upd_ne e] at h; exact I.builds_free y h
    builds_busy := fun y h => by
      simp only at h ⊢
      by_cases e : y = p.2
      · subst e; exact ⟨I.builds_free _ hn, hL⟩
      · rw [upd_ne e] at h; exact I.builds_busy y h }

theorem built (I : LoopInv adj R L s σ) {y x : α} (hbx : σ.busy y = some x) (hadj : adj x y) :
    LoopInv adj R L s
      { σ with
        seen := Function.update σ.seen y (some .built)
        tries := Function.update σ.tries y 0
        builds := Function.update σ.builds y (σ.builds y + 1)
        busy := Function.update σ.busy y none } := by
  have hby : σ.busy y ≠ none := by rw [hbx]; simp
  have hry := I.busy_seen y hby
  have hbb := I.builds_busy y hby
  have hxb : σ.seen x = some .built := I.expanded_built x (I.busy_parent y x hbx)
  have keep : ∀ b, σ.seen b = some .built → Function.update σ.seen y (some .built) b = some .built :=
    fun b hb => by
      by_cases e : b = y
      · subst e; simp
      · rw [upd_ne e]; exact hb
  exact {
    start := keep s I.start
    expanded_built := fun z hz => keep z (I.expanded_built z hz)
    pending_parent := I.pending_parent
    busy_parent := fun z x' h => by
      simp only at h
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h; exact I.busy_parent z x' h
    busy_seen := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h ⊢; exact I.busy_seen z h
    closure := fun z hz w hzw => by
      simp only
      rcases I.closure z hz w hzw with h | h | h
      · exact Or.inl h
      · by_cases e : w = y
        · subst e; exact Or.inr (Or.inl (by simp))
        · simp only [upd_ne e]; exact Or.inr (Or.inl h)
      · by_cases e : w = y
        · subst e; exact Or.inr (Or.inl (by simp))
        · simp only [upd_ne e]; exact Or.inr (Or.inr h)
    refused_sound := fun z h ht hb' => by
      simp only at h ht hb'
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h ht hb'; exact I.refused_sound z h ht hb'
    built_tries := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; simp
      · rw [upd_ne e] at h ⊢; exact I.built_tries z h
    built_reach := fun z h => by
      simp only at h
      have mono : ∀ w, σ.seen w = some .built →
          Relation.ReflTransGen (fun a b => adj a b ∧
            Function.update σ.seen y (some .built) b = some .built) s w :=
        fun w hw => rtg_mono (fun a b hab => ⟨hab.1, keep b hab.2⟩) (I.built_reach w hw)
      by_cases e : z = y
      · subst e
        exact (mono x hxb).tail ⟨hadj, by simp⟩
      · rw [upd_ne e] at h; exact mono z h
    builds_le := fun z => by
      simp only
      by_cases e : z = y
      · subst e; simp; omega
      · rw [upd_ne e]; exact I.builds_le z
    builds_free := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h ⊢; rw [upd_ne e]; exact I.builds_free z h
    builds_busy := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h; rw [upd_ne e, upd_ne e]; exact I.builds_busy z h }

theorem refused (I : LoopInv adj R L s σ) {y x : α} (hbx : σ.busy y = some x) (hR : y ∉ R) :
    LoopInv adj R L s
      { σ with
        tries := Function.update σ.tries y 0
        builds := Function.update σ.builds y (σ.builds y + 1)
        busy := Function.update σ.busy y none } := by
  have hby : σ.busy y ≠ none := by rw [hbx]; simp
  have hry := I.busy_seen y hby
  have hbb := I.builds_busy y hby
  exact {
    start := I.start
    expanded_built := I.expanded_built
    pending_parent := I.pending_parent
    busy_parent := fun z x' h => by
      simp only at h
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h; exact I.busy_parent z x' h
    busy_seen := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h; exact I.busy_seen z h
    closure := fun z hz w hzw => by
      simp only
      rcases I.closure z hz w hzw with h | h | h
      · exact Or.inl h
      · exact Or.inr (Or.inl h)
      · by_cases e : w = y
        · subst e; exact Or.inr (Or.inl (by rw [hry]; simp))
        · rw [upd_ne e]; exact Or.inr (Or.inr h)
    refused_sound := fun z h ht hb' => by
      simp only at h ht hb'
      by_cases e : z = y
      · subst e; exact hR
      · rw [upd_ne e] at ht hb'; exact I.refused_sound z h ht hb'
    built_tries := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; simp
      · rw [upd_ne e]; exact I.built_tries z h
    built_reach := I.built_reach
    builds_le := fun z => by
      simp only
      by_cases e : z = y
      · subst e; simp; omega
      · rw [upd_ne e]; exact I.builds_le z
    builds_free := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; rw [hry] at h; cases h
      · rw [upd_ne e, upd_ne e]; exact I.builds_free z h
    builds_busy := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h; rw [upd_ne e, upd_ne e]; exact I.builds_busy z h }

theorem undecided (I : LoopInv adj R L s σ) {y x : α} (hbx : σ.busy y = some x) :
    LoopInv adj R L s
      { σ with
        seen := Function.update σ.seen y none
        tries := Function.update σ.tries y (σ.tries y + 1)
        builds := Function.update σ.builds y (σ.builds y + 1)
        busy := Function.update σ.busy y none } := by
  have hby : σ.busy y ≠ none := by rw [hbx]; simp
  have hry := I.busy_seen y hby
  have hbb := I.builds_busy y hby
  have hb : ∀ z, σ.seen z = some .built → z ≠ y := fun z h e => by rw [e, hry] at h; cases h
  exact {
    start := by simp only; rw [upd_ne (hb s I.start)]; exact I.start
    expanded_built := fun z hz => by
      simp only; rw [upd_ne (hb z (I.expanded_built z hz))]; exact I.expanded_built z hz
    pending_parent := I.pending_parent
    busy_parent := fun z x' h => by
      simp only at h
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h; exact I.busy_parent z x' h
    busy_seen := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h ⊢; exact I.busy_seen z h
    closure := fun z hz w hzw => by
      simp only
      rcases I.closure z hz w hzw with h | h | h
      · exact Or.inl h
      · by_cases e : w = y
        · subst e; exact Or.inr (Or.inr (by simp))
        · simp only [upd_ne e]; exact Or.inr (Or.inl h)
      · by_cases e : w = y
        · subst e; exact Or.inr (Or.inr (by simp))
        · simp only [upd_ne e]; exact Or.inr (Or.inr h)
    refused_sound := fun z h ht hb' => by
      simp only at h ht hb'
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h ht hb'; exact I.refused_sound z h ht hb'
    built_tries := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h ⊢; exact I.built_tries z h
    built_reach := fun z h => by
      simp only at h
      have e : z ≠ y := fun e => by subst e; simp at h
      rw [upd_ne e] at h
      refine rtg_mono (fun a b hab => ⟨hab.1, ?_⟩) (I.built_reach z h)
      simp only; rw [upd_ne (hb b hab.2)]; exact hab.2
    builds_le := fun z => by
      simp only
      by_cases e : z = y
      · subst e; simp; omega
      · rw [upd_ne e]; exact I.builds_le z
    builds_free := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; simp; omega
      · rw [upd_ne e] at h; rw [upd_ne e, upd_ne e]; exact I.builds_free z h
    builds_busy := fun z h => by
      simp only at h ⊢
      by_cases e : z = y
      · subst e; simp at h
      · rw [upd_ne e] at h; rw [upd_ne e, upd_ne e]; exact I.builds_busy z h }

/-- **Every step keeps the invariant**, the release included. -/
theorem step (hL0 : 0 < L) {σ' : LoopState α} (I : LoopInv adj R L s σ)
    (h : LoopStep adj R L σ σ') : LoopInv adj R L s σ' := by
  cases h with
  | pop x C hx _ hC => exact I.pop hx hC
  | dup p _ hk => exact I.dup hk
  | exhaust p _ hn hL => exact I.exhaust hL0 hn hL
  | claim p hp hn hL => exact I.claim hp hn hL
  | built y x hb hadj => exact I.built hb hadj
  | refused y x hb hR => exact I.refused hb hR
  | undecided y x hb => exact I.undecided hb

end LoopInv

/-- **The invariant holds on every run.** -/
theorem loopInv_of_run (hL0 : 0 < L) {σ : LoopState α}
    (h : Relation.ReflTransGen (LoopStep adj R L) (LoopState.init s) σ) : LoopInv adj R L s σ := by
  induction h with
  | refl => exact loopInv_init
  | tail _ hst ih => exact ih.step hL0 hst

/-- **Completeness of the loop with release.** On a final state of any run (serial or by waves):
the built regions are exactly those reachable from the start without entering an undecided set; the
loop is complete if and only if no undecided set is a reachable region; every missed region lies
behind an undecided reachable region; and no set was built more than `L` times. The hypotheses are
those of the exact model: `adj` leads to regions (`hadjR`), the search returns every neighbour not
in `Seen` (`pop`), a built set is a neighbour of its parent and a refused one is no region. -/
theorem release_complete (hL0 : 0 < L) (hadjR : ∀ x y, adj x y → y ∈ R) {σ : LoopState α}
    (hrun : Relation.ReflTransGen (LoopStep adj R L) (LoopState.init s) σ) (hfin : σ.Final) :
    σ.E = Reach (avoid adj σ.U) s ∧
      (σ.E = Reach adj s ↔ ∀ u ∈ σ.U, u ∉ Reach adj s) ∧
      (∀ z ∈ Reach adj s, z ∈ σ.E ∨ ∃ u ∈ σ.U, u ∈ Reach adj s ∧ Relation.ReflTransGen adj u z) ∧
      ∀ y, σ.builds y ≤ L := by
  have I := loopInv_of_run hL0 hrun
  have hs : s ∈ σ.E := I.start
  have hcl : ∀ x ∈ σ.E, ∀ y, adj x y → y ∈ σ.E ∨ y ∈ σ.F ∨ y ∈ σ.U := by
    intro x hx y hxy
    rcases I.closure x (hfin.1 x hx) y hxy with h | h | h
    · rw [hfin.2.1] at h; exact absurd h (Set.notMem_empty _)
    · rcases hy : σ.seen y with _ | ⟨_ | _⟩
      · exact absurd hy h
      · exact Or.inl hy
      · by_cases ht : σ.tries y = 0
        · exact Or.inr (Or.inl ⟨hy, ht, hfin.2.2 y⟩)
        · exact Or.inr (Or.inr (Nat.pos_of_ne_zero ht))
    · exact Or.inr (Or.inr h)
  have hF : ∀ y ∈ σ.F, ∀ x ∈ σ.E, ¬ adj x y := fun y hy x _ hxy =>
    I.refused_sound y hy.1 hy.2.1 hy.2.2 (hadjR x y hxy)
  have hEU : ∀ y ∈ σ.E, y ∉ σ.U := fun y hy hu => by
    have h0 : σ.tries y = 0 := I.built_tries y hy
    have h1 : 0 < σ.tries y := hu
    omega
  have hE : σ.E ⊆ Reach (avoid adj σ.U) s := fun y hy =>
    rtg_mono (fun a b hab => ⟨hab.1, hEU b hab.2⟩) (I.built_reach y hy)
  exact ⟨built_eq_reach_avoid hs hcl hF hE,
    built_eq_reach_iff hs hcl hF (hE.trans (reach_avoid_sub _ _ _)) hEU,
    fun z hz => missed_behind_undecided hs hcl hF hz, I.builds_le⟩

namespace LoopState

variable {σ : LoopState α}

/-- **A final state has no successor.** -/
theorem terminal_of_final (hf : σ.Final) {σ' : LoopState α} : ¬ LoopStep adj R L σ σ' := by
  intro h
  cases h with
  | pop x _ hx hnx _ => exact hnx (hf.1 x hx)
  | dup p hp _ => rw [hf.2.1] at hp; exact hp
  | exhaust p hp _ _ => rw [hf.2.1] at hp; exact hp
  | claim p hp _ _ => rw [hf.2.1] at hp; exact hp
  | built y x hb _ => rw [hf.2.2 y] at hb; cases hb
  | refused y x hb _ => rw [hf.2.2 y] at hb; cases hb
  | undecided y x hb => rw [hf.2.2 y] at hb; cases hb

/-- **A state with no successor is final**: the loop stops only when it has ended. -/
theorem final_of_terminal (h : ∀ σ', ¬ LoopStep adj R L σ σ') : σ.Final := by
  refine ⟨fun y hy => ?_, ?_, fun y => ?_⟩
  · by_contra hn
    exact h _ (LoopStep.pop σ y {z | adj y z} hy hn fun z hz => Or.inl hz)
  · refine Set.eq_empty_iff_forall_notMem.mpr fun p hp => ?_
    by_cases hk : σ.seen p.2 = none
    · by_cases hL : L ≤ σ.tries p.2
      · exact h _ (LoopStep.exhaust σ p hp hk hL)
      · exact h _ (LoopStep.claim σ p hp hk (Nat.lt_of_not_le hL))
    · exact h _ (LoopStep.dup σ p hp hk)
  · rcases hb : σ.busy y with _ | x
    · rfl
    · exact absurd (LoopStep.undecided σ y x hb) (h _)

end LoopState

/-! ### The gap of review Q1 -/

/-- **A parent that has expanded never offers a set again**: once `x` has expanded and the pair
`(x, y)` has left the pending set and is not being built, no later state holds it again. So a released
set is built again only through a parent that has not yet expanded. -/
theorem no_new_arrival {σ σ' : LoopState α} {x y : α}
    (h : Relation.ReflTransGen (LoopStep adj R L) σ σ') (hx : x ∈ σ.expanded)
    (hp : (x, y) ∉ σ.pending) (hb : σ.busy y ≠ some x) :
    x ∈ σ'.expanded ∧ (x, y) ∉ σ'.pending ∧ σ'.busy y ≠ some x := by
  induction h with
  | refl => exact ⟨hx, hp, hb⟩
  | tail _ hst ih =>
    obtain ⟨hx', hp', hb'⟩ := ih
    cases hst with
    | pop x' C _ hnx _ =>
      refine ⟨Set.mem_insert_of_mem _ hx', fun hm => ?_, hb'⟩
      rcases hm with hm | ⟨w, -, hw⟩
      · exact hp' hm
      · have : x' = x := congrArg Prod.fst hw
        exact hnx (this ▸ hx')
    | dup p _ _ => exact ⟨hx', fun hm => hp' hm.1, hb'⟩
    | exhaust p _ _ _ => exact ⟨hx', fun hm => hp' hm.1, hb'⟩
    | claim p hpp _ _ =>
      refine ⟨hx', fun hm => hp' hm.1, ?_⟩
      by_cases e : y = p.2
      · subst e
        intro he
        have h1 : p.1 = x := Option.some.inj (by simpa using he)
        exact hp' (by rw [← h1]; exact hpp)
      · simpa [Function.update_of_ne e] using hb'
    | built w _ _ _ =>
      refine ⟨hx', hp', ?_⟩
      by_cases e : y = w
      · subst e; simp
      · simpa [Function.update_of_ne e] using hb'
    | refused w _ _ _ =>
      refine ⟨hx', hp', ?_⟩
      by_cases e : y = w
      · subst e; simp
      · simpa [Function.update_of_ne e] using hb'
    | undecided w _ _ =>
      refine ⟨hx', hp', ?_⟩
      by_cases e : y = w
      · subst e; simp
      · simpa [Function.update_of_ne e] using hb'

/-- The progress predicate of `release_retried`. -/
private def Retry (x y : α) (b : ℕ) (σ : LoopState α) : Prop :=
  b ≤ σ.builds y ∧ ((σ.seen x = some .built ∧ x ∉ σ.expanded) ∨ (x, y) ∈ σ.pending ∨
    σ.busy y ≠ none ∨ b < σ.builds y ∨ σ.seen y ≠ none)

private theorem retry_step {σ σ' : LoopState α} {x y : α} {b : ℕ}
    (I : LoopInv adj R L s σ) (hxy : adj x y) (h : LoopStep adj R L σ σ') (P : Retry x y b σ) :
    Retry x y b σ' := by
  obtain ⟨hle, P⟩ := P
  cases h with
  | pop x' C hx' hnx' hC =>
    refine ⟨hle, ?_⟩
    simp only
    by_cases e : x' = x
    · subst e
      rcases hC y hxy with hc | hc
      · exact Or.inr (Or.inl (Or.inr ⟨y, hc, rfl⟩))
      · exact Or.inr (Or.inr (Or.inr (Or.inr hc)))
    · rcases P with ⟨h1, h2⟩ | P
      · refine Or.inl ⟨h1, fun hm => ?_⟩
        rcases Set.mem_insert_iff.mp hm with hm | hm
        · exact e hm.symm
        · exact h2 hm
      · rcases P with P | P
        · exact Or.inr (Or.inl (Or.inl P))
        · exact Or.inr (Or.inr P)
  | dup p hp hk =>
    refine ⟨hle, ?_⟩
    simp only
    rcases P with P | P | P
    · exact Or.inl P
    · by_cases e : (x, y) = p
      · subst e; exact Or.inr (Or.inr (Or.inr (Or.inr hk)))
      · exact Or.inr (Or.inl ⟨P, e⟩)
    · exact Or.inr (Or.inr P)
  | exhaust p hp hn hL =>
    refine ⟨hle, ?_⟩
    simp only
    have hne : ∀ z, σ.seen z = some .built → z ≠ p.2 := fun z h e => by rw [e, hn] at h; cases h
    rcases P with ⟨h1, h2⟩ | P | P | P | P
    · exact Or.inl ⟨by rw [Function.update_of_ne (hne x h1)]; exact h1, h2⟩
    · by_cases e : (x, y) = p
      · subst e; exact Or.inr (Or.inr (Or.inr (Or.inr (by simp))))
      · exact Or.inr (Or.inl ⟨P, e⟩)
    · exact Or.inr (Or.inr (Or.inl P))
    · exact Or.inr (Or.inr (Or.inr (Or.inl P)))
    · refine Or.inr (Or.inr (Or.inr (Or.inr ?_)))
      by_cases e : y = p.2
      · subst e; simp
      · rw [Function.update_of_ne e]; exact P
  | claim p hp hn hL =>
    refine ⟨hle, ?_⟩
    simp only
    have hne : ∀ z, σ.seen z = some .built → z ≠ p.2 := fun z h e => by rw [e, hn] at h; cases h
    rcases P with ⟨h1, h2⟩ | P | P | P | P
    · exact Or.inl ⟨by rw [Function.update_of_ne (hne x h1)]; exact h1, h2⟩
    · by_cases e : (x, y) = p
      · subst e; exact Or.inr (Or.inr (Or.inl (by simp)))
      · exact Or.inr (Or.inl ⟨P, e⟩)
    · refine Or.inr (Or.inr (Or.inl ?_))
      by_cases e : y = p.2
      · subst e; simp
      · rw [Function.update_of_ne e]; exact P
    · exact Or.inr (Or.inr (Or.inr (Or.inl P)))
    · refine Or.inr (Or.inr (Or.inr (Or.inr ?_)))
      by_cases e : y = p.2
      · subst e; simp
      · rw [Function.update_of_ne e]; exact P
  | built w x' hb hadj =>
    simp only [Retry]
    by_cases e : y = w
    · subst e
      simp only [Function.update_self]
      exact ⟨by omega, Or.inr (Or.inr (Or.inr (Or.inl (by omega))))⟩
    · simp only [Function.update_of_ne e]
      refine ⟨hle, ?_⟩
      rcases P with ⟨h1, h2⟩ | P
      · refine Or.inl ⟨?_, h2⟩
        by_cases e' : x = w
        · subst e'; simp
        · rw [Function.update_of_ne e']; exact h1
      · exact Or.inr P
  | refused w x' hb hR =>
    simp only [Retry]
    by_cases e : y = w
    · subst e
      simp only [Function.update_self]
      exact ⟨by omega, Or.inr (Or.inr (Or.inr (Or.inl (by omega))))⟩
    · simp only [Function.update_of_ne e]
      exact ⟨hle, P⟩
  | undecided w x' hb =>
    simp only [Retry]
    have hry := I.busy_seen w (by rw [hb]; simp)
    by_cases e : y = w
    · subst e
      simp only [Function.update_self]
      exact ⟨by omega, Or.inr (Or.inr (Or.inr (Or.inl (by omega))))⟩
    · simp only [Function.update_of_ne e]
      refine ⟨hle, ?_⟩
      rcases P with ⟨h1, h2⟩ | P
      · refine Or.inl ⟨?_, h2⟩
        have : x ≠ w := fun e' => by rw [e', hry] at h1; cases h1
        rw [Function.update_of_ne this]; exact h1
      · exact Or.inr P

private theorem retry_run (hL0 : 0 < L) {σ σ' : LoopState α} {x y : α} {b : ℕ} (hxy : adj x y)
    (h : Relation.ReflTransGen (LoopStep adj R L) σ σ') (I : LoopInv adj R L s σ)
    (P : Retry x y b σ) : LoopInv adj R L s σ' ∧ Retry x y b σ' := by
  induction h with
  | refl => exact ⟨I, P⟩
  | tail _ hst ih => exact ⟨ih.1.step hL0 hst, retry_step ih.1 hxy hst ih.2⟩

/-- **A set released while a neighbour of it is still queued is built again, or ends in `Seen`.**
If at some state of a run a built region `x` with `adj x y` has not yet expanded, then on every final
state reached later `y` has had a further build, or is in `Seen` (built, finally refused, or
exhausted). -/
theorem release_retried (hL0 : 0 < L) {σ σ' : LoopState α} {x y : α}
    (hrun : Relation.ReflTransGen (LoopStep adj R L) (LoopState.init s) σ)
    (h : Relation.ReflTransGen (LoopStep adj R L) σ σ') (hfin : σ'.Final)
    (hx : σ.seen x = some .built) (hnx : x ∉ σ.expanded) (hxy : adj x y) :
    σ.builds y < σ'.builds y ∨ σ'.seen y ≠ none := by
  obtain ⟨-, -, P⟩ := retry_run hL0 hxy h (loopInv_of_run hL0 hrun)
    (⟨le_refl _, Or.inl ⟨hx, hnx⟩⟩ : Retry x y (σ.builds y) σ)
  rcases P with ⟨h1, h2⟩ | P | P | P | P
  · exact absurd (hfin.1 x h1) h2
  · rw [hfin.2.1] at P; exact absurd P (Set.notMem_empty _)
  · exact absurd (hfin.2.2 y) P
  · exact Or.inl P
  · exact Or.inr P

/-! ### A run where the release does not help -/

/-- The path `0 - 1 - 2`: three intervals of a one-parameter problem. -/
def pathAdj (a b : Fin 3) : Prop := a.val + 1 = b.val ∨ b.val + 1 = a.val

/-- **"Every region next to a released region is reached later" is false.** On the path `0 - 1 - 2`
with every set a region, the start `0` expands, its only neighbour `1` is claimed and its build is
undecided. The run has then ended: `1` is released and undecided, it was built once (of 3), and
`2`, a neighbour of `1` reachable from the start, is never built. No other parent can offer `1`
again, since `0` has expanded (`no_new_arrival`) and `2` is never built. -/
theorem release_not_rescued :
    ∃ σ : LoopState (Fin 3),
      Relation.ReflTransGen (LoopStep pathAdj Set.univ 3) (LoopState.init 0) σ ∧ σ.Final ∧
      (∀ σ', ¬ LoopStep pathAdj Set.univ 3 σ σ') ∧
      (1 : Fin 3) ∈ σ.U ∧ σ.builds 1 = 1 ∧ pathAdj 1 2 ∧ (2 : Fin 3) ∈ Reach pathAdj 0 ∧
      (2 : Fin 3) ∉ σ.E := by
  have h1 := LoopStep.pop (adj := pathAdj) (R := Set.univ) (L := 3) (LoopState.init (0 : Fin 3)) 0
    {1} (by simp [LoopState.init]) (by simp [LoopState.init])
    (fun y hy => Or.inl (by
      simp only [pathAdj] at hy
      simp only [Set.mem_singleton_iff]
      ext; simp; omega))
  have run := ((Relation.ReflTransGen.single h1).tail
    (LoopStep.claim _ ((0 : Fin 3), (1 : Fin 3)) (by simp [LoopState.init])
      (by simp [LoopState.init]) (by simp [LoopState.init]))).tail
    (LoopStep.undecided _ (1 : Fin 3) 0 (by simp))
  refine ⟨_, run, ?fin, fun σ' => LoopState.terminal_of_final ?fin, ?_, ?_, ?_, ?_, ?_⟩
  case fin =>
    refine ⟨fun y hy => ?_, ?_, fun y => ?_⟩
    · simp only [Function.update_apply, LoopState.init] at hy
      split_ifs at hy with ha hb
      simp_all
    · ext p
      simp [LoopState.init]
    · simp [Function.update_apply, LoopState.init]
  · simp [LoopState.U, LoopState.init]
  · simp [LoopState.init]
  · simp [pathAdj]
  · exact Relation.ReflTransGen.tail (Relation.ReflTransGen.single (by simp [pathAdj]))
      (by simp [pathAdj] : pathAdj 1 2)
  · simp [LoopState.E, Function.update_apply, LoopState.init]

end Loop

end Rpopt
