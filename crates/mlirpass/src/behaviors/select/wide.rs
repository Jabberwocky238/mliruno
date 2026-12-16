//! `i128` 的选指令：值放在一对 64 位寄存器里（低半、高半），同 LLVM 类型合法化的 `ExpandInteger`。
//!
//! - 加减：低半运算后比较求进位 / 借位（比较 + 置位），加进 / 减出高半；与、或、异或按半做；
//!   乘：低半之积的高 64 位（`mulhu`）加上两个交叉积。
//! - 移位：常量移位量直接拼；变量移位量（只看低半的低 7 位）先按"< 64"拼，再按第 6 位条件选择"≥ 64"的结果。
//! - 比较：相等看两半异或的或；大小看高半，高半相等时看低半（无符号），条件选择。
//! - 扩展、截断、常量、`select`、取数存数按半做；`ctlz` / `cttz` 两半各算再选；`bswap` / `bitreverse` 两半各翻再交换
//!   （目标有翻转指令时）；除法、取余、与浮点互转调 compiler-rt / libgcc（`__divti3` / `__floattidf` …）。
//! - 这里只放拆半的公共辅助；每个 op 的 `i128` 入口（`wide_<名>`）写在它自己的 [`Select`] 旁边（SPEC 12.17.4-1″），
//!   不是 `i128` 时返回 `false`、不改 IR，接着走窄整数 / 浮点的展开。

use alloc::string::String;

use mlircontext::{FloatKind, OpId, Type, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::{HighBits, Isel, IselTarget, Ret, Select, SelectRule, wide_of};
use crate::{Rewriter, RuleTable};

/// 结果是不是 `i128`
pub(super) fn wide_result<'s, 'a: 's, E: Isel<'s, 'a>>(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
    wide_of::<E>(rw.ssa().value(rw.ssa().op(op).result(0)).ty())
}

/// 用一对值替换 `op` 的结果
pub(super) fn done<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, lo: ValueId, hi: ValueId) -> bool {
    e.replace_many(op, &[lo, hi]);
    true
}

/// 发射器 `E` 的条件码（相等，不等，无符号小于）
pub(super) fn cc<'s, 'a, E: Isel<'s, 'a>>(_: &E) -> (u8, u8, u8) {
    (E::EQ, E::NE, E::LO)
}

/// 两个 `i128` 操作数的（低半，高半）
#[allow(clippy::type_complexity)]
pub(super) fn operands<'s, 'a>(e: &mut impl Isel<'s, 'a>, a: ValueId, b: ValueId) -> Option<((ValueId, ValueId), (ValueId, ValueId))> {
    Some((e.pair(a)?, e.pair(b)?))
}

/// 加（`sub` 为减）
pub(super) fn add_sub<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId, sub: bool) -> bool {
    if !wide_result::<E>(e.rw(), op) {
        return false;
    }
    // 高半已知为 0 的一边不加（ryu mul_shift_64 的 `(b0 >> 64) + b2`：原来多一条 `add hi, hi, xzr`）
    let (za, zb) = (hi_zero::<E>(e.rw(), a), hi_zero::<E>(e.rw(), b));
    let Some(((a0, a1), (b0, b1))) = operands(e, a, b) else { return false };
    // 带进位的加减（目标有时）；高半已知为 0 的一边交 `None`
    if let Some((lo, hi)) = e.add_carry((a0, (!za).then_some(a1)), (b0, (!zb).then_some(b1)), sub) {
        return done(e, op, lo, hi);
    }
    let lo_cc = cc(e).2;
    let (lo, hi) = if sub {
        // 借位：a0 < b0（无符号）
        let lo = e.sub(a0, b0);
        let f = e.cmp(a0, b0);
        let borrow = e.setcc(f, lo_cc);
        let hi = e.sub(a1, b1);
        (lo, e.sub(hi, borrow))
    } else {
        // 进位：和 < 加数（无符号）
        let lo = e.add(a0, b0);
        let f = e.cmp(lo, a0);
        let carry = e.setcc(f, lo_cc);
        let hi = match (za, zb) {
            (true, true) => return done(e, op, lo, carry),
            (true, false) => b1,
            (false, true) => a1,
            (false, false) => e.add(a1, b1),
        };
        (lo, e.add(hi, carry))
    };
    done(e, op, lo, hi)
}

