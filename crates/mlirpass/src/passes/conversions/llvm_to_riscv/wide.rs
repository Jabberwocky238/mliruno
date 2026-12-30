//! 两倍 XLEN 宽的整数（RV32 的 `i64`、RV64 的 `i128`，见 `emit.rs` 的 [`wide`]）的选指令规则：值放在一对
//! 寄存器里（低半、高半），同 LLVM 类型合法化的 `ExpandInteger`。不是 pass。
//!
//! - 加减：低半运算后 `sltu` 求进位 / 借位，加进高半；与、或、异或按半做；乘：`mul` + `mulhu` 与两个交叉积。
//! - 移位：常量移位量直接拼；变量移位量（只看低半）两种结果都算，按"移位量 < XLEN"的掩码选
//!   （`b ^ ((a ^ b) & m)`），不出分支。
//! - 比较：相等看两半的异或；大小看高半，高半相等时看低半（无符号）。
//! - 扩展、截断、指针互转、常量、取数存数按半做；除法、取余、与浮点互转调 compiler-rt / libgcc 的函数
//!   （RV32 `__divdi3` / `__floatdidf` …，RV64 `__divti3` / `__floattidf` …）。
//! - 整数规则（`int.rs`）遇到这些类型不匹配，同一个根接着试这里的。

use crate::passes::RvXlen;
use mlirformat::dialects::riscv::Xlen;
use alloc::string::String;

use mlircontext::{OpId, Ty, ValueId, Context};
use mlirformat::dialects::llvm::ICmpPredicate;

use crate::passes::conversions::Cast;
use mlirformat::dialects::riscv::RiscvPsabi;
use super::ctrl::call;
use super::emit::{Class, Emit, wide};
use crate::RuleRewriter;

/// 两个操作数（都是两倍 XLEN 宽）的（低半，高半）
fn operands<X: RvXlen>(ctx: &Context, e: &mut Emit<'_, '_, '_, X>, a: ValueId, b: ValueId) -> Option<((ValueId, ValueId), (ValueId, ValueId))> {
    Some((e.pair(ctx, a)?, e.pair(ctx, b)?))
}

/// 掩码选择 `m ? a : b`（`m` 全 1 或全 0）：`b ^ ((a ^ b) & m)`
fn pick<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, m: ValueId, a: ValueId, b: ValueId) -> ValueId {
    let d = e.xor(a, b);
    let d = e.and(d, m);
    e.xor(b, d)
}

/// 结果是不是两倍 XLEN 宽
fn is_wide<X: Xlen>(rw: &RuleRewriter<'_, '_>, op: OpId) -> bool {
    let ctx = rw.ctx();
    wide::<X>(ctx, rw.ssa().value(rw.ssa().op(op).results()[0]).ty()).is_some()
}

/// 加：低半相加，`sltu` 求进位加进高半
pub(in crate::passes::conversions) fn add<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId) -> bool {
    let ctx = rw.ctx();
    if !is_wide::<X>(rw, op) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(ctx, &mut e, a, b) else { return false };
    let lo = e.add(a0, b0);
    let c = e.sltu(lo, a0);
    let hi = e.add(a1, b1);
    let hi = e.add(hi, c);
    e.replace_pair(ctx, op, lo, hi);
    true
}

/// 减：低半相减，`sltu` 求借位从高半减掉
pub(in crate::passes::conversions) fn sub<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId) -> bool {
    let ctx = rw.ctx();
    if !is_wide::<X>(rw, op) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(ctx, &mut e, a, b) else { return false };
    let lo = e.sub(a0, b0);
    let br = e.sltu(a0, b0);
    let hi = e.sub(a1, b1);
    let hi = e.sub(hi, br);
    e.replace_pair(ctx, op, lo, hi);
    true
}

