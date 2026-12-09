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

use alloc::string::String;

use mlircontext::{OpId, Type, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::dialects::riscv::{self, Lo12};

use super::super::Cast;
use super::abi::Conv;
use super::ctrl::call;
use super::emit::{Class, Emit, RV32, fits12, wide};
use crate::{Rewriter, Rule, RuleTable};

/// 两个操作数（都是两倍 XLEN 宽）的（低半，高半）
fn operands(e: &mut Emit<'_, '_, '_>, a: ValueId, b: ValueId) -> Option<((ValueId, ValueId), (ValueId, ValueId))> {
    Some((e.pair(a)?, e.pair(b)?))
}

/// 掩码选择 `m ? a : b`（`m` 全 1 或全 0）：`b ^ ((a ^ b) & m)`
fn pick(e: &mut Emit<'_, '_, '_>, m: ValueId, a: ValueId, b: ValueId) -> ValueId {
    let d = e.xor(a, b);
    let d = e.and(d, m);
    e.xor(b, d)
}

/// 结果是不是两倍 XLEN 宽
fn is_wide(rw: &Rewriter<'_, '_>, op: OpId, xlen: u32) -> bool {
    wide(rw.ssa().value(rw.ssa().op(op).result(0)).ty(), xlen).is_some()
}

/// 加：低半相加，`sltu` 求进位加进高半
pub(in super::super) fn add(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, a: ValueId, b: ValueId) -> bool {
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, a, b) else { return false };
    let lo = e.add(a0, b0);
    let c = e.sltu(lo, a0);
    let hi = e.add(a1, b1);
    let hi = e.add(hi, c);
    e.replace_pair(op, lo, hi);
    true
}

/// llvm.add
struct Add {
    xlen: u32,
}

impl<'a> Rule<'a> for Add {
    type Root = llvm::AddOp;

    fn rewrite(&self, r: &llvm::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        add(rw, op, self.xlen, r.lhs, r.rhs)
    }
}

/// llvm.sub：低半相减，`sltu` 求借位从高半减掉
struct Sub {
    xlen: u32,
}

impl<'a> Rule<'a> for Sub {
    type Root = llvm::SubOp;

    fn rewrite(&self, r: &llvm::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        sub(rw, op, self.xlen, r.lhs, r.rhs)
    }
}

/// 减：低半相减，`sltu` 求借位从高半减掉
pub(in super::super) fn sub(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, a: ValueId, b: ValueId) -> bool {
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, a, b) else { return false };
    let lo = e.sub(a0, b0);
    let br = e.sltu(a0, b0);
    let hi = e.sub(a1, b1);
    let hi = e.sub(hi, br);
    e.replace_pair(op, lo, hi);
    true
}

/// llvm.mul：低半 `mul`；高半 `mulhu(a0, b0) + a0 * b1 + a1 * b0`
struct Mul {
    xlen: u32,
}

impl<'a> Rule<'a> for Mul {
    type Root = llvm::MulOp;

    fn rewrite(&self, r: &llvm::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        mul(rw, op, self.xlen, r.lhs, r.rhs)
    }
}

/// 乘：低半 `mul`；高半 `mulhu(a0, b0) + a0 * b1 + a1 * b0`
pub(in super::super) fn mul(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, a: ValueId, b: ValueId) -> bool {
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, a, b) else { return false };
    let lo = e.mul(a0, b0);
    let h = e.mulhu(a0, b0);
    let x = e.mul(a0, b1);
    let y = e.mul(a1, b0);
    let hi = e.add(h, x);
    let hi = e.add(hi, y);
    e.replace_pair(op, lo, hi);
    true
}

/// 按位运算
#[derive(Clone, Copy)]
pub(in super::super) enum Bit {
    And,
    Or,
    Xor,
}

/// 按位运算：两半各做
pub(in super::super) fn bitwise(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, k: Bit, a: ValueId, b: ValueId) -> bool {
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, a, b) else { return false };
    let (lo, hi) = match k {
        Bit::And => (e.and(a0, b0), e.and(a1, b1)),
        Bit::Or => (e.or(a0, b0), e.or(a1, b1)),
        Bit::Xor => (e.xor(a0, b0), e.xor(a1, b1)),
    };
    e.replace_pair(op, lo, hi);
    true
}

/// llvm.and
struct And {
    xlen: u32,
}