/// 两倍寄存器宽的值 `v` 的高半已知为 0：自不宽于 `xlen` 位的整数 `zext` 来、高半为 0 的常量，或它们的 or / xor（两边都是）、
/// and（一边是）——mul128 的 `w as u128 | 1`：原来高半当未知，多一条乘零寄存器的 madd
fn hi_zero<'s, 'a: 's, E: Isel<'s, 'a>>(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
    hi_zero_at::<E>(rw, v, 4)
}

fn hi_zero_at<'s, 'a: 's, E: Isel<'s, 'a>>(rw: &Rewriter<'_, '_>, v: ValueId, depth: u32) -> bool {
    let xlen = E::XLEN;
    let ssa = rw.ssa();
    if depth > 0 {
        if let Some(o) = ssa.value(v).defining::<llvm::OrOp>() {
            return hi_zero_at::<E>(rw, o.lhs, depth - 1) && hi_zero_at::<E>(rw, o.rhs, depth - 1);
        }
        if let Some(o) = ssa.value(v).defining::<llvm::XOrOp>() {
            return hi_zero_at::<E>(rw, o.lhs, depth - 1) && hi_zero_at::<E>(rw, o.rhs, depth - 1);
        }
        if let Some(o) = ssa.value(v).defining::<llvm::AndOp>() {
            return hi_zero_at::<E>(rw, o.lhs, depth - 1) || hi_zero_at::<E>(rw, o.rhs, depth - 1);
        }
    }
    if let Some(z) = ssa.value(v).defining::<llvm::ZExtOp>() {
        return ssa.value(z.arg).ty().int_width().is_some_and(|(w, _)| w <= xlen);
    }
    // 逻辑右移至少 xlen 位：高半是 0（u128 的 `x >> 64`）
    if let Some(sh) = ssa.value(v).defining::<llvm::LShrOp>() {
        return ssa.value(sh.rhs).defining::<llvm::ConstantOp>().is_some_and(|c| match &c.value {
            a @ mlircontext::Attribute::Int { .. } => a.int_at(&mlircontext::Type::int(128)).is_some_and(|k| k.signed() >= 0 && k.unsigned() >= u128::from(xlen) && k.unsigned() < 2 * u128::from(xlen)),
            _ => false,
        });
    }
    ssa.value(v).defining::<llvm::ConstantOp>().is_some_and(|c| match &c.value {
        a @ mlircontext::Attribute::Int { .. } => a.int_at(&mlircontext::Type::int(128)).is_some_and(|k| k.signed() >= 0 && k.unsigned() >> xlen == 0),
        _ => false,
    })
}

/// 两倍寄存器宽的值 `v` 是不宽于 `xlen` 位的整数 `sext` 来的
fn hi_sign<'s, 'a: 's, E: Isel<'s, 'a>>(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
    let xlen = E::XLEN;
    let ssa = rw.ssa();
    ssa.value(v).defining::<llvm::SExtOp>().is_some_and(|s| ssa.value(s.arg).ty().int_width().is_some_and(|(w, _)| w <= xlen))
}

/// 乘：低半之积的高 64 位加上两个交叉积
pub(super) fn mul<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, lhs: ValueId, rhs: ValueId) -> bool {
    if !wide_result::<E>(e.rw(), op) {
        return false;
    }
    // 高半已知为 0 的（`zext` 自不宽于 64 位、高半为 0 的常量）不用算交叉积：u64 × u64 → u128 只要 `mul` + `umulh`
    let (za, zb) = (hi_zero::<E>(e.rw(), lhs), hi_zero::<E>(e.rw(), rhs));
    let (sa, sb) = (hi_sign::<E>(e.rw(), lhs), hi_sign::<E>(e.rw(), rhs));
    let Some(((a0, a1), (b0, b1))) = operands(e, lhs, rhs) else { return false };
    // 两边都是 i64 符号扩展来的：i64 × i64 → i128 是 `mul` + `smulh`（同 LLVM 的 `MULHS`；
    // 否则交叉积要两条乘加、外加高半的进位，见下）。转换前按 llvm op 认，转换后按换出来的高半认
    if (sa || e.sign_of(a1, a0)) && (sb || e.sign_of(b1, b0))
        && let Some(hi) = e.mulhs(a0, b0)
    {
        let lo = e.mul(a0, b0);
        return done(e, op, lo, hi);
    }
    // 规则按 op 次序跑，`zext` 多半已先换成一对值（高半是零寄存器），上面按 llvm op 认不出：再按换出来的高半认
    let z = e.zero();
    let (za, zb) = (za || a1 == z, zb || b1 == z);
    let lo = e.mul(a0, b0);
    let mut hi = e.mulhu(a0, b0);
    if !zb {
        hi = e.mul_add(a0, b1, hi);
    }
    if !za {
        hi = e.mul_add(a1, b0, hi);
    }
    done(e, op, lo, hi)
}