/// 乘：低半 `mul`；高半 `mulhu(a0, b0) + a0 * b1 + a1 * b0`
pub(in crate::passes::conversions) fn mul<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId) -> bool {
    let ctx = rw.ctx();
    if !is_wide::<X>(rw, op) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(ctx, &mut e, a, b) else { return false };
    let lo = e.mul(a0, b0);
    let h = e.mulhu(a0, b0);
    let x = e.mul(a0, b1);
    let y = e.mul(a1, b0);
    let hi = e.add(h, x);
    let hi = e.add(hi, y);
    e.replace_pair(ctx, op, lo, hi);
    true
}

/// 按位运算
#[derive(Clone, Copy)]
pub(in crate::passes::conversions) enum Bit {
    And,
    Or,
    Xor,
}

/// 按位运算：两半各做
pub(in crate::passes::conversions) fn bitwise<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, k: Bit, a: ValueId, b: ValueId) -> bool {
    let ctx = rw.ctx();
    if !is_wide::<X>(rw, op) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(ctx, &mut e, a, b) else { return false };
    let (lo, hi) = match k {
        Bit::And => (e.and(a0, b0), e.and(a1, b1)),
        Bit::Or => (e.or(a0, b0), e.or(a1, b1)),
        Bit::Xor => (e.xor(a0, b0), e.xor(a1, b1)),
    };
    e.replace_pair(ctx, op, lo, hi);
    true
}

/// 移位的种类
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::passes::conversions) enum Shift {
    Shl,
    LShr,
    AShr,
}

/// 移位：移位量是常量时直接拼两半，否则见 [`shift_var`]
pub(in crate::passes::conversions) fn shift<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, k: Shift, a: ValueId, amount: ValueId) -> bool {
    let ctx = rw.ctx();
    let xlen = X::BITS;
    if !is_wide::<X>(rw, op) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some((a0, a1)) = e.pair(ctx, a) else { return false };
    let x = xlen;
    let (lo, hi) = match e.const_wide(ctx, amount) {
        Some(n) if (0..i128::from(2 * x)).contains(&n) => {
            let n = n as u32;
            shift_const(ctx, &mut e, k, a0, a1, n)
        }
        // 移位量越界：结果是 poison，取 0
        Some(_) => {
            let z = e.zero(ctx);
            (z, z)
        }
        None => {
            let Some((s, _)) = e.pair(ctx, amount) else { return false };
            shift_var(&mut e, k, a0, a1, s)
        }
    };
    e.replace_pair(ctx, op, lo, hi);
    true
}

/// 常量移位量 `n`（`0 ≤ n < 2·XLEN`）
fn shift_const<X: RvXlen>(ctx: &Context, e: &mut Emit<'_, '_, '_, X>, k: Shift, a0: ValueId, a1: ValueId, n: u32) -> (ValueId, ValueId) {
    let x = e.xlen();
    if n == 0 {
        return (a0, a1);
    }
    match k {
        Shift::Shl if n < x => {
            let lo = e.slli(a0, n as u8);
            let h = e.slli(a1, n as u8);
            let c = e.srli(a0, (x - n) as u8);
            (lo, e.or(h, c))
        }
        Shift::Shl => {
            let z = e.zero(ctx);
            let hi = if n == x { a0 } else { e.slli(a0, (n - x) as u8) };
            (z, hi)
        }
        Shift::LShr | Shift::AShr if n < x => {
            let l = e.srli(a0, n as u8);
            let c = e.slli(a1, (x - n) as u8);
            let lo = e.or(l, c);
            let hi = if k == Shift::LShr { e.srli(a1, n as u8) } else { e.srai(a1, n as u8) };
            (lo, hi)
        }
        Shift::LShr => {
            let z = e.zero(ctx);
            let lo = if n == x { a1 } else { e.srli(a1, (n - x) as u8) };
            (lo, z)
        }
        Shift::AShr => {
            let lo = if n == x { a1 } else { e.srai(a1, (n - x) as u8) };
            let hi = e.srai(a1, (x - 1) as u8);
            (lo, hi)
        }
    }
}