impl<'a> Rule<'a> for And {
    type Root = llvm::AndOp;

    fn rewrite(&self, r: &llvm::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise(rw, op, self.xlen, Bit::And, r.lhs, r.rhs)
    }
}

/// llvm.or
struct Or {
    xlen: u32,
}

impl<'a> Rule<'a> for Or {
    type Root = llvm::OrOp;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise(rw, op, self.xlen, Bit::Or, r.lhs, r.rhs)
    }
}

/// llvm.xor
struct Xor {
    xlen: u32,
}

impl<'a> Rule<'a> for Xor {
    type Root = llvm::XOrOp;

    fn rewrite(&self, r: &llvm::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise(rw, op, self.xlen, Bit::Xor, r.lhs, r.rhs)
    }
}

/// 移位的种类
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Shift {
    Shl,
    LShr,
    AShr,
}

/// 移位：移位量是常量时直接拼两半，否则见 [`shift_var`]
pub(in super::super) fn shift(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, k: Shift, a: ValueId, amount: ValueId) -> bool {
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some((a0, a1)) = e.pair(a) else { return false };
    let x = xlen;
    let (lo, hi) = match e.const_wide(amount) {
        Some(n) if (0..i128::from(2 * x)).contains(&n) => {
            let n = n as u32;
            shift_const(&mut e, k, a0, a1, n)
        }
        // 移位量越界：结果是 poison，取 0
        Some(_) => {
            let z = e.zero();
            (z, z)
        }
        None => {
            let Some((s, _)) = e.pair(amount) else { return false };
            shift_var(&mut e, k, a0, a1, s)
        }
    };
    e.replace_pair(op, lo, hi);
    true
}