/// 按位运算（`f` 是两半各做的那条指令）
pub(super) fn bitwise<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId, f: impl Fn(&mut E, ValueId, ValueId) -> ValueId) -> bool {
    if !wide_result::<E>(e.rw(), op) {
        return false;
    }
    let Some(((a0, a1), (b0, b1))) = operands(e, a, b) else { return false };
    let lo = f(e, a0, b0);
    // 两边高半都是零寄存器：and / or / xor 的高半还是 0，交出零寄存器（不出 orr x, xzr, xzr）——随后的乘法认得高半为 0
    // （mul128 的 `w as u128 | 1`：or 先于乘法转换，乘法看到的高半原来是一个装 0 的寄存器，多一条乘零的 madd）
    let z = e.zero();
    let hi = if a1 == z && b1 == z { z } else { f(e, a1, b1) };
    done(e, op, lo, hi)
}

/// 移位的种类
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Shift {
    Shl,
    LShr,
    AShr,
}

pub(super) fn shift<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, k: Shift, a: ValueId, amount: ValueId) -> bool {
    if !wide_result::<E>(e.rw(), op) {
        return false;
    }
    let Some((a0, a1)) = e.pair(a) else { return false };
    let (lo, hi) = match e.const_wide(amount) {
        Some(n) => shift_const(e, k, a0, a1, (n as u32) & (2 * E::XLEN - 1)),
        None => {
            let Some((s, _)) = e.pair(amount) else { return false };
            shift_var(e, k, a0, a1, s)
        }
    };
    done(e, op, lo, hi)
}

/// 常量移位量 `n`（0..128）
fn shift_const<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, k: Shift, a0: ValueId, a1: ValueId, n: u32) -> (ValueId, ValueId) {
    if n == 0 {
        return (a0, a1);
    }
    let m = n as u8;
    let (x, xl) = (E::XLEN, E::XLEN as u8);
    match k {
        Shift::Shl if n < x => {
            let lo = e.shl(a0, m);
            let x = e.shl(a1, m);
            let y = e.lshr(a0, xl - m);
            (lo, e.or(x, y))
        }
        Shift::Shl => {
            let z = e.zero();
            let hi = if n == x { a0 } else { e.shl(a0, m - xl) };
            (z, hi)
        }
        Shift::LShr | Shift::AShr if n < x => {
            let x = e.lshr(a0, m);
            let y = e.shl(a1, xl - m);
            let lo = e.or(x, y);
            let hi = if k == Shift::AShr { e.ashr(a1, m) } else { e.lshr(a1, m) };
            (lo, hi)
        }
        Shift::LShr => {
            let lo = if n == x { a1 } else { e.lshr(a1, m - xl) };
            (lo, e.zero())
        }
        Shift::AShr => {
            let lo = if n == x { a1 } else { e.ashr(a1, m - xl) };
            (lo, e.ashr(a1, xl - 1))
        }
    }
}

/// 变量移位量 `s`（看低 7 位；目标的变量移位只看低 6 位）
fn shift_var<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, k: Shift, a0: ValueId, a1: ValueId, s: ValueId) -> (ValueId, ValueId) {
    // 63 - (s mod 64) 即 ~s 的低 6 位：x >> 1 >> (63 - s) 是 x >> (64 - s)，s = 0 时为 0
    let ns = e.not(s);
    let big = e.and_imm(s, u64::from(E::XLEN));
    let z = e.zero();
    match k {
        Shift::Shl => {
            let lo = e.shl_var(a0, s);
            let x = e.shl_var(a1, s);
            let t = e.lshr(a0, 1);
            let y = e.lshr_var(t, ns);
            let hi = e.or(x, y);
            // s ≥ 64：高半是 a0 << (s - 64)（即 `lo`），低半是 0；比较紧挨着条件选择
            let f = e.test(big);
            let hi = e.select(f, E::NE, lo, hi);
            let lo = e.select(f, E::NE, z, lo);
            (lo, hi)
        }
        Shift::LShr | Shift::AShr => {
            let x = e.lshr_var(a0, s);
            let t = e.shl(a1, 1);
            let y = e.shl_var(t, ns);
            let lo = e.or(x, y);
            let hi = if k == Shift::AShr { e.ashr_var(a1, s) } else { e.lshr_var(a1, s) };
            // s ≥ 64：低半是 a1 >> (s - 64)（即 `hi`），高半是 0 或符号
            let fill = if k == Shift::AShr { e.ashr(a1, (E::XLEN - 1) as u8) } else { z };
            let f = e.test(big);
            let lo = e.select(f, E::NE, hi, lo);
            let hi = e.select(f, E::NE, fill, hi);
            (lo, hi)
        }
    }
}

