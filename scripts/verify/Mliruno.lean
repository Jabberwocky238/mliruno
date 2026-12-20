/-
mliruno llvm 方言整数子集的语义与 instcombine 规则的精化证明（原型）。
每条定理的名字 = 规则编号，注释里写 Rust 源位置（crates/mlirpass/src/passes/dialects/llvm/instcombine.rs）。
检查：lean Mliruno.lean
-/
import Std.Tactic.BVDecide

namespace Mliruno

/-- 值：`none` 是 poison -/
abbrev Val (w : Nat) := Option (BitVec w)

/-- `tgt` 精化 `src`：源是 poison 时目标任意，否则必须相等 -/
def Refines {w : Nat} (src tgt : Val w) : Prop := src = none ∨ src = tgt

infix:50 " ⊒ " => Refines

instance {w : Nat} (s t : Val w) : Decidable (s ⊒ t) := by unfold Refines; infer_instance

/-- 溢出标记 -/
structure Flags where
  nsw : Bool := false
  nuw : Bool := false

def add {w} (f : Flags) (a b : BitVec w) : Val w :=
  if (f.nsw && BitVec.saddOverflow a b) || (f.nuw && BitVec.uaddOverflow a b) then none else some (a + b)

def mul {w} (f : Flags) (a b : BitVec w) : Val w :=
  if (f.nsw && BitVec.smulOverflow a b) || (f.nuw && BitVec.umulOverflow a b) then none else some (a * b)

/-- 先算里层再算外层 -/
def bind₂ {w} (x : Val w) (k : BitVec w → Val w) : Val w := x.bind k

/-! ## 1. 已发现的不健全改写：instcombine.rs:300-318
`(x op C1) op C2 → x op (C1 op C2)` 用 `set_operand` 原地改，外层标记原样保留。 -/

/-- 源：里层不带标记，外层带 `f` -/
def reassocAddSrc {w} (f : Flags) (x c1 c2 : BitVec w) : Val w := add f (x + c1) c2
/-- 现行实现：外层标记保留 -/
def reassocAddBug {w} (f : Flags) (x c1 c2 : BitVec w) : Val w := add f x (c1 + c2)
/-- 修法：改写后的 op 不带标记 -/
def reassocAddFix {w} (x c1 c2 : BitVec w) : Val w := add {} x (c1 + c2)