/// 常量移位量 `n`（`0 ≤ n < 2·XLEN`）
fn shift_const(e: &mut Emit<'_, '_, '_>, k: Shift, a0: ValueId, a1: ValueId, n: u32) -> (ValueId, ValueId) {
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
            let z = e.zero();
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
            let z = e.zero();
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
fn shift_var(e: &mut Emit<'_, '_, '_>, k: Shift, a0: ValueId, a1: ValueId, s: ValueId) -> (ValueId, ValueId) {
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
pub(in super::super) fn funnel(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, left: bool, a: ValueId, b: ValueId, c: ValueId) -> bool {
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::with_xlen(rw, op, xlen);
    let (Some((a0, a1)), Some((b0, b1))) = (e.pair(a), e.pair(b)) else { return false };
    let w = 2 * xlen;
    let (x, y) = match e.const_wide(c) {
        Some(n) => {
            let n = (n.rem_euclid(i128::from(w))) as u32;
            if n == 0 {
                let p = if left { (a0, a1) } else { (b0, b1) };
                e.replace_pair(op, p.0, p.1);
                return true;
            }
            if left {
                (shift_const(&mut e, Shift::Shl, a0, a1, n), shift_const(&mut e, Shift::LShr, b0, b1, w - n))
            } else {
                (shift_const(&mut e, Shift::Shl, a0, a1, w - n), shift_const(&mut e, Shift::LShr, b0, b1, n))
            }
        }
        None => {
            let Some((c0, _)) = e.pair(c) else { return false };
            let s = e.andi(c0, i64::from(w - 1));
            let t = e.xori(s, i64::from(w - 1));
            if left {
                let x = shift_var(&mut e, Shift::Shl, a0, a1, s);
                let (p0, p1) = shift_const(&mut e, Shift::LShr, b0, b1, 1);
                (x, shift_var(&mut e, Shift::LShr, p0, p1, t))
            } else {
                let (p0, p1) = shift_const(&mut e, Shift::Shl, a0, a1, 1);
                let x = shift_var(&mut e, Shift::Shl, p0, p1, t);
                (x, shift_var(&mut e, Shift::LShr, b0, b1, s))
            }
        }
    };
    let lo = e.or(x.0, y.0);
    let hi = e.or(x.1, y.1);
    e.replace_pair(op, lo, hi);
    true
}

/// llvm.shl
struct Shl {
    xlen: u32,
}

impl<'a> Rule<'a> for Shl {
    type Root = llvm::ShlOp;

    fn rewrite(&self, r: &llvm::ShlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift(rw, op, self.xlen, Shift::Shl, r.lhs, r.rhs)
    }
}

/// llvm.lshr
struct LShr {
    xlen: u32,
}

impl<'a> Rule<'a> for LShr {
    type Root = llvm::LShrOp;

    fn rewrite(&self, r: &llvm::LShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift(rw, op, self.xlen, Shift::LShr, r.lhs, r.rhs)
    }
}

/// llvm.ashr
struct AShr {
    xlen: u32,
}

impl<'a> Rule<'a> for AShr {
    type Root = llvm::AShrOp;

    fn rewrite(&self, r: &llvm::AShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift(rw, op, self.xlen, Shift::AShr, r.lhs, r.rhs)
    }
}

/// 运行库函数名的类型后缀：RV32 的 `i64` 为 `di`，RV64 的 `i128` 为 `ti`
fn suffix(xlen: u32) -> &'static str {
    if xlen == RV32 { "di" } else { "ti" }
}

/// 调运行库函数 `name`（实参 `args`，结果各部分 `rets`）替换 `op`：结果一个的直接替换，两个的合成一对
fn libcall(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv, name: String, args: &[ValueId], rets: Vec<Class>) -> bool {
    let Some(vals) = call(rw, op, cc, Ok(name), args, usize::MAX, &[rets]) else { return false };
    if vals.len() == 1 {
        Cast::replace(rw, op, &vals);
    } else {
        Cast::replace_many(rw, op, &vals);
    }
    true
}

/// 除法、取余：调 `__{div,udiv,mod,umod}{di,ti}3`
pub(in super::super) fn divide(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv, base: &str, a: ValueId, b: ValueId) -> bool {
    let xlen = cc.xlen;
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let name = alloc::format!("__{base}{}3", suffix(xlen));
    libcall(rw, op, cc, name, &[a, b], alloc::vec![Class::X(xlen), Class::X(xlen)])
}

/// llvm.sdiv
struct SDiv {
    cc: Conv,
}

impl<'a> Rule<'a> for SDiv {
    type Root = llvm::SDivOp;

    fn rewrite(&self, r: &llvm::SDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide(rw, op, self.cc, "div", r.lhs, r.rhs)
    }
}

/// llvm.udiv
struct UDiv {
    cc: Conv,
}

impl<'a> Rule<'a> for UDiv {
    type Root = llvm::UDivOp;

    fn rewrite(&self, r: &llvm::UDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide(rw, op, self.cc, "udiv", r.lhs, r.rhs)
    }
}

/// llvm.srem
struct SRem {
    cc: Conv,
}

impl<'a> Rule<'a> for SRem {
    type Root = llvm::SRemOp;

    fn rewrite(&self, r: &llvm::SRemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide(rw, op, self.cc, "mod", r.lhs, r.rhs)
    }
}

/// llvm.urem
struct URem {
    cc: Conv,
}

impl<'a> Rule<'a> for URem {
    type Root = llvm::URemOp;

    fn rewrite(&self, r: &llvm::URemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide(rw, op, self.cc, "umod", r.lhs, r.rhs)
    }
}

/// llvm.icmp（操作数两倍 XLEN 宽）：结果 0 / 1。不合进条件跳转
struct ICmp {
    xlen: u32,
}

impl<'a> Rule<'a> for ICmp {
    type Root = llvm::ICmpOp;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        icmp(rw, op, self.xlen, r.predicate, r.lhs, r.rhs)
    }
}

/// 比较（操作数两倍 XLEN 宽）：结果 0 / 1，不合进条件跳转
pub(in super::super) fn icmp(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, predicate: ICmpPredicate, lhs: ValueId, rhs: ValueId) -> bool {
    if wide(rw.ssa().value(lhs).ty(), xlen).is_none() {
        return false;
    }
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, lhs, rhs) else { return false };
    use ICmpPredicate as P;
    let v = match predicate {
        P::Eq | P::Ne => {
            let x = e.xor(a0, b0);
            let y = e.xor(a1, b1);
            let d = e.or(x, y);
            if predicate == P::Eq { e.seqz(d) } else { e.snez(d) }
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

/// llvm.select（值两倍 XLEN 宽）：两半各按 `-c` 掩码选
struct Select {
    xlen: u32,
}

impl<'a> Rule<'a> for Select {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        select(rw, op, self.xlen, r.condition, r.true_value, r.false_value, &r.res)
    }
}

/// 选择（值两倍 XLEN 宽）：两半各按 `-c` 掩码选
pub(in super::super) fn select(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, cond: ValueId, t: ValueId, f: ValueId, res: &Type<'_>) -> bool {
    if wide(res, xlen).is_none() {
        return false;
    }
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some(c) = e.get(cond) else { return false };
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, t, f) else { return false };
    let m = e.neg(c);
    let lo = pick(&mut e, m, a0, b0);
    let hi = pick(&mut e, m, a1, b1);
    e.replace_pair(op, lo, hi);
    true
}