/// 变量移位量 `s`（低半；只看低 log2(2·XLEN) 位）。寄存器移位指令只看移位量的低 log2(XLEN) 位，于是
/// "移位量 ≥ XLEN"时搬过去的那一半正好是 `sll(a0, s)` / `srl(a1, s)` / `sra(a1, s)`。掩码
/// `m = (s - XLEN) >> (XLEN-1)`（算术移位）在移位量 < XLEN 时全 1
fn shift_var<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, k: Shift, a0: ValueId, a1: ValueId, s: ValueId) -> (ValueId, ValueId) {
    let x = e.xlen();
    let t = e.addi(s, -i64::from(x));
    let m = e.srai(t, (x - 1) as u8);
    // XLEN-1-s（s < XLEN 时）
    let inv = e.xori(s, i64::from(x - 1));
    match k {
        Shift::Shl => {
            let ls = e.sll(a0, s);
            let h = e.sll(a1, s);
            let c = e.srli(a0, 1);
            let c = e.srl(c, inv);
            let hs = e.or(h, c);
            let lo = e.and(ls, m);
            let hi = pick(e, m, hs, ls);
            (lo, hi)
        }
        Shift::LShr | Shift::AShr => {
            let l = e.srl(a0, s);
            let c = e.slli(a1, 1);
            let c = e.sll(c, inv);
            let ls = e.or(l, c);
            let lh = if k == Shift::LShr { e.srl(a1, s) } else { e.sra(a1, s) };
            let lo = pick(e, m, ls, lh);
            let hi = if k == Shift::LShr {
                e.and(lh, m)
            } else {
                let sign = e.srai(a1, (x - 1) as u8);
                pick(e, m, lh, sign)
            };
            (lo, hi)
        }
    }
}

/// 两倍 XLEN 宽的漏斗移位（`left` 为 fshl）：移位量取模 2·XLEN，另一边多移一位再移余下的，免得移 2·XLEN 位
pub(in crate::passes::conversions) fn funnel<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, left: bool, a: ValueId, b: ValueId, c: ValueId) -> bool {
    let ctx = rw.ctx();
    let xlen = X::BITS;
    if !is_wide::<X>(rw, op) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let (Some((a0, a1)), Some((b0, b1))) = (e.pair(ctx, a), e.pair(ctx, b)) else { return false };
    let w = 2 * xlen;
    let (x, y) = match e.const_wide(ctx, c) {
        Some(n) => {
            let n = (n.rem_euclid(i128::from(w))) as u32;
            if n == 0 {
                let p = if left { (a0, a1) } else { (b0, b1) };
                e.replace_pair(ctx, op, p.0, p.1);
                return true;
            }
            if left {
                (shift_const(ctx, &mut e, Shift::Shl, a0, a1, n), shift_const(ctx, &mut e, Shift::LShr, b0, b1, w - n))
            } else {
                (shift_const(ctx, &mut e, Shift::Shl, a0, a1, w - n), shift_const(ctx, &mut e, Shift::LShr, b0, b1, n))
            }
        }
        None => {
            let Some((c0, _)) = e.pair(ctx, c) else { return false };
            let s = e.andi(c0, i64::from(w - 1));
            let t = e.xori(s, i64::from(w - 1));
            if left {
                let x = shift_var(&mut e, Shift::Shl, a0, a1, s);
                let (p0, p1) = shift_const(ctx, &mut e, Shift::LShr, b0, b1, 1);
                (x, shift_var(&mut e, Shift::LShr, p0, p1, t))
            } else {
                let (p0, p1) = shift_const(ctx, &mut e, Shift::Shl, a0, a1, 1);
                let x = shift_var(&mut e, Shift::Shl, p0, p1, t);
                (x, shift_var(&mut e, Shift::LShr, b0, b1, s))
            }
        }
    };
    let lo = e.or(x.0, y.0);
    let hi = e.or(x.1, y.1);
    e.replace_pair(ctx, op, lo, hi);
    true
}

