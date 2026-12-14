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
fn operands<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, a: ValueId, b: ValueId) -> Option<((ValueId, ValueId), (ValueId, ValueId))> {
    Some((e.pair(a)?, e.pair(b)?))
}

/// 掩码选择 `m ? a : b`（`m` 全 1 或全 0）：`b ^ ((a ^ b) & m)`
fn pick<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, m: ValueId, a: ValueId, b: ValueId) -> ValueId {
    let d = e.xor(a, b);
    let d = e.and(d, m);
    e.xor(b, d)
}

/// 结果是不是两倍 XLEN 宽
fn is_wide(rw: &Rewriter<'_, '_>, op: OpId, xlen: u32) -> bool {
    wide(rw.ssa().value(rw.ssa().op(op).result(0)).ty(), xlen).is_some()
}

/// 加：低半相加，`sltu` 求进位加进高半
pub(in super::super) fn add<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId) -> bool {
    let xlen = X::BITS;
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, a, b) else { return false };
    let lo = e.add(a0, b0);
    let c = e.sltu(lo, a0);
    let hi = e.add(a1, b1);
    let hi = e.add(hi, c);
    e.replace_pair(op, lo, hi);
    true
}

/// 减：低半相减，`sltu` 求借位从高半减掉
pub(in super::super) fn sub<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId) -> bool {
    let xlen = X::BITS;
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, a, b) else { return false };
    let lo = e.sub(a0, b0);
    let br = e.sltu(a0, b0);
    let hi = e.sub(a1, b1);
    let hi = e.sub(hi, br);
    e.replace_pair(op, lo, hi);
    true
}

/// 乘：低半 `mul`；高半 `mulhu(a0, b0) + a0 * b1 + a1 * b0`
pub(in super::super) fn mul<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId) -> bool {
    let xlen = X::BITS;
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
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
pub(in super::super) fn bitwise<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, k: Bit, a: ValueId, b: ValueId) -> bool {
    let xlen = X::BITS;
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, a, b) else { return false };
    let (lo, hi) = match k {
        Bit::And => (e.and(a0, b0), e.and(a1, b1)),
        Bit::Or => (e.or(a0, b0), e.or(a1, b1)),
        Bit::Xor => (e.xor(a0, b0), e.xor(a1, b1)),
    };
    e.replace_pair(op, lo, hi);
    true
}

/// 移位的种类
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Shift {
    Shl,
    LShr,
    AShr,
}

/// 移位：移位量是常量时直接拼两半，否则见 [`shift_var`]
pub(in super::super) fn shift<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, k: Shift, a: ValueId, amount: ValueId) -> bool {
    let xlen = X::BITS;
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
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
fn shift_const<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, k: Shift, a0: ValueId, a1: ValueId, n: u32) -> (ValueId, ValueId) {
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
pub(in super::super) fn funnel<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, left: bool, a: ValueId, b: ValueId, c: ValueId) -> bool {
    let xlen = X::BITS;
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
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

/// 运行库函数名的类型后缀：RV32 的 `i64` 为 `di`，RV64 的 `i128` 为 `ti`
fn suffix(xlen: u32) -> &'static str {
    if xlen == RV32 { "di" } else { "ti" }
}

/// 调运行库函数 `name`（实参 `args`，结果各部分 `rets`）替换 `op`：结果一个的直接替换，两个的合成一对
fn libcall<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv<X>, name: String, args: &[ValueId], rets: Vec<Class>) -> bool {
    let Some(vals) = call(rw, op, cc, Ok(name), args, usize::MAX, &[rets]) else { return false };
    if vals.len() == 1 {
        Cast::replace(rw, op, &vals);
    } else {
        Cast::replace_many(rw, op, &vals);
    }
    true
}

/// 除法、取余：调 `__{div,udiv,mod,umod}{di,ti}3`
pub(in super::super) fn divide<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv<X>, base: &str, a: ValueId, b: ValueId) -> bool {
    let xlen = X::BITS;
    if !is_wide(rw, op, xlen) {
        return false;
    }
    let name = alloc::format!("__{base}{}3", suffix(xlen));
    libcall(rw, op, cc, name, &[a, b], alloc::vec![Class::X(xlen), Class::X(xlen)])
}

/// 比较（操作数两倍 XLEN 宽）：结果 0 / 1，不合进条件跳转
pub(in super::super) fn icmp<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, predicate: ICmpPredicate, lhs: ValueId, rhs: ValueId) -> bool {
    let xlen = X::BITS;
    if wide(rw.ssa().value(lhs).ty(), xlen).is_none() {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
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

/// 选择（值两倍 XLEN 宽）：两半各按 `-c` 掩码选
pub(in super::super) fn select<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cond: ValueId, t: ValueId, f: ValueId, res: &Type<'_>) -> bool {
    let xlen = X::BITS;
    if wide(res, xlen).is_none() {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(c) = e.get(cond) else { return false };
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, t, f) else { return false };
    let m = e.neg(c);
    let lo = pick(&mut e, m, a0, b0);
    let hi = pick(&mut e, m, a1, b1);
    e.replace_pair(op, lo, hi);
    true
}

/// 扩展到两倍 XLEN 宽：低半是零扩展 / 符号扩展到 XLEN 的值，高半是 0 / 符号位
pub(in super::super) fn extend<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    let xlen = X::BITS;
    if wide(res, xlen).is_none() {
        return false;
    }
    let Some(from) = Class::of_xlen(rw.ssa().value(arg).ty(), xlen).and_then(Class::width) else { return false };
    let mut e = Emit::<X>::new(rw, op);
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

/// 截断（从两倍 XLEN 宽）：取低半，更窄的再截
pub(in super::super) fn truncate<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, arg: ValueId, res: &Type<'_>) -> bool {
    let xlen = X::BITS;
    if wide(rw.ssa().value(arg).ty(), xlen).is_none() {
        return false;
    }
    let Some(to) = Class::of_xlen(res, xlen).and_then(Class::width) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let Some((lo, _)) = e.pair(arg) else { return false };
    let v = if to == 1 { e.andi(lo, 1) } else { e.sext(lo, to) };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 常量（两倍 XLEN 宽）：两半各放进寄存器
pub(in super::super) fn constant<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, res: &Type<'_>) -> bool {
    let xlen = X::BITS;
    if wide(res, xlen).is_none() {
        return false;
    }
    let v = rw.ssa().op(op).result(0);
    let mut e = Emit::<X>::new(rw, op);
    let Some((lo, hi)) = e.pair(v) else { return false };
    e.replace_pair(op, lo, hi);
    true
}