/// 扩展到两倍 XLEN 宽：低半是零扩展 / 符号扩展到 XLEN 的值，高半是 0 / 符号位
pub(in super::super) fn extend(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    if wide(res, xlen).is_none() {
        return false;
    }
    let Some(from) = Class::of_xlen(rw.ssa().value(arg).ty(), xlen).and_then(Class::width) else { return false };
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some(a) = e.get(arg) else { return false };
    let (lo, hi) = match (from, signed) {
        (1, true) => {
            let m = e.neg(a);
            (m, m)
        }
        (_, true) => (a, e.srai(a, (xlen - 1) as u8)),
        (w, false) => (e.zext(a, w), e.zero()),
    };
    e.replace_pair(op, lo, hi);
    true
}

/// llvm.zext
struct ZExt {
    xlen: u32,
}

impl<'a> Rule<'a> for ZExt {
    type Root = llvm::ZExtOp;

    fn rewrite(&self, r: &llvm::ZExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        extend(rw, op, self.xlen, false, r.arg, &r.res)
    }
}

/// llvm.sext
struct SExt {
    xlen: u32,
}

impl<'a> Rule<'a> for SExt {
    type Root = llvm::SExtOp;

    fn rewrite(&self, r: &llvm::SExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        extend(rw, op, self.xlen, true, r.arg, &r.res)
    }
}

/// llvm.trunc（从两倍 XLEN 宽）：取低半，更窄的再截
struct Trunc {
    xlen: u32,
}

impl<'a> Rule<'a> for Trunc {
    type Root = llvm::TruncOp;

    fn rewrite(&self, r: &llvm::TruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        truncate(rw, op, self.xlen, r.arg, &r.res)
    }
}

