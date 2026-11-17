/-
search-cut (merged at 14837de; lines at 13aff10): four per-region caches of the neighbour search in
`src/algorithms/mplcp.rs`, keyed on the thread-local `REGION_EPOCH` (2153), bumped once per region
at the top of `expand_candidates` (6144): the row gradient norms (`gcache`, `adjacent` 3785-3803),
the Seen key, size, bits, z rows and slack columns of the active set (`ACache::ensure` and `fill`,
2173-2219), and the pivot measure handed from `adjacent` to `rank1_inner` (`pm_full`, 3896-3927;
`pmeas_of`, 2318-2329).

(a) The memo. `memo_sound`: a cache read keyed on an epoch returns `f x` (the value the old code
computes from the input `x`) on every read of a trace in which the reads between two bumps all
see the same input (`OneInput`); the epoch only grows, and epoch 0 never hits. `expand_trace` and
`memo_expand`: a thread whose reads all come from `expand_candidates` (a bump, then reads with that
region's input) satisfies `OneInput`. The extra validity test of `gcache` (`len() == n`) is the
parameter `chk`; it can only turn hits into misses.

(b) The key. `foldl_perm`, `xor_foldl_perm`, `xor_enum_eq`: an XOR fold does not depend on the order
of a finite set's enumeration. `key0_cached_eq`: `rank1_inner`'s key of `A + {c}` from the cache
(`key(A) ^ z(c)`, 2661) equals the old `(eq_key ^ z(c)) ^ z(rows...)` (2668-2679).
`bits_cached_eq`: the bits likewise (OR order). `words_eq`: `Seen::words()` is the old width.
`push_filter`, `colw_map`: the cached z rows are the old filter in row order, and `ccols[ai]` is the
column the old code looked up for `zall[ai]`.

(c) The pivot measure. `pm_cell_sound`: the cell returns the measure on every call when it starts
empty or at the measure. `pm_handed`: what `adjacent` hands over is the measure of
`(pv[0], col_of(comp(rvar pv[0])))`, and past `rank1_inner`'s gate (2308-2316: `zrows = [c]`, `pv = [c]`)
that is the pair `(c, kk)` the old code measured.
-/
import Mathlib.Data.List.Basic
import Mathlib.Data.List.Perm.Basic
import Mathlib.Data.Finset.Basic
import Mathlib.Data.BitVec

set_option linter.unusedSectionVars false

namespace Rpopt

namespace SearchCut

/-! ### (a) The epoch memo -/

/-- What a thread does to a cache: bump the epoch (`expand_candidates`, 6144), or read the cache
with an input `x` (the region's `p`, `tab`, `seen` and switch mask, all that `fill` reads). -/
inductive Ev (X : Type*)
  | bump
  | read (x : X)

/-- The thread's epoch, the epoch the cache was filled for (`ACache.epoch`, `gcache_epoch`) and the
cached value. -/
structure Memo (V : Type*) where
  epoch : ℕ
  cepoch : ℕ
  val : V

variable {X V : Type*}

/-- One event. A read hits when the cache is for this epoch, the epoch is not 0 and the extra test
passes (`ensure`, 2175: `self.epoch == epoch && epoch != 0`; `gcache`, 3786-3787: also
`gcache.len() == n`); otherwise it fills from the input. -/
def memoStep (f : X → V) (chk : V → X → Bool) (s : Memo V) : Ev X → Memo V × Option V
  | .bump => ({ s with epoch := s.epoch + 1 }, none)
  | .read x =>
    if s.cepoch = s.epoch ∧ s.epoch ≠ 0 ∧ chk s.val x = true then (s, some s.val)
    else ({ s with cepoch := s.epoch, val := f x }, some (f x))

/-- The values the reads of a trace return, through the cache. -/
def memoRun (f : X → V) (chk : V → X → Bool) : Memo V → List (Ev X) → List V
  | _, [] => []
  | s, e :: t => (memoStep f chk s e).2.toList ++ memoRun f chk (memoStep f chk s e).1 t

/-- The values the old code computes: `f x` at every read. -/
def pureRun (f : X → V) : List (Ev X) → List V
  | [] => []
  | .bump :: t => pureRun f t
  | .read x :: t => f x :: pureRun f t

/-- **The call structure.** Between two bumps every read sees one input; `cur` is the input of the
current epoch, if a read has happened in it. -/
def OneInput : Option X → List (Ev X) → Prop
  | _, [] => True
  | _, .bump :: t => OneInput none t
  | cur, .read x :: t => (cur = none ∨ cur = some x) ∧ OneInput (some x) t

/-- The invariant: the cache is never ahead of the epoch, and a cache for the current (nonzero)
epoch holds `f` of the current epoch's input. -/
def MemoInv (f : X → V) (s : Memo V) (cur : Option X) : Prop :=
  s.cepoch ≤ s.epoch ∧ (s.cepoch = s.epoch → s.epoch ≠ 0 → ∃ x, cur = some x ∧ s.val = f x)

theorem memo_inv_run (f : X → V) (chk : V → X → Bool) (tr : List (Ev X)) :
    ∀ (s : Memo V) (cur : Option X), MemoInv f s cur → OneInput cur tr →
      memoRun f chk s tr = pureRun f tr := by
  induction tr with
  | nil => intro s cur _ _; rfl
  | cons e t ih =>
    intro s cur hinv hone
    cases e with
    | bump =>
      simp only [memoRun, memoStep, Option.toList_none, List.nil_append, pureRun]
      apply ih _ none _ hone
      refine ⟨Nat.le_succ_of_le hinv.1, fun h => ?_⟩
      exact absurd h (by have := hinv.1; simp only; omega)
    | read x =>
      obtain ⟨hcur, hrest⟩ := hone
      simp only [memoRun, pureRun]
      by_cases hhit : s.cepoch = s.epoch ∧ s.epoch ≠ 0 ∧ chk s.val x = true
      · obtain ⟨x', hx', hv⟩ := hinv.2 hhit.1 hhit.2.1
        have hxx : x' = x := by
          rcases hcur with h | h
          · rw [h] at hx'; cases hx'
          · rw [h] at hx'; exact (Option.some.inj hx').symm
        subst hxx
        have hstep : memoStep f chk s (.read x') = (s, some s.val) := by
          unfold memoStep; exact ite_eq_left hhit
        rw [hstep]
        simp only [Option.toList_some, List.singleton_append, hv]
        congr 1
        exact ih s (some x') ⟨hinv.1, fun _ _ => ⟨x', rfl, hv⟩⟩ hrest
      · have hstep : memoStep f chk s (.read x) =
            ({ s with cepoch := s.epoch, val := f x }, some (f x)) := by
          unfold memoStep; exact ite_eq_right hhit
        rw [hstep]
        simp only [Option.toList_some, List.singleton_append]
        congr 1
        exact ih _ (some x) ⟨le_refl _, fun _ _ => ⟨x, rfl, rfl⟩⟩ hrest

/-- **The memo lemma.** From a state whose cache is not for the current nonzero epoch (the thread
start: `REGION_EPOCH` 0, `ACache::default()` and `AdjBufs::default()` with epoch 0), every read of a
trace that satisfies the call structure returns what the old code computed. -/
theorem memo_sound (f : X → V) (chk : V → X → Bool) (s : Memo V) (hle : s.cepoch ≤ s.epoch)
    (hcold : s.cepoch = s.epoch → s.epoch = 0) (tr : List (Ev X)) (h : OneInput none tr) :
    memoRun f chk s tr = pureRun f tr :=
  memo_inv_run f chk tr s none ⟨hle, fun h1 h2 => absurd (hcold h1) h2⟩ h

/-- A thread's trace when every read comes from `expand_candidates`: per region a bump, then the
reads of `adjacent`, `toggle_known`, `all_neighbours_known` and `rank1_inner`, all with that region's
input. -/
def expandTrace : List (X × ℕ) → List (Ev X)
  | [] => []
  | (x, k) :: rest => .bump :: (List.replicate k (Ev.read x) ++ expandTrace rest)

theorem oneInput_replicate (x : X) (k : ℕ) (t : List (Ev X)) (ht : ∀ c, OneInput c t) :
    ∀ c, (c = none ∨ c = some x) → OneInput c (List.replicate k (Ev.read x) ++ t) := by
  induction k with
  | zero => intro c _; exact ht c
  | succ k ih =>
    intro c hc
    simp only [List.replicate_succ, List.cons_append, OneInput]
    exact ⟨hc, ih (some x) (Or.inr rfl)⟩

theorem expand_trace (L : List (X × ℕ)) : ∀ c, OneInput c (expandTrace L) := by
  induction L with
  | nil => intro c; trivial
  | cons r rest ih =>
    obtain ⟨x, k⟩ := r
    intro c
    simp only [expandTrace, OneInput]
    exact oneInput_replicate x k _ ih none (Or.inl rfl)

/-- **The caches are exact on the code's call structure**: from the thread start, every read of a
trace made of `expand_candidates` calls returns the old value. -/
theorem memo_expand (f : X → V) (chk : V → X → Bool) (v : V) (L : List (X × ℕ)) :
    memoRun f chk ⟨0, 0, v⟩ (expandTrace L) = pureRun f (expandTrace L) :=
  memo_sound f chk _ (le_refl 0) (fun _ => rfl) _ (expand_trace L none)

/-- **Without the call structure the cache is stale**: two reads with different inputs in one epoch
(a caller outside `expand_candidates`, or another tableau before the next bump) get the first input's
value. -/
theorem memo_stale_without_bump :
    memoRun (X := ℕ) (fun x => x) (fun _ _ => true) ⟨0, 0, 0⟩ [.bump, .read 1, .read 2] = [1, 1] ∧
      pureRun (X := ℕ) (fun x => x) [.bump, .read 1, .read 2] = [1, 2] := by
  decide

/-! ### (b) The XOR key and the bits -/

/-- A fold of a commutative and associative operation does not depend on the order of the list. -/
theorem foldl_perm {G : Type*} (op : G → G → G) (hc : ∀ a b, op a b = op b a)
    (ha : ∀ a b c, op (op a b) c = op a (op b c)) {l l' : List G} (hp : l.Perm l') (g : G) :
    l.foldl op g = l'.foldl op g :=
  hp.foldl_eq' (fun x _ y _ z => by rw [ha, hc x y, ← ha]) g

/-- XOR on `u128` (`BitVec 128`; any width). -/
theorem xor_foldl_perm {n : ℕ} {l l' : List (BitVec n)} (hp : l.Perm l') (g : BitVec n) :
    l.foldl (· ^^^ ·) g = l'.foldl (· ^^^ ·) g :=
  foldl_perm _ BitVec.xor_comm BitVec.xor_assoc hp g

/-- **An XOR fold over a finite set is independent of the order**: two duplicate-free enumerations
of the same finite set of indices give the same key. -/
theorem xor_enum_eq {n : ℕ} {α : Type*} [DecidableEq α] (z : α → BitVec n) {l l' : List α}
    (hl : l.Nodup) (hl' : l'.Nodup) (hs : l.toFinset = l'.toFinset) (g : BitVec n) :
    (l.map z).foldl (· ^^^ ·) g = (l'.map z).foldl (· ^^^ ·) g :=
  xor_foldl_perm ((List.perm_of_nodup_nodup_toFinset_eq hl hl' hs).map z) g

/-- XORing a word into the start of a fold is XORing it at the end. -/
theorem xor_foldl_start {n : ℕ} (l : List (BitVec n)) (a c : BitVec n) :
    l.foldl (· ^^^ ·) (a ^^^ c) = l.foldl (· ^^^ ·) a ^^^ c := by
  induction l generalizing a with
  | nil => rfl
  | cons w t ih =>
    simp only [List.foldl_cons]
    rw [← ih]
    congr 1
    rw [BitVec.xor_assoc, BitVec.xor_comm c w, ← BitVec.xor_assoc]

/-- **The cached key of `A + {c}` is the old one.** Old (2668-2679): `key0 = eq_key ^ z(ic)`, then
`key0 ^= z(i)` over the z rows in row order. Cached (`fill` 2199-2208, read at 2661):
`key = eq_key ^ z(i)...` in the same row order, then `key0 = key ^ z(ic)`. `zs` are the words of
the z rows. -/
theorem key0_cached_eq {n : ℕ} (eqKey zic : BitVec n) (zs : List (BitVec n)) :
    zs.foldl (· ^^^ ·) eqKey ^^^ zic = zs.foldl (· ^^^ ·) (eqKey ^^^ zic) :=
  (xor_foldl_start zs eqKey zic).symm

/-- And so the key of every member `A + {c} - {j}` (`key0 ^ z(ij)`, 2692). -/
theorem member_key_cached_eq {n : ℕ} (eqKey zic zij : BitVec n) (zs : List (BitVec n)) :
    (zs.foldl (· ^^^ ·) eqKey ^^^ zic) ^^^ zij = zs.foldl (· ^^^ ·) (eqKey ^^^ zic) ^^^ zij := by
  rw [key0_cached_eq]

/-- Setting bits (`bits[i >> 6] |= 1 << (i & 63)`) as inserting into the set the bit set stands for. -/
def setBits (s : Finset ℕ) (l : List ℕ) : Finset ℕ := l.foldl (fun s i => insert i s) s

theorem setBits_insert (s : Finset ℕ) (l : List ℕ) (c : ℕ) :
    setBits (insert c s) l = insert c (setBits s l) := by
  induction l generalizing s with
  | nil => rfl
  | cons i t ih =>
    simp only [setBits, List.foldl_cons] at *
    rw [Finset.insert_comm, ih]

/-- **The cached bits of `A + {c}` are the old ones.** Old (2669-2681): the equality rows, then `c`,
then the z rows. Cached: the equality rows and the z rows (`fill`), then `c` (2665). -/
theorem bits_cached_eq (eqs zs : List ℕ) (c : ℕ) :
    insert c (setBits (setBits ∅ eqs) zs) = setBits (insert c (setBits ∅ eqs)) zs :=
  (setBits_insert _ zs c).symm

/-- **The bit-set width.** `Seen::new(max, ..)` (seen_set.rs 71-73, called by `new_seen` with
`max = max(ineq ∪ eq)`, mplcp.rs 4990-4993) allocates `max + 1` Zobrist words, so `words()`
(seen_set.rs 81-83, `((len - 1) >> 6) + 1`) is the old `(max >> 6) + 1`. -/
theorem words_eq (max : ℕ) : (max + 1 - 1) / 64 + 1 = max / 64 + 1 := by
  rw [Nat.add_sub_cancel]

/-- The cache's z rows (`fill` 2204-2214: push `i` when `rvar(i)` is a multiplier, over
`rvars().iter().enumerate()`) are the old `(0..n).filter(..)` (2447), in the same order. -/
theorem push_filter {α : Type*} (q : α → Bool) (l : List α) (acc : List α) :
    l.foldl (fun acc i => if q i then acc ++ [i] else acc) acc = acc ++ l.filter q := by
  induction l generalizing acc with
  | nil => simp
  | cons i t ih =>
    by_cases hi : q i = true
    · simp [hi, ih, List.filter_cons_of_pos hi]
    · have hi' : q i = false := by simpa using hi
      simp [hi', ih, List.filter_cons_of_neg hi]

/-- The pushes of `fill` with the column (2214: `colw.push(col_of(x - n))` next to `zrows.push(i)`). -/
def fillRows {β : Type*} (q : ℕ → Bool) (g : ℕ → β) (l : List ℕ) (acc : List ℕ × List β) :
    List ℕ × List β :=
  l.foldl (fun acc i => if q i then (acc.1 ++ [i], acc.2 ++ [g i]) else acc) acc

theorem fillRows_spec {β : Type*} (q : ℕ → Bool) (g : ℕ → β) (l : List ℕ) (zs : List ℕ) :
    fillRows q g l (zs, zs.map g) = (zs ++ l.filter q, (zs ++ l.filter q).map g) := by
  induction l generalizing zs with
  | nil => simp [fillRows]
  | cons i t ih =>
    unfold fillRows at *
    by_cases hi : q i = true
    · simp only [List.foldl_cons, hi, ite_true]
      have := ih (zs ++ [i])
      rw [List.map_append, List.map_singleton] at this
      rw [this, List.filter_cons_of_pos hi]
      simp
    · have hi' : q i = false := by simpa using hi
      simp only [List.foldl_cons, hi', Bool.false_eq_true, ite_false]
      rw [ih zs, List.filter_cons_of_neg hi]

/-- **`ccols[ai]` is the old column.** The cached columns are the map of the column lookup over the
cached z rows, so the multiplier loop (2507-2512: `for (ai, &i) in zrows_all.iter().enumerate()`,
`ccols[ai]`) reads `col_of(rvar(i) - n)` for its own `i`. -/
theorem colw_map {β : Type*} (q : ℕ → Bool) (g : ℕ → β) (l : List ℕ) (ai : ℕ)
    (h : ai < ((fillRows q g l ([], [])).2).length) :
    ((fillRows q g l ([], [])).2)[ai] =
      g (((fillRows q g l ([], [])).1)[ai]'(by
        have := fillRows_spec q g l []
        simp only [List.map_nil] at this
        rw [this] at h ⊢
        simpa using h)) := by
  have hs := fillRows_spec q g l []
  simp only [List.map_nil, List.nil_append] at hs
  simp only [hs, List.getElem_map]

/-! ### (c) The pivot measure handed from `adjacent` -/

/-- One call of `pmeas_of` (2318-2329) with the switch on: the cell's value, or the measure `pm`,
which is then stored. -/
def pmCall (pm : V) (cell : Option V) : V × Option V :=
  match cell with
  | some v => (v, some v)
  | none => (pm, some pm)

/-- The values of `k` calls. -/
def pmCalls (pm : V) : ℕ → Option V → List V
  | 0, _ => []
  | k + 1, cell => (pmCall pm cell).1 :: pmCalls pm k (pmCall pm cell).2

/-- **The cell is exact**: if it starts empty or at the measure, every call returns the measure. -/
theorem pm_cell_sound (pm : V) (k : ℕ) (cell : Option V) (h : cell = none ∨ cell = some pm) :
    pmCalls pm k cell = List.replicate k pm := by
  induction k generalizing cell with
  | zero => rfl
  | succ k ih =>
    rcases h with h | h <;> subst h <;> simp [pmCalls, pmCall, ih, List.replicate_succ]

/-- What `adjacent` hands over (3896-3927): with a single leaving row `v` (`pv = [v]`), the full
measure of `(v, col_of(comp(rvar v)))` when the single-row branch formed it (`formed`: `single`, no
layer dependency, and not decided by the pivot part outside the census build), else nothing. -/
def handed {V : Type*} (pm : ℕ → ℕ → V) (kkOf : ℕ → ℕ) (pv : List ℕ) (formed : Bool) : Option V :=
  match pv with
  | [v] => if formed then some (pm v (kkOf v)) else none
  | _ => none

/-- **The handed measure is the one `rank1_inner` would form.** Past its gate (2308-2316:
`zrows.len() == 1`, `pv.len() == 1`, `pv[0] == zrows[0]`, `c = zrows[0]`, `kk = col_of(comp(rvar c))`)
the handed value is `none` or the measure of `(c, kk)`. `pm` is a function of `(c, kk)` for the
region's fixed `p` and `tab` (`Basis::pivot_measure`, 625-638, reads only `row_var`, `t`, `p.m`), and
`zrows`, `pv`, `tab` do not change between 3896 and the calls at 4071 and 4095. -/
theorem pm_handed {V : Type*} (pm : ℕ → ℕ → V) (kkOf : ℕ → ℕ) (pv zrows : List ℕ) (formed : Bool)
    (hz : zrows.length = 1) (hp : pv.length = 1) (h0 : pv[0]'(by omega) = zrows[0]'(by omega)) :
    handed pm kkOf pv formed = none ∨
      handed pm kkOf pv formed = some (pm (zrows[0]'(by omega)) (kkOf (zrows[0]'(by omega)))) := by
  match pv, hp, h0 with
  | [v], _, h0 =>
    simp only [List.getElem_cons_zero] at h0
    unfold handed
    cases formed
    · left; rfl
    · right; simp [h0]

/-- So every `pmeas_of` of a gated `rank1_inner` call returns the measure the old code formed at
each of its uses. -/
theorem pm_reuse {V : Type*} (pm : ℕ → ℕ → V) (kkOf : ℕ → ℕ) (pv zrows : List ℕ) (formed : Bool)
    (hz : zrows.length = 1) (hp : pv.length = 1) (h0 : pv[0]'(by omega) = zrows[0]'(by omega))
    (k : ℕ) :
    pmCalls (pm (zrows[0]'(by omega)) (kkOf (zrows[0]'(by omega)))) k (handed pm kkOf pv formed) =
      List.replicate k (pm (zrows[0]'(by omega)) (kkOf (zrows[0]'(by omega)))) :=
  pm_cell_sound _ k _ (pm_handed pm kkOf pv zrows formed hz hp h0)

end SearchCut

end Rpopt
