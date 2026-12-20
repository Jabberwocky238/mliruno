import Std.Tactic.BVDecide
set_option maxRecDepth 4096
namespace Sem

/-- 值：`p` 为真是 poison -/
structure PV (w : Nat) where
  p : Bool
  v : BitVec w

/-- `t` 精化 `s`：源是 poison 时目标任意，否则目标不是 poison 且相等 -/
def Refines {w : Nat} (s t : PV w) : Prop := s.p = true ∨ (t.p = false ∧ s.v = t.v)

def leaf {w} (x : BitVec w) : PV w := ⟨false, x⟩
def const {w} (x : BitVec w) : PV w := ⟨false, x⟩
def poison {w} : PV w := ⟨true, 0⟩

def add {w} (nsw nuw : Bool) (a b : PV w) : PV w :=
  ⟨a.p || b.p || (nsw && BitVec.saddOverflow a.v b.v) || (nuw && BitVec.uaddOverflow a.v b.v), a.v + b.v⟩
def sub {w} (nsw nuw : Bool) (a b : PV w) : PV w :=
  ⟨a.p || b.p || (nsw && BitVec.ssubOverflow a.v b.v) || (nuw && BitVec.usubOverflow a.v b.v), a.v - b.v⟩
def mul {w} (nsw nuw : Bool) (a b : PV w) : PV w :=
  ⟨a.p || b.p || (nsw && BitVec.smulOverflow a.v b.v) || (nuw && BitVec.umulOverflow a.v b.v), a.v * b.v⟩
def shl {w} (nsw nuw : Bool) (a b : PV w) : PV w :=
  ⟨a.p || b.p || decide (BitVec.ofNat w w ≤ b.v ∧ w < 2 ^ w) || (nuw && ((a.v <<< b.v) >>> b.v != a.v))
      || (nsw && ((a.v <<< b.v).sshiftRight' b.v != a.v)), a.v <<< b.v⟩
def lshr {w} (a b : PV w) : PV w := ⟨a.p || b.p || decide (BitVec.ofNat w w ≤ b.v ∧ w < 2 ^ w), a.v >>> b.v⟩
def ashr {w} (a b : PV w) : PV w := ⟨a.p || b.p || decide (BitVec.ofNat w w ≤ b.v ∧ w < 2 ^ w), a.v.sshiftRight' b.v⟩
def and {w} (a b : PV w) : PV w := ⟨a.p || b.p, a.v &&& b.v⟩
def or {w} (a b : PV w) : PV w := ⟨a.p || b.p, a.v ||| b.v⟩
def xor {w} (a b : PV w) : PV w := ⟨a.p || b.p, a.v ^^^ b.v⟩
def udiv {w} (a b : PV w) : PV w := ⟨a.p || b.p || b.v == 0, a.v / b.v⟩
def urem {w} (a b : PV w) : PV w := ⟨a.p || b.p || b.v == 0, a.v % b.v⟩
def sdiv {w} (a b : PV w) : PV w := ⟨a.p || b.p || b.v == 0 || (a.v == BitVec.intMin w && b.v == -1), a.v.sdiv b.v⟩
def srem {w} (a b : PV w) : PV w := ⟨a.p || b.p || b.v == 0 || (a.v == BitVec.intMin w && b.v == -1), a.v.srem b.v⟩
def icmp {w} (f : BitVec w → BitVec w → Bool) (a b : PV w) : PV 1 := ⟨a.p || b.p, BitVec.ofBool (f a.v b.v)⟩
def select {w} (c : PV 1) (a b : PV w) : PV w :=
  ⟨c.p || (bif c.v == 1#1 then a.p else b.p), bif c.v == 1#1 then a.v else b.v⟩
def zext {w} (n : Nat) (a : PV w) : PV n := ⟨a.p, a.v.zeroExtend n⟩
def sext {w} (n : Nat) (a : PV w) : PV n := ⟨a.p, a.v.signExtend n⟩
def trunc {w} (n : Nat) (a : PV w) : PV n := ⟨a.p, a.v.truncate n⟩

end Sem
open Sem

/-- 展开语义后交给位向量判定过程 -/
macro "rule_decide" : tactic => `(tactic| (
  simp only [Refines, leaf, const, poison, Sem.add, Sem.sub, Sem.mul, Sem.shl, Sem.lshr, Sem.ashr, Sem.and, Sem.or, Sem.xor,
    Sem.udiv, Sem.urem, Sem.sdiv, Sem.srem, Sem.icmp, Sem.select, Sem.zext, Sem.sext, Sem.trunc]
  bv_decide (config := { timeout := 60 })))

/-! 重结合 `(x op C1) op C2 → x op (C1 op C2)`（instcombine.rs `binary`）在各种标记下能保留什么。
里层标记 (n1,u1)、外层 (n2,u2)、改写后 (n,u)。 -/

/-- 修法的核心：改写后不带标记，任何标记组合都成立（add / mul / shl，i64） -/
theorem fix_add_drop (n1 u1 n2 u2 : Bool) (x c1 c2 : BitVec 64) :
    Refines (add n2 u2 (add n1 u1 (leaf x) (const c1)) (const c2)) (add false false (leaf x) (const (c1 + c2))) := by
  rule_decide
/-- i8：乘法结合律的位爆破在 i16 上 60 秒超时 -/
theorem fix_mul_drop (n1 u1 n2 u2 : Bool) (x c1 c2 : BitVec 8) :
    Refines (mul n2 u2 (mul n1 u1 (leaf x) (const c1)) (const c2)) (mul false false (leaf x) (const (c1 * c2))) := by
  rule_decide
theorem fix_shl_drop (n1 u1 n2 u2 : Bool) (x c1 c2 : BitVec 64) (h : c1 + c2 < 64) (h1 : c1 < 64) (h2 : c2 < 64) :
    Refines (shl n2 u2 (shl n1 u1 (leaf x) (const c1)) (const c2)) (shl false false (leaf x) (const (c1 + c2))) := by
  rule_decide

/-- 两层都带 nuw 时 nuw 可以留下（add，i64） -/
theorem fix_add_keep_nuw (n1 n2 : Bool) (x c1 c2 : BitVec 64) :
    Refines (add n2 true (add n1 true (leaf x) (const c1)) (const c2)) (add false true (leaf x) (const (c1 + c2))) := by
  rule_decide
/-- 同上（mul，i8：乘法的位爆破随位宽涨得快） -/
theorem fix_mul_keep_nuw (n1 n2 : Bool) (x c1 c2 : BitVec 8) :
    Refines (mul n2 true (mul n1 true (leaf x) (const c1)) (const c2)) (mul false true (leaf x) (const (c1 * c2))) := by
  rule_decide
