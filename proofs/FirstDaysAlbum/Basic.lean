/-
SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
-/
import Mathlib.Data.Nat.GCD.Basic
import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.FieldSimp
import Mathlib.Tactic.Positivity

/-!
# First days album

When two clocks meet, and why a tempo that follows the data leaves the data's own time as it is.
The facts are about exact numbers; the Rust code rounds. Every theorem named in `claims.yaml`
lives in the `FirstDaysAlbum` namespace.

Periods of clocks are counted here in whole units, such as half hours: 10 for the human clock of
five hours, 6, 5 and 4 for the mouse's of 3, 2½ and 2 hours.
-/

namespace FirstDaysAlbum

/-! ## Two clocks -/

/-- Two clocks that begin together, one with a tick every `a` units, the other every `b` units. Tick
number `k` of the first one falls on a tick of the second exactly when `b / gcd a b` divides `k`. -/
theorem clocks_meet (a b k : ℕ) (ha : 0 < a) : b ∣ k * a ↔ b / Nat.gcd a b ∣ k := by
  have hg : 0 < Nat.gcd a b := Nat.gcd_pos_of_pos_left b ha
  have hb : b / Nat.gcd a b * Nat.gcd a b = b := Nat.div_mul_cancel (Nat.gcd_dvd_right a b)
  have ha' : a / Nat.gcd a b * Nat.gcd a b = a := Nat.div_mul_cancel (Nat.gcd_dvd_left a b)
  have hc : Nat.Coprime (b / Nat.gcd a b) (a / Nat.gcd a b) :=
    (Nat.coprime_div_gcd_div_gcd hg).symm
  constructor
  · intro h
    have h1 : b / Nat.gcd a b * Nat.gcd a b ∣ k * (a / Nat.gcd a b) * Nat.gcd a b := by
      rw [hb, mul_assoc, ha']; exact h
    exact hc.dvd_of_dvd_mul_right (Nat.dvd_of_mul_dvd_mul_right hg h1)
  · intro h
    have h1 : b / Nat.gcd a b * Nat.gcd a b ∣ k * a :=
      mul_dvd_mul h (Nat.gcd_dvd_left a b)
    rwa [hb] at h1

/-- A clock of five hours meets one of three hours at every third of its ticks, one of two hours at
every second, and one of two and a half hours at each. -/
theorem human_and_mouse (k : ℕ) :
    (6 ∣ k * 10 ↔ 3 ∣ k) ∧ (4 ∣ k * 10 ↔ 2 ∣ k) ∧ 5 ∣ k * 10 :=
  ⟨clocks_meet 10 6 k (by norm_num), clocks_meet 10 4 k (by norm_num), ⟨2 * k, by omega⟩⟩

/-! ## Tempos that follow the data -/

/-- At `tempo` beats a minute, `beats` beats last so many seconds. -/
noncomputable def seconds (beats tempo : ℝ) : ℝ := beats * (60 / tempo)

/-- A tick of `n` beats, at the tempo that is worked out from a period of `period` hours and the
factor `factor`, lasts exactly the period divided by the factor. -/
theorem tick_keeps_its_time (n period factor : ℝ) (hn : 0 < n) (hp : 0 < period)
    (hf : 0 < factor) :
    seconds n (60 * n * factor / (3600 * period)) = 3600 * period / factor := by
  unfold seconds
  field_simp

/-- Whatever number `r` of heartbeats goes to a beat of the music: if the tempo of the music is the
heart's rate divided by `r`, then one heartbeat, which is `1 / r` beats of the music, lasts 60
seconds divided by the heart's rate. -/
theorem heartbeat_keeps_its_time (r rate : ℝ) (hr : 0 < r) (h : 0 < rate) :
    seconds (1 / r) (rate / r) = 60 / rate := by
  unfold seconds
  field_simp

end FirstDaysAlbum