/// 调库函数 `name`，结果是 `rets` 类的值；结果是 `i128` 时为一对
pub(super) fn libcall<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, name: String, args: &[ValueId], rets: &[Ret]) -> bool {
    let Some(vals) = e.libcall(name, args, rets) else { return false };
    if vals.len() == 2 {
        e.replace_many(op, &vals);
    } else {
        e.replace(op, &vals);
    }
    true
}

/// 除法 / 取余：`__{u,}{div,mod}ti3`
pub(super) fn divide<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, base: &str, a: ValueId, b: ValueId) -> bool {
    if !wide_result::<E>(e.rw(), op) {
        return false;
    }
    // 两倍寄存器宽：RV32 的 `i64` 是 `__*di3`，64 位目标的 `i128` 是 `__*ti3`
    let sfx = if E::XLEN == 32 { "di" } else { "ti" };
    libcall(e, op, alloc::format!("__{base}{sfx}3"), &[a, b], &[Ret::X64, Ret::X64])
}

/// `i128` 比较的结果（0 / 1）
pub(super) fn compare<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, p: ICmpPredicate, a: ValueId, b: ValueId) -> Option<ValueId> {
    let ((a0, a1), (b0, b1)) = operands(e, a, b)?;
    let v = match p {
        ICmpPredicate::Eq | ICmpPredicate::Ne => {
            let x = e.xor(a0, b0);
            let y = e.xor(a1, b1);
            let d = e.or(x, y);
            let f = e.test(d);
            e.setcc(f, E::int_cond(p, E::XLEN))
        }
        _ => {
            // 低半总按无符号比
            let unsigned = match p {
                ICmpPredicate::Slt => ICmpPredicate::Ult,
                ICmpPredicate::Sle => ICmpPredicate::Ule,
                ICmpPredicate::Sgt => ICmpPredicate::Ugt,
                ICmpPredicate::Sge => ICmpPredicate::Uge,
                q => q,
            };
            let fl = e.cmp(a0, b0);
            let lo = e.setcc(fl, E::int_cond(unsigned, E::XLEN));
            let fh = e.cmp(a1, b1);
            let hi = e.setcc(fh, E::int_cond(p, E::XLEN));
            e.select(fh, E::EQ, lo, hi)
        }
    };
    Some(v)
}

pub(super) fn halves<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, r: &llvm::SelectOp) -> Option<(ValueId, ValueId)> {
    let c = e.get(r.condition)?;
    let ((t0, t1), (f0, f1)) = operands(e, r.true_value, r.false_value)?;
    let f = e.test(c);
    let lo = e.select(f, E::NE, t0, f0);
    let hi = e.select(f, E::NE, t1, f1);
    Some((lo, hi))
}

/// 扩展到 `i128`（值已按约定符号扩展到 64 位）
pub(super) fn extend<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, signed: bool, arg: ValueId) -> bool {
    if !wide_result::<E>(e.rw(), op) {
        return false;
    }
    let Some(w) = E::width_of(e.rw().ssa().value(arg).ty()) else { return false };
    let Some(x) = e.get(arg) else { return false };
    let (lo, hi) = if signed {
        let lo = match w {
            1 => e.neg(x),
            w if E::HighBits::ANYEXT && w <= 32 => e.sext(x, w),
            _ => x,
        };
        let hi = e.ashr(lo, (E::XLEN - 1) as u8);
        (lo, hi)
    } else {
        (e.zext(x, w), e.zero())
    };
    done(e, op, lo, hi)
}

/// 非原子的
pub(super) fn plain(o: Option<llvm::AtomicOrdering>) -> bool {
    matches!(o, None | Some(llvm::AtomicOrdering::NotAtomic))
}

