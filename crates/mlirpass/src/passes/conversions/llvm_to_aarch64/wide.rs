//! `i128` 的选指令规则：值放在一对 `x` 寄存器里（低半、高半），同 LLVM 类型合法化的 `ExpandInteger`。不是 pass。
//!
//! - 加减：低半运算后比较求进位 / 借位（`cmp` + `cset`），加进 / 减出高半；与、或、异或按半做；
//!   乘：`mul` + `umulh` 与两个交叉积（`madd`）。
//! - 移位：常量移位量直接拼；变量移位量（只看低半的低 7 位）先按"< 64"拼，再按第 6 位用 `csel` 选"≥ 64"的结果。
//! - 比较：相等看两半异或的或；大小看高半，高半相等时看低半（无符号），`csel` 选。
//! - 扩展、截断、常量、`select`、取数存数按半做；`ctlz` / `cttz` 两半各算再选；`bswap` / `bitreverse` 两半各翻再交换；除法、取余、与浮点互转调
//!   compiler-rt / libgcc（`__divti3` / `__floattidf` …）。
//! - 整数规则（`int.rs`）遇到 `i128` 不匹配，同一个根接着试这里的。

use alloc::string::String;

use mlircontext::{FloatKind, OpId, Type, ValueId};
use mlirformat::dialects::aarch64::{self, Cond, GprX};
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::super::Cast;
use super::ctrl::{Conv, emit_call};
use super::emit::{Class, Emit, XV, is_wide};
use super::int::int_cond;
use crate::{Rewriter, Rule, RuleTable};

/// 条件码
const EQ: u8 = 0;
const NE: u8 = 1;
const LO: u8 = 3;

/// `cond` 成立取 `a`，否则 `b`
fn csel(e: &mut Emit<'_, '_, '_>, a: ValueId, b: ValueId, flags: ValueId, cond: u8) -> ValueId {
    e.v(&aarch64::Csel { rn: a, rm: b, flags, rd: XV, cond: Cond(cond), ..Default::default() })
}

/// 结果是不是 `i128`
fn wide_result(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
    is_wide(rw.ssa().value(rw.ssa().op(op).result(0)).ty())
}

/// 两个 `i128` 操作数的（低半，高半）
fn operands(e: &mut Emit<'_, '_, '_>, a: ValueId, b: ValueId) -> Option<((ValueId, ValueId), (ValueId, ValueId))> {
    Some((e.pair(a)?, e.pair(b)?))
}

/// 用一对值替换 `op` 的结果
fn done(rw: &mut Rewriter<'_, '_>, op: OpId, lo: ValueId, hi: ValueId) -> bool {
    Cast::replace_many(rw, op, &[lo, hi]);
    true
}

/// 加（`sub` 为减）
fn add_sub(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId, sub: bool) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, a, b) else { return false };
    let (lo, hi) = if sub {
        // 借位：a0 < b0（无符号）
        let lo = e.sub(a0, b0);
        let f = e.cmp(a0, b0);
        let borrow = e.cset(f, LO);
        let hi = e.sub(a1, b1);
        (lo, e.sub(hi, borrow))
    } else {
        // 进位：和 < 加数（无符号）
        let lo = e.add(a0, b0);
        let f = e.cmp(lo, a0);
        let carry = e.cset(f, LO);
        let hi = e.add(a1, b1);
        (lo, e.add(hi, carry))
    };
    done(e.rw, op, lo, hi)
}

struct Add;

impl<'a> Rule<'a> for Add {
    type Root = llvm::AddOp;

    fn rewrite(&self, r: &llvm::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        add_sub(rw, op, r.lhs, r.rhs, false)
    }
}

struct Sub;

impl<'a> Rule<'a> for Sub {
    type Root = llvm::SubOp;

    fn rewrite(&self, r: &llvm::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        add_sub(rw, op, r.lhs, r.rhs, true)
    }
}

struct Mul;

impl<'a> Rule<'a> for Mul {
    type Root = llvm::MulOp;