/// 访存地址（基址，两半的偏移）：基址是 `addi rs, imm` 且两半的偏移都放得进 12 位时折进去
fn address<X: RvXlen>(e: &Emit<'_, '_, '_, X>, v: ValueId) -> (ValueId, i64, i64) {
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
struct Load<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Load<X> {
    type Root = llvm::LoadOp;

    fn rewrite(&self, r: &llvm::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if wide(&r.res, X::BITS).is_none() || atomic(r.ordering) {
            return false;
        }
        let mut e = Emit::<X>::new(rw, op);
        let Some(addr) = e.get(r.addr) else { return false };
        let (rs1, o0, o1) = address(&e, addr);
        let (lo, hi) = if X::BITS == RV32 {
            (e.v(&riscv::Lw { rs1, offset: Lo12::Imm(o0), ..Default::default() }), e.v(&riscv::Lw { rs1, offset: Lo12::Imm(o1), ..Default::default() }))
        } else {
            (e.v(&riscv::Ld { rs1, offset: Lo12::Imm(o0), ..Default::default() }), e.v(&riscv::Ld { rs1, offset: Lo12::Imm(o1), ..Default::default() }))
        };
        e.replace_pair(op, lo, hi);
        true
    }
}

/// llvm.store（两倍 XLEN 宽）：两次存
struct Store<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Store<X> {
    type Root = llvm::StoreOp;

    fn rewrite(&self, r: &llvm::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if wide(rw.ssa().value(r.value).ty(), X::BITS).is_none() || atomic(r.ordering) {
            return false;
        }
        let mut e = Emit::<X>::new(rw, op);
        let Some((d0, d1)) = e.pair(r.value) else { return false };
        let Some(addr) = e.get(r.addr) else { return false };
        let (rs1, o0, o1) = address(&e, addr);
        if X::BITS == RV32 {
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
pub(in super::super) fn int_to_fp<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv<X>, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    let xlen = X::BITS;
    if wide(rw.ssa().value(arg).ty(), xlen).is_none() {
        return false;
    }
    let (Some(f), Some(c)) = (float_suffix(res), Class::of_xlen(res, xlen)) else { return false };
    let name = alloc::format!("__float{}{}{f}", if signed { "" } else { "un" }, suffix(xlen));
    libcall(rw, op, cc, name, &[arg], alloc::vec![c])
}

/// llvm.sitofp
struct SIToFP<X> {
    cc: Conv<X>,
}

impl<'a, X: RvXlen> Rule<'a> for SIToFP<X> {
    type Root = llvm::SIToFPOp;

    fn rewrite(&self, r: &llvm::SIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, self.cc, true, r.arg, &r.res)
    }
}

/// llvm.uitofp
struct UIToFP<X> {
    cc: Conv<X>,
}

impl<'a, X: RvXlen> Rule<'a> for UIToFP<X> {
    type Root = llvm::UIToFPOp;

    fn rewrite(&self, r: &llvm::UIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, self.cc, false, r.arg, &r.res)
    }
}

/// 浮点转整数（两倍 XLEN 宽，向零舍入）：`__fix{,uns}{sf,df}{di,ti}`
pub(in super::super) fn fp_to_int<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv<X>, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    let xlen = X::BITS;
    if wide(res, xlen).is_none() {
        return false;
    }
    let Some(f) = float_suffix(rw.ssa().value(arg).ty()) else { return false };
    let name = alloc::format!("__fix{}{f}{}", if signed { "" } else { "uns" }, suffix(xlen));
    libcall(rw, op, cc, name, &[arg], alloc::vec![Class::X(xlen), Class::X(xlen)])
}

/// llvm.fptosi
struct FPToSI<X> {
    cc: Conv<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FPToSI<X> {
    type Root = llvm::FPToSIOp;

    fn rewrite(&self, r: &llvm::FPToSIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, self.cc, true, r.arg, &r.res)
    }
}

/// llvm.fptoui
struct FPToUI<X> {
    cc: Conv<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FPToUI<X> {
    type Root = llvm::FPToUIOp;

    fn rewrite(&self, r: &llvm::FPToUIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, self.cc, false, r.arg, &r.res)
    }
}

/// 登记本文件的规则
pub(super) fn register<X: RvXlen>(t: &mut RuleTable, cc: Conv<X>) {
    t.add(Load::<X> { _x: core::marker::PhantomData }).add(Store::<X> { _x: core::marker::PhantomData });
    t.add(SIToFP { cc }).add(UIToFP { cc }).add(FPToSI { cc }).add(FPToUI { cc });
}