/// 调运行库函数 `name`（实参 `args`，结果各部分 `rets`）替换 `op`：结果一个的直接替换，两个的合成一对
pub(super) fn libcall<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, cc: RiscvPsabi<X>, name: String, args: &[ValueId], rets: Vec<Class>) -> bool {
    let Some(vals) = call(rw, op, cc, Ok(name), args, usize::MAX, &[rets]) else { return false };
    if vals.len() == 1 {
        Cast::replace(rw, op, &vals);
    } else {
        Cast::replace_many(rw, op, &vals);
    }
    true
}

/// 除法、取余：调 `__{div,udiv,mod,umod}{di,ti}3`
pub(in crate::passes::conversions) fn divide<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, cc: RiscvPsabi<X>, base: &str, a: ValueId, b: ValueId) -> bool {
    let xlen = X::BITS;
    if !is_wide::<X>(rw, op) {
        return false;
    }
    let name = alloc::format!("__{base}{}3", X::PAIR_SUFFIX);
    libcall(rw, op, cc, name, &[a, b], alloc::vec![Class::X(xlen), Class::X(xlen)])
}

/// 比较（操作数两倍 XLEN 宽）：结果 0 / 1，不合进条件跳转
pub(in crate::passes::conversions) fn icmp<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, predicate: ICmpPredicate, lhs: ValueId, rhs: ValueId) -> bool {
    let ctx = rw.ctx();
    if wide::<X>(ctx, rw.ssa().value(lhs).ty()).is_none() {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(ctx, &mut e, lhs, rhs) else { return false };
    use ICmpPredicate as P;
    let v = match predicate {
        P::Eq | P::Ne => {
            let x = e.xor(a0, b0);
            let y = e.xor(a1, b1);
            let d = e.or(x, y);
            if predicate == P::Eq { e.seqz(d) } else { e.snez(ctx, d) }
        }
        p => {
            // a < b（或对调后）：高半相等时看低半（无符号），否则看高半
            let signed = matches!(p, P::Slt | P::Sle | P::Sgt | P::Sge);
            let swap = matches!(p, P::Sgt | P::Sle | P::Ugt | P::Ule);
            let ((a0, a1), (b0, b1)) = if swap { ((b0, b1), (a0, a1)) } else { ((a0, a1), (b0, b1)) };
            let hl = if signed { e.slt(a1, b1) } else { e.sltu(a1, b1) };
            let ll = e.sltu(a0, b0);
            let x = e.xor(a1, b1);
            let eq = e.seqz(x);
            // eq 为 0 / 1：`hl ^ ((ll ^ hl) & eq)`
            let lt = pick(&mut e, eq, ll, hl);
            // sle = !(b < a)、sge = !(a < b)
            if matches!(p, P::Sle | P::Sge | P::Ule | P::Uge) { e.xori(lt, 1) } else { lt }
        }
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 选择（值两倍 XLEN 宽）：两半各按 `-c` 掩码选
pub(in crate::passes::conversions) fn select<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, cond: ValueId, t: ValueId, f: ValueId, res: Ty) -> bool {
    let ctx = rw.ctx();
    if wide::<X>(ctx, res).is_none() {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(c) = e.get(ctx, cond) else { return false };
    let Some(((a0, a1), (b0, b1))) = operands(ctx, &mut e, t, f) else { return false };
    let m = e.neg(ctx, c);
    let lo = pick(&mut e, m, a0, b0);
    let hi = pick(&mut e, m, a1, b1);
    e.replace_pair(ctx, op, lo, hi);
    true
}

/// 扩展到两倍 XLEN 宽：低半是零扩展 / 符号扩展到 XLEN 的值，高半是 0 / 符号位
pub(in crate::passes::conversions) fn extend<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: Ty) -> bool {
    let ctx = rw.ctx();
    let xlen = X::BITS;
    if wide::<X>(ctx, res).is_none() {
        return false;
    }
    let Some(from) = Class::of_xlen::<X>(ctx, rw.ssa().value(arg).ty()).and_then(Class::width) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let Some(a) = e.get(ctx, arg) else { return false };
    let (lo, hi) = match (from, signed) {
        (1, true) => {
            let m = e.neg(ctx, a);
            (m, m)
        }
        (_, true) => (a, e.srai(a, (xlen - 1) as u8)),
        (w, false) => (e.zext(a, w), e.zero(ctx)),
    };
    e.replace_pair(ctx, op, lo, hi);
    true
}

/// 截断（从两倍 XLEN 宽）：取低半，更窄的再截
pub(in crate::passes::conversions) fn truncate<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, arg: ValueId, res: Ty) -> bool {
    let ctx = rw.ctx();
    if wide::<X>(ctx, rw.ssa().value(arg).ty()).is_none() {
        return false;
    }
    let Some(to) = Class::of_xlen::<X>(ctx, res).and_then(Class::width) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let Some((lo, _)) = e.pair(ctx, arg) else { return false };
    let v = if to == 1 { e.andi(lo, 1) } else { e.sext(lo, to) };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 常量（两倍 XLEN 宽）：两半各放进寄存器
pub(in crate::passes::conversions) fn constant<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, res: Ty) -> bool {
    let ctx = rw.ctx();
    if wide::<X>(ctx, res).is_none() {
        return false;
    }
    let v = rw.ssa().op(op).results()[0];
    let mut e = Emit::<X>::new(rw, op);
    let Some((lo, hi)) = e.pair(ctx, v) else { return false };
    e.replace_pair(ctx, op, lo, hi);
    true
}


/// 浮点的运行库后缀：`f32` 为 `sf`，`f64` 为 `df`
fn float_suffix(ctx: &Context, t: Ty) -> Option<&'static str> {
    match Class::of_xlen::<mlirformat::dialects::riscv::Rv32>(ctx, t)? {
        Class::F32 => Some("sf"),
        Class::F64 => Some("df"),
        Class::X(_) | Class::H => None,
    }
}