    fn rewrite(&self, r: &llvm::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !wide_result(rw, op) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some(((a0, a1), (b0, b1))) = operands(&mut e, r.lhs, r.rhs) else { return false };
        let lo = e.mul(a0, b0);
        let h = e.v(&aarch64::Umulh { rn: a0, rm: b0, rd: GprX::default(), ..Default::default() });
        let h = e.v(&aarch64::Madd { rn: a0, rm: b1, ra: h, rd: XV, ..Default::default() });
        let hi = e.v(&aarch64::Madd { rn: a1, rm: b0, ra: h, rd: XV, ..Default::default() });
        done(e.rw, op, lo, hi)
    }
}

/// 按位运算
#[derive(Clone, Copy)]
enum Bit {
    And,
    Or,
    Xor,
}

fn bitwise(rw: &mut Rewriter<'_, '_>, op: OpId, k: Bit, a: ValueId, b: ValueId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, a, b) else { return false };
    let f = |e: &mut Emit<'_, '_, '_>, x, y| match k {
        Bit::And => e.and(x, y),
        Bit::Or => e.or(x, y),
        Bit::Xor => e.xor(x, y),
    };
    let lo = f(&mut e, a0, b0);
    let hi = f(&mut e, a1, b1);
    done(e.rw, op, lo, hi)
}

struct And;

impl<'a> Rule<'a> for And {
    type Root = llvm::AndOp;

    fn rewrite(&self, r: &llvm::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise(rw, op, Bit::And, r.lhs, r.rhs)
    }
}

struct Or;

impl<'a> Rule<'a> for Or {
    type Root = llvm::OrOp;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise(rw, op, Bit::Or, r.lhs, r.rhs)
    }
}

struct Xor;

impl<'a> Rule<'a> for Xor {
    type Root = llvm::XOrOp;

    fn rewrite(&self, r: &llvm::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise(rw, op, Bit::Xor, r.lhs, r.rhs)
    }
}

/// 移位的种类
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shift {
    Shl,
    LShr,
    AShr,
}

fn shift(rw: &mut Rewriter<'_, '_>, op: OpId, k: Shift, a: ValueId, amount: ValueId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some((a0, a1)) = e.pair(a) else { return false };
    let (lo, hi) = match e.const_wide(amount) {
        Some(n) => shift_const(&mut e, k, a0, a1, (n & 127) as u32),
        None => {
            let Some((s, _)) = e.pair(amount) else { return false };
            shift_var(&mut e, k, a0, a1, s)
        }
    };
    done(e.rw, op, lo, hi)
}

/// 常量移位量 `n`（0..128）
fn shift_const(e: &mut Emit<'_, '_, '_>, k: Shift, a0: ValueId, a1: ValueId, n: u32) -> (ValueId, ValueId) {
    if n == 0 {
        return (a0, a1);
    }
    let m = n as u8;
    match k {
        Shift::Shl if n < 64 => {
            let lo = e.lsl(a0, m);
            let x = e.lsl(a1, m);
            let y = e.lsr(a0, 64 - m);
            (lo, e.or(x, y))
        }
        Shift::Shl => {
            let z = e.zero();
            let hi = if n == 64 { a0 } else { e.lsl(a0, m - 64) };
            (z, hi)
        }
        Shift::LShr | Shift::AShr if n < 64 => {
            let x = e.lsr(a0, m);
            let y = e.lsl(a1, 64 - m);
            let lo = e.or(x, y);
            let hi = if k == Shift::AShr { e.asr(a1, m) } else { e.lsr(a1, m) };
            (lo, hi)
        }
        Shift::LShr => {
            let lo = if n == 64 { a1 } else { e.lsr(a1, m - 64) };
            (lo, e.zero())
        }
        Shift::AShr => {
            let lo = if n == 64 { a1 } else { e.asr(a1, m - 64) };
            (lo, e.asr(a1, 63))
        }
    }
}