/// 截断（从两倍 XLEN 宽）：取低半，更窄的再截
pub(in super::super) fn truncate(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, arg: ValueId, res: &Type<'_>) -> bool {
    if wide(rw.ssa().value(arg).ty(), xlen).is_none() {
        return false;
    }
    let Some(to) = Class::of_xlen(res, xlen).and_then(Class::width) else { return false };
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some((lo, _)) = e.pair(arg) else { return false };
    let v = if to == 1 { e.andi(lo, 1) } else { e.sext(lo, to) };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.ptrtoint（到两倍 XLEN 宽）：高半为 0
struct PtrToInt {
    xlen: u32,
}

impl<'a> Rule<'a> for PtrToInt {
    type Root = llvm::PtrToIntOp;

    fn rewrite(&self, r: &llvm::PtrToIntOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if wide(&r.res, self.xlen).is_none() {
            return false;
        }
        let mut e = Emit::with_xlen(rw, op, self.xlen);
        let Some(a) = e.get(r.arg) else { return false };
        let z = e.zero();
        e.replace_pair(op, a, z);
        true
    }
}

/// llvm.inttoptr（从两倍 XLEN 宽）：取低半
struct IntToPtr {
    xlen: u32,
}

impl<'a> Rule<'a> for IntToPtr {
    type Root = llvm::IntToPtrOp;

    fn rewrite(&self, r: &llvm::IntToPtrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if wide(rw.ssa().value(r.arg).ty(), self.xlen).is_none() {
            return false;
        }
        let mut e = Emit::with_xlen(rw, op, self.xlen);
        let Some((lo, _)) = e.pair(r.arg) else { return false };
        Cast::replace(e.rw, op, &[lo]);
        true
    }
}

/// llvm.mlir.constant（两倍 XLEN 宽）：两半各放进寄存器
struct Constant {
    xlen: u32,
}

impl<'a> Rule<'a> for Constant {
    type Root = llvm::ConstantOp;

    fn rewrite(&self, r: &llvm::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // 浮点字面量（软件浮点换成整数的）归 `soft.rs`
        if matches!(r.value, mlircontext::Attribute::Float { .. }) {
            return false;
        }
        constant(rw, op, self.xlen, &r.res)
    }
}

/// 常量（两倍 XLEN 宽）：两半各放进寄存器
pub(in super::super) fn constant(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, res: &Type<'_>) -> bool {
    if wide(res, xlen).is_none() {
        return false;
    }
    let v = rw.ssa().op(op).result(0);
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some((lo, hi)) = e.pair(v) else { return false };
    e.replace_pair(op, lo, hi);
    true
}

/// 0（`llvm.mlir.zero` / `poison` / `undef`，两倍 XLEN 宽）
fn zero(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, ty: &Type<'_>) -> bool {
    if wide(ty, xlen).is_none() {
        return false;
    }
    let mut e = Emit::with_xlen(rw, op, xlen);
    let z = e.zero();
    e.replace_pair(op, z, z);
    true
}

/// llvm.mlir.zero
struct Zero {
    xlen: u32,
}

impl<'a> Rule<'a> for Zero {
    type Root = llvm::ZeroOp;

    fn rewrite(&self, r: &llvm::ZeroOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero(rw, op, self.xlen, &r.res)
    }
}

/// llvm.mlir.poison
struct Poison {
    xlen: u32,
}

impl<'a> Rule<'a> for Poison {
    type Root = llvm::PoisonOp;

    fn rewrite(&self, r: &llvm::PoisonOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero(rw, op, self.xlen, &r.res)
    }
}

/// llvm.mlir.undef
struct Undef {
    xlen: u32,
}

impl<'a> Rule<'a> for Undef {
    type Root = llvm::UndefOp;

    fn rewrite(&self, r: &llvm::UndefOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero(rw, op, self.xlen, &r.res)
    }
}

/// 访存地址（基址，两半的偏移）：基址是 `addi rs, imm` 且两半的偏移都放得进 12 位时折进去
fn address(e: &Emit<'_, '_, '_>, v: ValueId) -> (ValueId, i64, i64) {
    let step = i64::from(e.xlen() / 8);
    match e.rw.ssa().value(v).defining::<riscv::Addi>() {
        Some(riscv::Addi { rs1, imm: Lo12::Imm(k), rd, .. }) if rd.num.is_none() && fits12(k + step) => (rs1, k, k + step),
        _ => (v, 0, step),
    }
}

fn atomic(o: Option<llvm::AtomicOrdering>) -> bool {
    !matches!(o, None | Some(llvm::AtomicOrdering::NotAtomic))
}

/// llvm.load（两倍 XLEN 宽）：两次取（小端：低半在前）
struct Load {
    xlen: u32,
}

impl<'a> Rule<'a> for Load {
    type Root = llvm::LoadOp;

    fn rewrite(&self, r: &llvm::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if wide(&r.res, self.xlen).is_none() || atomic(r.ordering) {
            return false;
        }
        let mut e = Emit::with_xlen(rw, op, self.xlen);
        let Some(addr) = e.get(r.addr) else { return false };
        let (rs1, o0, o1) = address(&e, addr);
        let (lo, hi) = if self.xlen == RV32 {
            (e.v(&riscv::Lw { rs1, offset: Lo12::Imm(o0), ..Default::default() }), e.v(&riscv::Lw { rs1, offset: Lo12::Imm(o1), ..Default::default() }))
        } else {
            (e.v(&riscv::Ld { rs1, offset: Lo12::Imm(o0), ..Default::default() }), e.v(&riscv::Ld { rs1, offset: Lo12::Imm(o1), ..Default::default() }))
        };
        e.replace_pair(op, lo, hi);
        true
    }
}

/// llvm.store（两倍 XLEN 宽）：两次存
struct Store {
    xlen: u32,
}

impl<'a> Rule<'a> for Store {
    type Root = llvm::StoreOp;

    fn rewrite(&self, r: &llvm::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if wide(rw.ssa().value(r.value).ty(), self.xlen).is_none() || atomic(r.ordering) {
            return false;
        }
        let mut e = Emit::with_xlen(rw, op, self.xlen);
        let Some((d0, d1)) = e.pair(r.value) else { return false };
        let Some(addr) = e.get(r.addr) else { return false };
        let (rs1, o0, o1) = address(&e, addr);
        if self.xlen == RV32 {
            e.op(&riscv::Sw { data: d0, rs1, offset: Lo12::Imm(o0) });
            e.op(&riscv::Sw { data: d1, rs1, offset: Lo12::Imm(o1) });
        } else {
            e.op(&riscv::Sd { data: d0, rs1, offset: Lo12::Imm(o0) });
            e.op(&riscv::Sd { data: d1, rs1, offset: Lo12::Imm(o1) });
        }
        e.rw.erase(op);
        true
    }
}

/// 浮点的运行库后缀：`f32` 为 `sf`，`f64` 为 `df`
fn float_suffix(t: &Type<'_>) -> Option<&'static str> {
    match Class::of_xlen(t, RV32)? {
        Class::F32 => Some("sf"),
        Class::F64 => Some("df"),
        Class::X(_) | Class::H => None,
    }
}

/// 整数（两倍 XLEN 宽）转浮点：`__float{,un}{di,ti}{sf,df}`
pub(in super::super) fn int_to_fp(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    let xlen = cc.xlen;
    if wide(rw.ssa().value(arg).ty(), xlen).is_none() {
        return false;
    }
    let (Some(f), Some(c)) = (float_suffix(res), Class::of_xlen(res, xlen)) else { return false };
    let name = alloc::format!("__float{}{}{f}", if signed { "" } else { "un" }, suffix(xlen));
    libcall(rw, op, cc, name, &[arg], alloc::vec![c])
}

/// llvm.sitofp
struct SIToFP {
    cc: Conv,
}

impl<'a> Rule<'a> for SIToFP {
    type Root = llvm::SIToFPOp;

    fn rewrite(&self, r: &llvm::SIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, self.cc, true, r.arg, &r.res)
    }
}

/// llvm.uitofp
struct UIToFP {
    cc: Conv,
}

impl<'a> Rule<'a> for UIToFP {
    type Root = llvm::UIToFPOp;

    fn rewrite(&self, r: &llvm::UIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, self.cc, false, r.arg, &r.res)
    }
}