/// 取数：两次 64 位读（低半在低地址）
impl<'a> Select<'a> for llvm::LoadOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        if !wide_of::<E>(&r.res) || !plain(r.ordering) {
            return false;
        }
        let Some(addr) = e.get(r.addr) else { return false };
        // 高半在一个寄存器宽之后（64 位目标 8 字节，RV32 4 字节）
        let lo = e.load64(addr, 0);
        let hi = e.load64(addr, (E::XLEN / 8) as i32);
        done(e, op, lo, hi)
    }
}

/// 存数：两次 64 位写
impl<'a> Select<'a> for llvm::StoreOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        if !wide_of::<E>(e.rw().ssa().value(r.value).ty()) || !plain(r.ordering) {
            return false;
        }
        let (Some((lo, hi)), Some(addr)) = (e.pair(r.value), e.get(r.addr)) else { return false };
        e.store64(addr, 0, lo);
        e.store64(addr, (E::XLEN / 8) as i32, hi);
        e.rw().erase(op);
        true
    }
}

/// `ctlz` / `cttz`：两半各算，按高半（`ctlz`）/ 低半（`cttz`）是否为零选
pub(super) fn count_zeros<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, x: ValueId, leading: bool) -> bool {
    if !wide_result::<E>(e.rw(), op) {
        return false;
    }
    let Some((a0, a1)) = e.pair(x) else { return false };
    let (first, second) = if leading { (a1, a0) } else { (a0, a1) };
    let n1 = if leading { e.clz(first) } else { e.ctz(first) };
    let n2 = if leading { e.clz(second) } else { e.ctz(second) };
    let n2 = e.add_imm(n2, i64::from(E::XLEN));
    let z = e.zero();
    // 比较紧挨着条件选择（x86 的 `bsr` / `bsf`、减法都改标志）
    let f = e.test(first);
    let eq = cc(e).0;
    let lo = e.select(f, eq, n2, n1);
    done(e, op, lo, z)
}

/// `bswap` / `bitreverse`：两半各自翻转后交换（目标没有翻转指令时不匹配）
pub(super) fn reverse<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, x: ValueId, bytes: bool) -> bool {
    if !wide_result::<E>(e.rw(), op) {
        return false;
    }
    let Some((a0, a1)) = e.pair(x) else { return false };
    let (Some(lo), Some(hi)) = (e.reverse(a1, bytes), e.reverse(a0, bytes)) else { return false };
    done(e, op, lo, hi)
}

/// 浮点类型的库函数后缀与类
pub(super) fn float(t: &Type<'_>) -> Option<(&'static str, Ret)> {
    match t {
        Type::Float(FloatKind::F32) => Some(("sf", Ret::F32)),
        Type::Float(FloatKind::F64) => Some(("df", Ret::F64)),
        _ => None,
    }
}

/// 两倍寄存器宽的整数转浮点：`__float{un,}{ti,di}{sf,df}`（RV32 的 `i64` 是 `di`）
pub(super) fn int_to_fp<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    if !wide_of::<E>(e.rw().ssa().value(arg).ty()) {
        return false;
    }
    let Some((sfx, c)) = float(res) else { return false };
    let un = if signed { "" } else { "un" };
    let p = if E::XLEN == 32 { "di" } else { "ti" };
    libcall(e, op, alloc::format!("__float{un}{p}{sfx}"), &[arg], &[c])
}

/// 浮点转两倍寄存器宽的整数：`__fix{uns,}{sf,df}{ti,di}`
pub(super) fn fp_to_int<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, signed: bool, arg: ValueId) -> bool {
    if !wide_result::<E>(e.rw(), op) {
        return false;
    }
    let Some((sfx, _)) = float(e.rw().ssa().value(arg).ty()) else { return false };
    let uns = if signed { "" } else { "uns" };
    let p = if E::XLEN == 32 { "di" } else { "ti" };
    libcall(e, op, alloc::format!("__fix{uns}{sfx}{p}"), &[arg], &[Ret::X64, Ret::X64])
}

/// 登记目标 `T` 的 `i128` 取数 / 存数（其余 `i128` 运算由各 op 的 [`Select`] 先试本文件的同名函数）
pub(crate) fn register<T: IselTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::LoadOp>::new(target)).add(SelectRule::<T, llvm::StoreOp>::new(target));
}