/-- 反例（i8，nsw）：x = −116，C1 = 74，C2 = 89。源得 47，现行实现得 poison -/
theorem reassoc_add_nsw_unsound :
    ¬ (reassocAddSrc {nsw := true} (0x8c#8) (0x4a#8) (0x59#8) ⊒ reassocAddBug {nsw := true} (0x8c#8) (0x4a#8) (0x59#8)) := by
  decide

/-- 丢掉标记后对所有输入、任意标记都是精化（i64） -/
theorem reassoc_add_fixed (nsw nuw : Bool) (x c1 c2 : BitVec 64) :
    reassocAddSrc {nsw, nuw} x c1 c2 ⊒ reassocAddFix x c1 c2 := by
  simp only [Refines, reassocAddSrc, reassocAddFix, add]
  cases nsw <;> cases nuw <;> simp <;> bv_decide

/-- 更细的修法：两个常量同号时 nsw 可以留下（LLVM 的做法之一），这里证 nuw：`C1 + C2` 不回绕时 nuw 可保留 -/
theorem reassoc_add_keep_nuw (x c1 c2 : BitVec 64)
    (hin : ¬ BitVec.uaddOverflow x c1) :
    add {nuw := true} (x + c1) c2 ⊒ add {nuw := true} x (c1 + c2) := by
  have key : ¬ BitVec.uaddOverflow (x + c1) c2 → ¬ BitVec.uaddOverflow x (c1 + c2) := by bv_decide
  simp only [Refines, add, Bool.false_and, Bool.true_and, Bool.false_or]
  by_cases h : BitVec.uaddOverflow (x + c1) c2
  · simp [h]
  · simp [h, key h, BitVec.add_assoc]

/-! ## 2. 纯值规则（无 poison）：改写前后相等 -/

/-- R483 And 区间合并：`x ≥u lo ∧ x ≤u hi` → `(x − lo) <u (hi − lo + 1)`，[lo, hi] 不是整个值域 -/
theorem r483_range_and (x lo hi : BitVec 64) (h1 : lo ≤ hi) (h2 : ¬ (lo = 0 ∧ hi = -1)) :
    (decide (lo ≤ x) && decide (x ≤ hi)) = decide (x - lo < hi - lo + 1) := by
  bv_decide

/-- R1167 xor 提公因式 -/
theorem r1167_xor_factor (x y z : BitVec 64) : (x &&& y) ^^^ (x &&& z) = x &&& (y ^^^ z) := by
  bv_decide

/-- R1023 SIGNRANGE（试验开关）：或 -/
theorem r1023_sign_range_or (x k : BitVec 64) (h1 : 0 < k) (h2 : k < 0x8000000000000000#64) :
    (decide (x < k) || x.slt 0) = x.slt k := by
  bv_decide

/-- R1023 SIGNRANGE（试验开关）：与 -/
theorem r1023_sign_range_and (x k : BitVec 64) (h1 : 0 < k) (h2 : k < 0x8000000000000000#64) :
    (decide (k ≤ x) && !x.slt 0) = !x.slt k := by
  bv_decide

/-- R2641 三路比较：`zext(x > y) − zext(x < y) == −1` ⇔ `x < y` -/
theorem r2641_three_way (x y : BitVec 64) :
    (((if y < x then 1#8 else 0#8) - (if x < y then 1#8 else 0#8)) == 0xff#8) = decide (x < y) := by
  bv_decide

/-- R1693 `(a − b) ≠ 0` ⇔ `a ≠ b` -/
theorem r1693_sub_zero (a b : BitVec 64) : (a - b != 0) = (a != b) := by
  bv_decide

/-- R269 `x /s −1` → `0 − x`。INT_MIN / −1 在源里是未定义行为；按回绕语义两边也相等，所以不需要前提 -/
theorem r269_sdiv_neg1 (x : BitVec 64) : x.sdiv (-1) = 0 - x := by
  bv_decide

/-- R803 字节铺满 → 乘 0x0101…01 -/
theorem r803_byte_splat (b : BitVec 8) :
    let e := b.zeroExtend 64
    (e ||| e <<< 8 ||| e <<< 16 ||| e <<< 24 ||| e <<< 32 ||| e <<< 40 ||| e <<< 48 ||| e <<< 56)
      = e * 0x0101010101010101#64 := by
  bv_decide

/-- R1228 `(zext X << c1) >>u c2` → `X >>u (c2 − c1)`（i32 → i64） -/
theorem r1228_shl_lshr (a : BitVec 32) (c1 c2 : BitVec 64)
    (h1 : c1 ≤ c2) (h2 : c2 < 64) (h3 : c1 ≤ 32) :
    (a.zeroExtend 64 <<< c1) >>> c2 = a.zeroExtend 64 >>> (c2 - c1) := by
  bv_decide

/-! ## 3. 算法级：除常数魔数（z3 60 秒超时的那条）
SMT 位爆破吃不动乘除法；在自然数上用线性算术一步证完。 -/

/-- u32 除以 10：`(x · 0xCCCCCCCD) >> 35 = x / 10` -/
theorem udiv10_magic_nat (x : Nat) (h : x < 4294967296) : x * 3435973837 / 34359738368 = x / 10 := by omega

/-- 落到位向量上，常量先当参数（直接带字面量做 simp 会让内核递归过深） -/
theorem udiv10_magic_gen (a : BitVec 32) (m : BitVec 64) (hm : m.toNat = 3435973837) (d : BitVec 32) (hd : d.toNat = 10) :
    ((a.setWidth 64 * m) >>> (35 : Nat)).setWidth 32 = a / d := by
  apply BitVec.eq_of_toNat_eq
  have ha : a.toNat < 4294967296 := a.isLt
  have h := udiv10_magic_nat a.toNat ha
  have e1 : a.toNat % 2 ^ 64 = a.toNat := Nat.mod_eq_of_lt (by omega)
  have e4 : (2 : Nat) ^ 35 = 34359738368 := by decide
  have e5 : a.toNat * 3435973837 % 2 ^ 64 = a.toNat * 3435973837 := Nat.mod_eq_of_lt (by omega)
  have e6 : a.toNat / 10 % 2 ^ 32 = a.toNat / 10 := Nat.mod_eq_of_lt (by omega)
  rw [BitVec.toNat_setWidth, BitVec.toNat_ushiftRight, BitVec.toNat_mul, BitVec.toNat_setWidth, BitVec.toNat_udiv, hm, hd, Nat.shiftRight_eq_div_pow, e1, e5, e4, h, e6]

/-- 正是 div_const 发出的 IR 形状：zext 到 i64、乘、右移、截回 i32 -/
theorem udiv10_magic (a : BitVec 32) :
    ((a.zeroExtend 64 * 0xCCCCCCCD#64) >>> 35).truncate 32 = a / 10#32 :=
  udiv10_magic_gen a _ (by decide) _ (by decide)

end Mliruno

/-! ## 审计：每条定理依赖的公理。`bv_decide` 的结论各带一条 `_native.bv_decide` 公理（信任编译后的 LRAT 证书检查器），其余只用标准公理 -/
#print axioms Mliruno.reassoc_add_nsw_unsound
#print axioms Mliruno.reassoc_add_fixed
#print axioms Mliruno.reassoc_add_keep_nuw
#print axioms Mliruno.r483_range_and
#print axioms Mliruno.r803_byte_splat
#print axioms Mliruno.udiv10_magic