/// 变量移位量 `s`（看低 7 位；`lslv` 等只看低 6 位）
fn shift_var(e: &mut Emit<'_, '_, '_>, k: Shift, a0: ValueId, a1: ValueId, s: ValueId) -> (ValueId, ValueId) {
    let ones = e.li(-1);
    // 63 - (s mod 64) 即 ~s 的低 6 位：x >> 1 >> (63 - s) 是 x >> (64 - s)，s = 0 时为 0
    let ns = e.xor(s, ones);
    let big = e.and_imm(s, 64);
    let z = e.zero();
    let f = e.cmp(big, z);
    let shl = |e: &mut Emit<'_, '_, '_>, x, y| e.v(&aarch64::Lslv { rn: x, rm: y, rd: XV, ..Default::default() });
    let lsr = |e: &mut Emit<'_, '_, '_>, x, y| e.v(&aarch64::Lsrv { rn: x, rm: y, rd: XV, ..Default::default() });
    let asr = |e: &mut Emit<'_, '_, '_>, x, y| e.v(&aarch64::Asrv { rn: x, rm: y, rd: XV, ..Default::default() });
    match k {
        Shift::Shl => {
            let lo = shl(e, a0, s);
            let x = shl(e, a1, s);
            let t = e.lsr(a0, 1);
            let y = lsr(e, t, ns);
            let hi = e.or(x, y);
            // s ≥ 64：高半是 a0 << (s - 64)（即 `lo`），低半是 0
            let hi = csel(e, lo, hi, f, NE);
            let lo = csel(e, z, lo, f, NE);
            (lo, hi)
        }
        Shift::LShr | Shift::AShr => {
            let x = lsr(e, a0, s);
            let t = e.lsl(a1, 1);
            let y = shl(e, t, ns);
            let lo = e.or(x, y);
            let hi = if k == Shift::AShr { asr(e, a1, s) } else { lsr(e, a1, s) };
            // s ≥ 64：低半是 a1 >> (s - 64)（即 `hi`），高半是 0 或符号
            let fill = if k == Shift::AShr { e.asr(a1, 63) } else { z };
            let lo = csel(e, hi, lo, f, NE);
            let hi = csel(e, fill, hi, f, NE);
            (lo, hi)
        }
    }
}

struct Shl;

impl<'a> Rule<'a> for Shl {
    type Root = llvm::ShlOp;

    fn rewrite(&self, r: &llvm::ShlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift(rw, op, Shift::Shl, r.lhs, r.rhs)
    }
}

struct LShr;

impl<'a> Rule<'a> for LShr {
    type Root = llvm::LShrOp;

    fn rewrite(&self, r: &llvm::LShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift(rw, op, Shift::LShr, r.lhs, r.rhs)
    }
}

struct AShr;

impl<'a> Rule<'a> for AShr {
    type Root = llvm::AShrOp;

    fn rewrite(&self, r: &llvm::AShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift(rw, op, Shift::AShr, r.lhs, r.rhs)
    }
}

/// 调库函数 `name`，结果是 `rets` 类的值；结果是 `i128` 时为一对
fn libcall(rw: &mut Rewriter<'_, '_>, op: OpId, name: String, args: &[ValueId], rets: &[Class]) -> bool {
    let mut e = Emit::new(rw, op);
    let Some(vals) = emit_call(&mut e, Ok(name), args, &Conv::default(), rets) else { return false };
    if vals.len() == 2 {
        Cast::replace_many(e.rw, op, &vals);
    } else {
        Cast::replace(e.rw, op, &vals);
    }
    true
}

/// 除法 / 取余：`__{u,}{div,mod}ti3`
fn divide(rw: &mut Rewriter<'_, '_>, op: OpId, base: &str, a: ValueId, b: ValueId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    libcall(rw, op, alloc::format!("__{base}ti3"), &[a, b], &[Class::X(64), Class::X(64)])
}

struct SDiv;

impl<'a> Rule<'a> for SDiv {
    type Root = llvm::SDivOp;

    fn rewrite(&self, r: &llvm::SDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide(rw, op, "div", r.lhs, r.rhs)
    }
}

