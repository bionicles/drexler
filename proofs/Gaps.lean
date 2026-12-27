/-!
# Can a cleverer order avoid the gaps?

A row of atoms has `n` places for pairs of carbon, side by side. In our simulations, a pair that is laid where both places
beside it are empty lands well. One that is laid beside another often leans on it instead. So, is there an order in which no
pair ever meets a neighbour?

No. Whatever the order, at least half of all pairs are laid beside one that is already there. And only a row with an odd number
of places lets every one of those have a neighbour on *both* sides. So laying a pair beside another has to work: no order goes
round it. This holds for one row that is filled pair by pair, where every pair stays. It is about counting, not about chemistry:
it does not say that a pair cannot land well in a gap, nor how often one does. Only trials can tell.

An order is a function `at`: place `i` is filled at time `at i`, and no two at the same time.

    lean proofs/Gaps.lean
-/

namespace Gaps

/-- The place to the right of `i` is in the row, and was filled before it. -/
def rightFirst (n : Nat) (time : Nat → Nat) (i : Nat) : Bool := decide (i + 1 < n ∧ time (i + 1) < time i)

/-- The place to the left of `i` was filled before it. -/
def leftFirst (time : Nat → Nat) (i : Nat) : Bool := decide (0 < i ∧ time (i - 1) < time i)

/-- The pair in place `i` is laid beside one that is already there. -/
def meetsNeighbour (n : Nat) (time : Nat → Nat) (i : Nat) : Bool := rightFirst n time i || leftFirst time i

/-- How many pairs of a row are. -/
def meetings (n : Nat) (time : Nat → Nat) : Nat := (List.range n).countP (meetsNeighbour n time)

/-- If of every two numbers `2k` and `2k + 1` one has a property, then at least half of all numbers have it. -/
theorem half_of_all (p : Nat → Bool) (m : Nat) (h : ∀ k < m, p (2 * k) = true ∨ p (2 * k + 1) = true) :
    m ≤ (List.range (2 * m)).countP p := by
  induction m with
  | zero => exact Nat.zero_le _
  | succ m ih =>
    have before := ih fun k hk => h k (by omega)
    have here := h m (by omega)
    rw [show 2 * (m + 1) = 2 * m + 1 + 1 by omega, List.range_succ, List.range_succ]
    simp only [List.countP_append, List.countP_cons, List.countP_nil]
    rcases here with here | here <;> simp [here] <;> omega

theorem more_places_more_meetings (p : Nat → Bool) (m extra : Nat) :
    (List.range m).countP p ≤ (List.range (m + extra)).countP p := by
  induction extra with
  | zero => exact Nat.le_refl _
  | succ extra ih =>
    rw [← Nat.add_assoc, List.range_succ, List.countP_append]
    omega

/-- **Whatever the order, at least half of all pairs are laid beside one that is already there.** -/
theorem no_order_avoids_neighbours (n : Nat) (time : Nat → Nat)
    (distinct : ∀ i j, i < n → j < n → time i = time j → i = j) : n / 2 ≤ meetings n time := by
  have half : n / 2 ≤ (List.range (2 * (n / 2))).countP (meetsNeighbour n time) := by
    refine half_of_all _ _ fun k hk => ?_
    have differ : time (2 * k) ≠ time (2 * k + 1) := fun same => by
      have := distinct _ _ (by omega) (by omega) same
      omega
    rcases Nat.lt_or_gt_of_ne differ with first | first
    · right
      simp [meetsNeighbour, leftFirst, first]
    · left
      have : 2 * k + 1 < n := by omega
      simp [meetsNeighbour, rightFirst, first, this]
  have all := more_places_more_meetings (meetsNeighbour n time) (2 * (n / 2)) (n % 2)
  rw [show 2 * (n / 2) + n % 2 = n by omega] at all
  exact Nat.le_trans half all

/-- Every pair has either no neighbour yet, or one on both sides: nobody ever leans on a single one. -/
def neverJustOne (n : Nat) (time : Nat → Nat) : Prop := ∀ i < n, rightFirst n time i = leftFirst time i