/// 整数（两倍 XLEN 宽）转浮点：`__float{,un}{di,ti}{sf,df}`
pub(in crate::passes::conversions) fn int_to_fp<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, cc: RiscvPsabi<X>, signed: bool, arg: ValueId, res: Ty) -> bool {
    let ctx = rw.ctx();
    if wide::<X>(ctx, rw.ssa().value(arg).ty()).is_none() {
        return false;
    }
    let (Some(f), Some(c)) = (float_suffix(ctx, res), Class::of_xlen::<X>(ctx, res)) else { return false };
    let name = alloc::format!("__float{}{}{f}", if signed { "" } else { "un" }, X::PAIR_SUFFIX);
    libcall(rw, op, cc, name, &[arg], alloc::vec![c])
}

/// 浮点转整数（两倍 XLEN 宽，向零舍入）：`__fix{,uns}{sf,df}{di,ti}`
pub(in crate::passes::conversions) fn fp_to_int<X: RvXlen>(rw: &mut RuleRewriter<'_, '_>, op: OpId, cc: RiscvPsabi<X>, signed: bool, arg: ValueId, res: Ty) -> bool {
    let ctx = rw.ctx();
    let xlen = X::BITS;
    if wide::<X>(ctx, res).is_none() {
        return false;
    }
    let Some(f) = float_suffix(ctx, rw.ssa().value(arg).ty()) else { return false };
    let name = alloc::format!("__fix{}{f}{}", if signed { "" } else { "uns" }, X::PAIR_SUFFIX);
    libcall(rw, op, cc, name, &[arg], alloc::vec![Class::X(xlen), Class::X(xlen)])
}