struct UDiv;

impl<'a> Rule<'a> for UDiv {
    type Root = llvm::UDivOp;

    fn rewrite(&self, r: &llvm::UDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide(rw, op, "udiv", r.lhs, r.rhs)
    }
}

struct SRem;

impl<'a> Rule<'a> for SRem {
    type Root = llvm::SRemOp;

    fn rewrite(&self, r: &llvm::SRemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide(rw, op, "mod", r.lhs, r.rhs)
    }
}

struct URem;

impl<'a> Rule<'a> for URem {
    type Root = llvm::URemOp;

    fn rewrite(&self, r: &llvm::URemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide(rw, op, "umod", r.lhs, r.rhs)
    }
}

/// `i128` 比较的结果（0 / 1）
fn compare(e: &mut Emit<'_, '_, '_>, p: ICmpPredicate, a: ValueId, b: ValueId) -> Option<ValueId> {
    let ((a0, a1), (b0, b1)) = operands(e, a, b)?;
    let v = match p {
        ICmpPredicate::Eq | ICmpPredicate::Ne => {
            let x = e.xor(a0, b0);
            let y = e.xor(a1, b1);
            let d = e.or(x, y);
            let z = e.zero();
            let f = e.cmp(d, z);
            e.cset(f, int_cond(p, 64))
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
            let lo = e.cset(fl, int_cond(unsigned, 64));
            let fh = e.cmp(a1, b1);
            let hi = e.cset(fh, int_cond(p, 64));
            csel(e, lo, hi, fh, EQ)
        }
    };
    Some(v)
}

struct ICmp;

impl<'a> Rule<'a> for ICmp {
    type Root = llvm::ICmpOp;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !is_wide(rw.ssa().value(r.lhs).ty()) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some(v) = compare(&mut e, r.predicate, r.lhs, r.rhs) else { return false };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

struct Select;

impl<'a> Rule<'a> for Select {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !is_wide(&r.res) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some(c) = e.get(r.condition) else { return false };
        let Some(((t0, t1), (f0, f1))) = operands(&mut e, r.true_value, r.false_value) else { return false };
        let f = e.cmp_imm(c, 0);
        let lo = csel(&mut e, t0, f0, f, NE);
        let hi = csel(&mut e, t1, f1, f, NE);
        done(e.rw, op, lo, hi)
    }
}

/// 扩展到 `i128`（值已按约定符号扩展到 64 位）
fn extend(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let Some(w) = Class::of(rw.ssa().value(arg).ty()).and_then(Class::width) else { return false };
    let mut e = Emit::new(rw, op);
    let Some(x) = e.get(arg) else { return false };
    let (lo, hi) = if signed {
        let lo = if w == 1 { e.neg(x) } else { x };
        let hi = e.asr(lo, 63);
        (lo, hi)
    } else {
        (e.zext(x, w), e.zero())
    };
    done(e.rw, op, lo, hi)
}

struct ZExt;

impl<'a> Rule<'a> for ZExt {
    type Root = llvm::ZExtOp;

    fn rewrite(&self, r: &llvm::ZExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        extend(rw, op, false, r.arg)
    }
}

struct SExt;

impl<'a> Rule<'a> for SExt {
    type Root = llvm::SExtOp;

    fn rewrite(&self, r: &llvm::SExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        extend(rw, op, true, r.arg)
    }
}

/// 从 `i128` 截断：取低半，按约定扩展
struct Trunc;

impl<'a> Rule<'a> for Trunc {
    type Root = llvm::TruncOp;