/-- Then the places alternate: every second one is filled before both of its neighbours. -/
theorem places_alternate (n : Nat) (time : Nat → Nat)
    (distinct : ∀ i j, i < n → j < n → time i = time j → i = j) (h : neverJustOne n time) :
    ∀ i < n, leftFirst time i = decide (i % 2 = 1) := by
  intro i
  induction i with
  | zero => intro _; simp [leftFirst]
  | succ i ih =>
    intro hi
    have here := ih (by omega)
    have same := h i (by omega)
    have differ : time i ≠ time (i + 1) := fun same => by
      have := distinct _ _ (by omega) (by omega) same
      omega
    rw [here] at same
    simp only [rightFirst, leftFirst, Nat.add_sub_cancel] at same ⊢
    rcases Nat.mod_two_eq_zero_or_one i with even | odd
    · have : ¬ time (i + 1) < time i := by
        intro first
        simp [hi, first, even] at same
      have first : time i < time (i + 1) := by omega
      simp [first]
      omega
    · have first : time (i + 1) < time i := by
        simp [hi, odd] at same
        exact same
      have : ¬ time i < time (i + 1) := by omega
      simp [this]
      omega

/-- **Only a row with an odd number of places has an order in which nobody ever leans on a single neighbour.** -/
theorem only_odd_rows_close_evenly (n : Nat) (time : Nat → Nat) (some : 0 < n)
    (distinct : ∀ i j, i < n → j < n → time i = time j → i = j) (h : neverJustOne n time) : n % 2 = 1 := by
  have last := places_alternate n time distinct h (n - 1) (by omega)
  have even := h (n - 1) (by omega)
  have nobody : rightFirst n time (n - 1) = false := by simp [rightFirst]; omega
  rw [nobody, last] at even
  simp at even
  omega

/-- The order of the film: every second place first, and then the gaps. -/
def everySecond (n i : Nat) : Nat := if i % 2 = 0 then i else n + i

/-- **In a row with an odd number of places, it does that**, so nothing better can be asked of an order. -/
theorem every_second_first_is_best (n : Nat) (odd : n % 2 = 1) : neverJustOne n (everySecond n) := by
  intro i hi
  refine decide_eq_decide.mpr ?_
  unfold everySecond
  rcases Nat.mod_two_eq_zero_or_one i with even | uneven
  · rw [ite_eq_left even, ite_eq_right (by omega : ¬ (i + 1) % 2 = 0)]
    by_cases first : i = 0
    · omega
    · rw [ite_eq_right (by omega : ¬ (i - 1) % 2 = 0)]
      omega
  · rw [ite_eq_right (by omega : ¬ i % 2 = 0), ite_eq_left (by omega : (i + 1) % 2 = 0), ite_eq_left (by omega : (i - 1) % 2 = 0)]
    omega

/-!
## How often may a gap go wrong?

If each of `N` pairs lands well `a` times out of `a + d`, independently of the others, all of them do `a ^ N` times out of
`(a + d) ^ N`.
-/

/-- Bernoulli's inequality, in whole numbers. -/
theorem all_go_well_seldom (a d N : Nat) : a ^ N * (a + N * d) ≤ a * (a + d) ^ N := by
  induction N with
  | zero => simp
  | succ N ih =>
    have less : a ^ N ≤ (a + d) ^ N := Nat.pow_le_pow_left (by omega) N
    calc a ^ (N + 1) * (a + (N + 1) * d)
        = a * (a ^ N * (a + N * d)) + a * d * a ^ N := by
          rw [Nat.pow_succ, Nat.succ_mul]
          simp only [Nat.mul_add, Nat.add_mul, Nat.mul_assoc, Nat.mul_comm, Nat.mul_left_comm, Nat.add_assoc]
      _ ≤ a * (a * (a + d) ^ N) + a * d * (a + d) ^ N :=
          Nat.add_le_add (Nat.mul_le_mul_left a ih) (Nat.mul_le_mul_left (a * d) less)
      _ = a * (a + d) ^ (N + 1) := by
          rw [Nat.pow_succ]
          generalize (a + d) ^ N = all
          rw [Nat.mul_comm all, Nat.add_mul, Nat.mul_add, Nat.mul_assoc a d]

/-- **If one pair in `N + 1` or more goes wrong, at most half of all blocks with `N` such pairs are good.** -/
theorem half_of_the_blocks_at_most (N : Nat) (some : 0 < N) : 2 * N ^ N ≤ (N + 1) ^ N := by
  have h := all_go_well_seldom N 1 N
  have : N * (2 * N ^ N) ≤ N * (N + 1) ^ N := by
    calc N * (2 * N ^ N) = N ^ N * (N + N * 1) := by
          rw [Nat.mul_one, ← Nat.two_mul]; simp only [Nat.mul_comm, Nat.mul_left_comm]
      _ ≤ N * (N + 1) ^ N := h
  exact Nat.le_of_mul_le_mul_left this some

end Gaps

#print axioms Gaps.no_order_avoids_neighbours
#print axioms Gaps.only_odd_rows_close_evenly
#print axioms Gaps.every_second_first_is_best
#print axioms Gaps.half_of_the_blocks_at_most