/// 浮点转整数（两倍 XLEN 宽，向零舍入）：`__fix{,uns}{sf,df}{di,ti}`
pub(in super::super) fn fp_to_int(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    let xlen = cc.xlen;
    if wide(res, xlen).is_none() {
        return false;
    }
    let Some(f) = float_suffix(rw.ssa().value(arg).ty()) else { return false };
    let name = alloc::format!("__fix{}{f}{}", if signed { "" } else { "uns" }, suffix(xlen));
    libcall(rw, op, cc, name, &[arg], alloc::vec![Class::X(xlen), Class::X(xlen)])
}

/// llvm.fptosi
struct FPToSI {
    cc: Conv,
}

impl<'a> Rule<'a> for FPToSI {
    type Root = llvm::FPToSIOp;

    fn rewrite(&self, r: &llvm::FPToSIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, self.cc, true, r.arg, &r.res)
    }
}

/// llvm.fptoui
struct FPToUI {
    cc: Conv,
}

impl<'a> Rule<'a> for FPToUI {
    type Root = llvm::FPToUIOp;

    fn rewrite(&self, r: &llvm::FPToUIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, self.cc, false, r.arg, &r.res)
    }
}

/// 登记本文件的规则
pub(super) fn register(t: &mut RuleTable, cc: Conv) {
    let xlen = cc.xlen;
    t.add(Add { xlen }).add(Sub { xlen }).add(Mul { xlen }).add(And { xlen }).add(Or { xlen }).add(Xor { xlen });
    t.add(Shl { xlen }).add(LShr { xlen }).add(AShr { xlen });
    t.add(SDiv { cc }).add(UDiv { cc }).add(SRem { cc }).add(URem { cc });
    t.add(ICmp { xlen }).add(Select { xlen }).add(ZExt { xlen }).add(SExt { xlen }).add(Trunc { xlen });
    t.add(PtrToInt { xlen }).add(IntToPtr { xlen }).add(Constant { xlen });
    t.add(Zero { xlen }).add(Poison { xlen }).add(Undef { xlen });
    t.add(Load { xlen }).add(Store { xlen });
    t.add(SIToFP { cc }).add(UIToFP { cc }).add(FPToSI { cc }).add(FPToUI { cc });
}