    fn rewrite(&self, r: &llvm::TruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = Class::of(&r.res).and_then(Class::width) else { return false };
        let mut e = Emit::new(rw, op);
        let Some((lo, _)) = e.pair(r.arg) else { return false };
        let v = match w {
            1 => e.and_imm(lo, 1),
            64 => lo,
            _ => e.sext(lo, w),
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 常量：拆成两半放进寄存器
struct Constant;

impl<'a> Rule<'a> for Constant {
    type Root = llvm::ConstantOp;

    fn rewrite(&self, _: &llvm::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !wide_result(rw, op) {
            return false;
        }
        let v = rw.ssa().op(op).result(0);
        let mut e = Emit::new(rw, op);
        let Some((lo, hi)) = e.pair(v) else { return false };
        done(e.rw, op, lo, hi)
    }
}

/// `poison` / `undef` / `zero`：两半都是零寄存器
fn zero(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let z = e.zero();
    done(e.rw, op, z, z)
}

struct Zero;

impl<'a> Rule<'a> for Zero {
    type Root = llvm::ZeroOp;

    fn rewrite(&self, _: &llvm::ZeroOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero(rw, op)
    }
}

struct Poison;

impl<'a> Rule<'a> for Poison {
    type Root = llvm::PoisonOp;

    fn rewrite(&self, _: &llvm::PoisonOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero(rw, op)
    }
}

struct Undef;

impl<'a> Rule<'a> for Undef {
    type Root = llvm::UndefOp;

    fn rewrite(&self, _: &llvm::UndefOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero(rw, op)
    }
}

/// 非原子的
fn plain(o: Option<llvm::AtomicOrdering>) -> bool {
    matches!(o, None | Some(llvm::AtomicOrdering::NotAtomic))
}

/// 取数：两个 `ldr x`（低半在低地址）
struct Load;

impl<'a> Rule<'a> for Load {
    type Root = llvm::LoadOp;

    fn rewrite(&self, r: &llvm::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !is_wide(&r.res) || !plain(r.ordering) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some(addr) = e.get(r.addr) else { return false };
        let rt = aarch64::DataReg::Gpr(XV);
        let lo = e.v(&aarch64::Ldr { rt, rn: addr, offset: aarch64::Lo12::Imm(0), unscaled: false });
        let hi = e.v(&aarch64::Ldr { rt, rn: addr, offset: aarch64::Lo12::Imm(8), unscaled: false });
        done(e.rw, op, lo, hi)
    }
}

/// 存数：两个 `str x`
struct Store;

impl<'a> Rule<'a> for Store {
    type Root = llvm::StoreOp;

    fn rewrite(&self, r: &llvm::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !is_wide(rw.ssa().value(r.value).ty()) || !plain(r.ordering) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let (Some((lo, hi)), Some(addr)) = (e.pair(r.value), e.get(r.addr)) else { return false };
        let kind = aarch64::DataKind::X;
        e.op(&aarch64::Str { data: lo, kind, rn: addr, offset: aarch64::Lo12::Imm(0), unscaled: false });
        e.op(&aarch64::Str { data: hi, kind, rn: addr, offset: aarch64::Lo12::Imm(8), unscaled: false });
        e.rw.erase(op);
        true
    }
}

/// `ctlz` / `cttz`：两半各算，按高半（`ctlz`）/ 低半（`cttz`）是否为零选
fn count_zeros(rw: &mut Rewriter<'_, '_>, op: OpId, x: ValueId, leading: bool) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some((a0, a1)) = e.pair(x) else { return false };
    let count = |e: &mut Emit<'_, '_, '_>, v| {
        let v = if leading { v } else { e.v(&aarch64::Rbit { rn: v, rd: XV, ..Default::default() }) };
        e.v(&aarch64::Clz { rn: v, rd: XV, ..Default::default() })
    };
    let (first, second) = if leading { (a1, a0) } else { (a0, a1) };
    let n1 = count(&mut e, first);
    let n2 = count(&mut e, second);
    let n2 = e.add_imm(n2, 64);
    let z = e.zero();
    let f = e.cmp(first, z);
    let lo = csel(&mut e, n2, n1, f, EQ);
    done(e.rw, op, lo, z)
}

struct Ctlz;

impl<'a> Rule<'a> for Ctlz {
    type Root = llvm::CountLeadingZerosOp;

    fn rewrite(&self, r: &llvm::CountLeadingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        count_zeros(rw, op, r.in_, true)
    }
}

struct Cttz;

impl<'a> Rule<'a> for Cttz {
    type Root = llvm::CountTrailingZerosOp;

    fn rewrite(&self, r: &llvm::CountTrailingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        count_zeros(rw, op, r.in_, false)
    }
}

/// `bswap` / `bitreverse`：两半各自翻转（`rev` / `rbit`）后交换
fn reverse(rw: &mut Rewriter<'_, '_>, op: OpId, x: ValueId, bytes: bool) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some((a0, a1)) = e.pair(x) else { return false };
    let flip = |e: &mut Emit<'_, '_, '_>, v| {
        if bytes {
            e.v(&aarch64::Rev { rn: v, rd: XV, ..Default::default() })
        } else {
            e.v(&aarch64::Rbit { rn: v, rd: XV, ..Default::default() })
        }
    };
    let lo = flip(&mut e, a1);
    let hi = flip(&mut e, a0);
    done(e.rw, op, lo, hi)
}

struct Bswap;

impl<'a> Rule<'a> for Bswap {
    type Root = llvm::ByteSwapOp;

    fn rewrite(&self, r: &llvm::ByteSwapOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reverse(rw, op, r.in_, true)
    }
}

struct Bitreverse;

impl<'a> Rule<'a> for Bitreverse {
    type Root = llvm::BitReverseOp;

    fn rewrite(&self, r: &llvm::BitReverseOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reverse(rw, op, r.in_, false)
    }
}

/// 浮点类型的库函数后缀与类
fn float(t: &Type<'_>) -> Option<(&'static str, Class)> {
    match t {
        Type::Float(FloatKind::F32) => Some(("sf", Class::F32)),
        Type::Float(FloatKind::F64) => Some(("df", Class::F64)),
        _ => None,
    }
}

/// `i128` 转浮点：`__float{un,}ti{sf,df}`
fn int_to_fp(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    if !is_wide(rw.ssa().value(arg).ty()) {
        return false;
    }
    let Some((sfx, c)) = float(res) else { return false };
    let un = if signed { "" } else { "un" };
    libcall(rw, op, alloc::format!("__float{un}ti{sfx}"), &[arg], &[c])
}

struct SIToFP;

impl<'a> Rule<'a> for SIToFP {
    type Root = llvm::SIToFPOp;

    fn rewrite(&self, r: &llvm::SIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, true, r.arg, &r.res)
    }
}

struct UIToFP;

impl<'a> Rule<'a> for UIToFP {
    type Root = llvm::UIToFPOp;

    fn rewrite(&self, r: &llvm::UIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, false, r.arg, &r.res)
    }
}

/// 浮点转 `i128`：`__fix{uns,}{sf,df}ti`
fn fp_to_int(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let Some((sfx, _)) = float(rw.ssa().value(arg).ty()) else { return false };
    let uns = if signed { "" } else { "uns" };
    libcall(rw, op, alloc::format!("__fix{uns}{sfx}ti"), &[arg], &[Class::X(64), Class::X(64)])
}

struct FPToSI;

impl<'a> Rule<'a> for FPToSI {
    type Root = llvm::FPToSIOp;

    fn rewrite(&self, r: &llvm::FPToSIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, true, r.arg)
    }
}

struct FPToUI;

impl<'a> Rule<'a> for FPToUI {
    type Root = llvm::FPToUIOp;

    fn rewrite(&self, r: &llvm::FPToUIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, false, r.arg)
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(Add).add(Sub).add(Mul).add(And).add(Or).add(Xor).add(Shl).add(LShr).add(AShr);
    t.add(SDiv).add(UDiv).add(SRem).add(URem).add(ICmp).add(Select);
    t.add(ZExt).add(SExt).add(Trunc).add(Constant).add(Zero).add(Poison).add(Undef);
    t.add(Load).add(Store).add(Ctlz).add(Cttz).add(Bswap).add(Bitreverse);
    t.add(SIToFP).add(UIToFP).add(FPToSI).add(FPToUI);
}
