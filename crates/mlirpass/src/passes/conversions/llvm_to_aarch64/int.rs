//! 整数运算、比较、选择、扩展与截断、常量的选指令规则。不是 pass。
//!
//! 值的约定见 `emit.rs`：一律 64 位运算，`i8` / `i16` / `i32` 回绕的运算（加、减、乘、左移）后补一次符号扩展，
//! 无符号的除法、余数、右移先零扩展；`i1` 的加减即异或、乘即与。右边是常量时用立即数形式（放得下时）。

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::aarch64::{self, FpSize, Fpr};
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::super::isel::Isel as _;
use super::super::Cast;
use super::emit::{Class, Emit, XV, logical_imm};
use crate::{Rewriter, Rule, RuleTable};

/// 二元整数运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Bin {
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
    Shl,
    LShr,
    AShr,
    SDiv,
    UDiv,
    SRem,
    URem,
}

/// `op` 的结果只有低 `w` 位被用到：每个使用者都是同宽的 `llvm.store`（存的值）、`llvm.trunc`，
/// 或自己回绕后会补符号扩展的 `add` / `sub` / `mul` / `shl`（左操作数）。这时结果不必补符号扩展
/// （高位不定，使用者只读低 `w` 位）。使用者已转换过（不再是 llvm op）时保守地返回 `false`
pub(super) fn low_bits_only(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
    users_ok(rw, op, false)
}

/// 同 [`low_bits_only`]，另外 `llvm.zext` 也算（取数时用零扩展的 `ldrb` / `ldrh` / `ldr w`：`zext` 见到它就不再扩展）
pub(super) fn low_bits_or_zext(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
    users_ok(rw, op, true)
}

fn users_ok(rw: &Rewriter<'_, '_>, op: OpId, zext: bool) -> bool {
    users_ok_at(rw, op, zext, 0)
}

/// 只看低位的使用者的判断（见 [`low_bits_only`]）；`and` / `or` / `xor` 的结果低位只取决于输入的低位，
/// 但它们自己不补符号扩展，所以要它们的使用者也只看低位（递归，深度有限）。循环 / 漏斗移位（`fshl` / `fshr`）
/// 的结果低位只取决于输入的低位（见 `rotate.rs`），算只看低位
fn users_ok_at(rw: &Rewriter<'_, '_>, op: OpId, zext: bool, depth: u32) -> bool {
    let ssa = rw.ssa();
    let res = ssa.op(op).result(0);
    let uses = ssa.value(res).uses();
    !uses.is_empty()
        && uses.iter().all(|u| {
            let o = ssa.op(u.op);
            if let Some(s) = o.get::<llvm::StoreOp>() {
                s.value == res && s.addr != res
            } else if let Some(s) = o.get::<llvm::ShlOp>() {
                s.lhs == res && s.rhs != res
            } else if o.is::<llvm::AndOp>() || o.is::<llvm::OrOp>() || o.is::<llvm::XOrOp>() {
                depth < 6 && users_ok_at(rw, u.op, false, depth + 1)
            } else {
                o.is::<llvm::TruncOp>()
                    || o.is::<llvm::AddOp>()
                    || o.is::<llvm::SubOp>()
                    || o.is::<llvm::MulOp>()
                    || o.is::<llvm::FshlOp>()
                    || o.is::<llvm::FshrOp>()
                    || (zext && o.is::<llvm::ZExtOp>())
            }
        })
}

/// 二元运算：转换并替换 `op`；类型不支持时返回 `false`
fn binary(rw: &mut Rewriter<'_, '_>, op: OpId, k: Bin, lhs: ValueId, rhs: ValueId) -> bool {
    let Some(w) = Class::of(rw.ssa().value(lhs).ty()).and_then(Class::width) else { return false };
    let loose = w > 1 && w < 64 && low_bits_only(rw, op);
    let mut e = Emit::new(rw, op);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let imm = e.const_int(rhs);
    let r = if w == 1 { bool_op(&mut e, k, a, b) } else { int_op(&mut e, k, w, a, b, imm, loose) };
    Cast::replace(e.rw, op, &[r]);
    true
}

/// `i1` 的运算（0 / 1）
fn bool_op(e: &mut Emit<'_, '_, '_>, k: Bin, a: ValueId, b: ValueId) -> ValueId {
    match k {
        Bin::Add | Bin::Sub | Bin::Xor => e.xor(a, b),
        Bin::Mul | Bin::And => e.and(a, b),
        Bin::Or => e.or(a, b),
        // 移位量只能是 0；除数只能是 1
        Bin::Shl | Bin::LShr | Bin::AShr | Bin::SDiv | Bin::UDiv => a,
        Bin::SRem | Bin::URem => e.li(0),
    }
}

/// `w` 位（2..=64）整数的运算；`imm`：右边是常量时的值；`loose`：结果只有低 `w` 位被用到，不补符号扩展
fn int_op(e: &mut Emit<'_, '_, '_>, k: Bin, w: u32, a: ValueId, b: ValueId, imm: Option<i64>, loose: bool) -> ValueId {
    let small = w < 64;
    let wrap = |e: &mut Emit<'_, '_, '_>, r: ValueId| if small && !loose { e.sext(r, w) } else { r };
    // 立即数形式
    if let Some(c) = imm {
        let shift = u8::try_from(c).ok().filter(|&s| u32::from(s) < w);
        match (k, shift) {
            (Bin::Add, _) if c.unsigned_abs() < 4096 => {
                let r = e.add_imm(a, c);
                return wrap(e, r);
            }
            (Bin::Sub, _) if c.unsigned_abs() < 4096 => {
                let r = e.add_imm(a, -c);
                return wrap(e, r);
            }
            (Bin::And, _) if logical_imm(c as u64) => return e.and_imm(a, c as u64),
            (Bin::Or, _) if logical_imm(c as u64) => return e.v(&aarch64::OrrImm { rn: a, rd: XV, imm: c as u64 }),
            (Bin::Xor, _) if logical_imm(c as u64) => return e.v(&aarch64::EorImm { rn: a, rd: XV, imm: c as u64 }),
            (Bin::Shl, Some(s)) => {
                let r = e.shl(a, s);
                return wrap(e, r);
            }
            (Bin::LShr | Bin::AShr, Some(0)) => return a,
            (Bin::LShr, Some(s)) => {
                let z = if small { e.zext(a, w) } else { a };
                return e.lshr(z, s);
            }
            (Bin::AShr, Some(s)) => return e.ashr(a, s),
            _ => {}
        }
    }
    match k {
        Bin::And => return e.and(a, b),
        Bin::Or => return e.or(a, b),
        Bin::Xor => return e.xor(a, b),
        _ => {}
    }
    // 无符号的除法与右移要先零扩展
    let (rn, rm) = if small && matches!(k, Bin::UDiv | Bin::URem) {
        (e.zext(a, w), e.zext(b, w))
    } else if small && k == Bin::LShr {
        (e.zext(a, w), b)
    } else {
        (a, b)
    };
    let r = match k {
        Bin::Add => e.add(rn, rm),
        Bin::Sub => e.sub(rn, rm),
        Bin::Mul => e.mul(rn, rm),
        Bin::Shl => e.v(&aarch64::Lslv { rn, rm, rd: XV, ..Default::default() }),
        Bin::LShr => e.v(&aarch64::Lsrv { rn, rm, rd: XV, ..Default::default() }),
        Bin::AShr => e.v(&aarch64::Asrv { rn, rm, rd: XV, ..Default::default() }),
        Bin::SDiv => e.v(&aarch64::Sdiv { rn, rm, rd: XV, ..Default::default() }),
        Bin::UDiv => e.v(&aarch64::Udiv { rn, rm, rd: XV, ..Default::default() }),
        // a - (a / b) * b
        Bin::SRem | Bin::URem => {
            let q = if k == Bin::SRem { e.v(&aarch64::Sdiv { rn, rm, rd: XV, ..Default::default() }) } else { e.v(&aarch64::Udiv { rn, rm, rd: XV, ..Default::default() }) };
            e.v(&aarch64::Msub { rn: q, rm, ra: rn, rd: XV, ..Default::default() })
        }
        Bin::And | Bin::Or | Bin::Xor => unreachable!("上面已返回"),
    };
    // 回绕的运算补符号扩展（有符号的除法、余数、算术右移与无符号的结果不会越出 w 位的约定）
    match k {
        Bin::Add | Bin::Sub | Bin::Mul | Bin::Shl => wrap(e, r),
        // 无符号的结果可能越出有符号的范围，补符号扩展
        Bin::UDiv | Bin::URem | Bin::LShr if small && !loose => e.sext(r, w),
        _ => r,
    }
}

// ---- 比较 ----

/// 整数比较的条件码（`cmp a, b` 之后）：eq 0、ne 1、hs 2、lo 3、hi 8、ls 9、ge 10、lt 11、gt 12、le 13
pub(super) fn int_cond(p: ICmpPredicate, w: u32) -> u8 {
    // i1 为 0 / 1：有符号次序（1 即 -1）恰与无符号相反
    let p = if w == 1 { bool_signed(p) } else { p };
    match p {
        ICmpPredicate::Eq => 0,
        ICmpPredicate::Ne => 1,
        ICmpPredicate::Uge => 2,
        ICmpPredicate::Ult => 3,
        ICmpPredicate::Ugt => 8,
        ICmpPredicate::Ule => 9,
        ICmpPredicate::Sge => 10,
        ICmpPredicate::Slt => 11,
        ICmpPredicate::Sgt => 12,
        ICmpPredicate::Sle => 13,
    }
}

/// `i1` 上的有符号谓词换成等价的无符号谓词
const fn bool_signed(p: ICmpPredicate) -> ICmpPredicate {
    match p {
        ICmpPredicate::Slt => ICmpPredicate::Ugt,
        ICmpPredicate::Sle => ICmpPredicate::Uge,
        ICmpPredicate::Sgt => ICmpPredicate::Ult,
        ICmpPredicate::Sge => ICmpPredicate::Ule,
        p => p,
    }
}

/// `icmp`：比较，返回（标志, 条件码）。值都按约定扩展到 64 位，直接 64 位比较
pub(super) fn icmp(e: &mut Emit<'_, '_, '_>, c: &llvm::ICmpOp) -> Option<(ValueId, u8)> {
    let w = Class::of(e.rw.ssa().value(c.lhs).ty()).and_then(Class::width)?;
    let a = e.get(c.lhs)?;
    let flags = match e.const_int(c.rhs) {
        Some(k) if k.unsigned_abs() < 4096 => e.cmp_imm(a, k),
        _ => {
            let b = e.get(c.rhs)?;
            e.cmp(a, b)
        }
    };
    Some((flags, int_cond(c.predicate, w)))
}

/// llvm.icmp：只被同一块里的 `cond_br` 用一次时不在这里转，留给 `cond_br` 合成 `cmp` + `b.cond`
struct ICmp;

impl<'a> Rule<'a> for ICmp {
    type Root = llvm::ICmpOp;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if fused_into_branch(rw, op).is_some() {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some((flags, cond)) = icmp(&mut e, r) else { return false };
        let v = e.setcc(flags, cond);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `icmp` / `fcmp` 的结果只给同一块里紧跟的 `cond_br` 当条件时，返回那个 `cond_br`
pub(super) fn fused_into_branch(rw: &Rewriter<'_, '_>, cmp: OpId) -> Option<OpId> {
    let ssa = rw.ssa();
    let v = ssa.op(cmp).result(0);
    let [u] = ssa.value(v).uses() else { return None };
    // `i128` 的比较在 `conversions/isel/wide.rs` 里单独做
    if ssa.op(cmp).get::<llvm::ICmpOp>().is_some_and(|c| Class::of(ssa.value(c.lhs).ty()).is_none()) {
        return None;
    }
    let user = u.op;
    (ssa.op(user).name() == "llvm.cond_br" && ssa.op(user).parent_block() == ssa.op(cmp).parent_block() && ssa.op(user).operands().first() == Some(&v)).then_some(user)
}

/// llvm.select：`cmp c, #0` + `csel` / `fcsel`
struct Select;

impl<'a> Rule<'a> for Select {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(class) = Class::of(&r.res).filter(|c| !c.is_vec()) else { return false };
        let mut e = Emit::new(rw, op);
        let (Some(c), Some(a), Some(b)) = (e.get(r.condition), e.get(r.true_value), e.get(r.false_value)) else { return false };
        let flags = e.cmp_imm(c, 0);
        let cond = aarch64::Cond(1);
        let v = match class.fp() {
            None => e.v(&aarch64::Csel { rn: a, rm: b, flags, rd: XV, cond, ..Default::default() }),
            Some(size) => e.v(&aarch64::Fcsel { rn: a, rm: b, flags, rd: super::emit::fv(size), cond, ..Default::default() }),
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

// ---- 扩展、截断、常量 ----

/// llvm.zext
struct ZExt;

impl<'a> Rule<'a> for ZExt {
    type Root = llvm::ZExtOp;

    fn rewrite(&self, r: &llvm::ZExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(from) = Class::of(rw.ssa().value(r.arg).ty()).and_then(Class::width) else { return false };
        let Some(to) = Class::of(&r.res).and_then(Class::width) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(a) = e.get(r.arg) else { return false };
        // i1 本来就是 0 / 1；更宽的零扩展后在目标位宽的正数范围里（目标总比源宽），符号扩展的约定不破；
        // 零扩展的取数（`ldrb` / `ldrh` / `ldr w`，见 `mem.rs` 的 Load）已经是零扩展的
        let zero_loaded = {
            let v = e.rw.ssa().value(a);
            v.defining::<aarch64::Ldrb>().is_some()
                || v.defining::<aarch64::Ldrh>().is_some()
                || v.defining::<aarch64::Ldr>().is_some_and(|l| matches!(l.rt, aarch64::DataReg::Gpr(g) if !g.wide))
        };
        let v = if from == 1 || from >= to || zero_loaded { a } else { e.zext(a, from) };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.sext：源已符号扩展，不用指令；`i1` 取负（0 / 1 → 0 / -1）
struct SExt;

impl<'a> Rule<'a> for SExt {
    type Root = llvm::SExtOp;

    fn rewrite(&self, r: &llvm::SExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(from) = Class::of(rw.ssa().value(r.arg).ty()).and_then(Class::width) else { return false };
        if Class::of(&r.res).and_then(Class::width).is_none() {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some(a) = e.get(r.arg) else { return false };
        let v = if from == 1 { e.neg(a) } else { a };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.trunc：截到 `i1` 取最低位，截到更窄的整数补符号扩展
struct Trunc;

impl<'a> Rule<'a> for Trunc {
    type Root = llvm::TruncOp;

    fn rewrite(&self, r: &llvm::TruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(to) = Class::of(&r.res).and_then(Class::width) else { return false };
        if Class::of(rw.ssa().value(r.arg).ty()).and_then(Class::width).is_none() {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some(a) = e.get(r.arg) else { return false };
        let v = if to == 1 { e.and_imm(a, 1) } else { e.sext(a, to) };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.ptrtoint：同 trunc（指针 64 位）
struct PtrToInt;

impl<'a> Rule<'a> for PtrToInt {
    type Root = llvm::PtrToIntOp;

    fn rewrite(&self, r: &llvm::PtrToIntOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(to) = Class::of(&r.res).and_then(Class::width) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(a) = e.get(r.arg) else { return false };
        let v = match to {
            64.. => a,
            1 => e.and_imm(a, 1),
            w => e.sext(a, w),
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.inttoptr：零扩展到 64 位（同 LLVM）
struct IntToPtr;

impl<'a> Rule<'a> for IntToPtr {
    type Root = llvm::IntToPtrOp;

    fn rewrite(&self, r: &llvm::IntToPtrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(from) = Class::of(rw.ssa().value(r.arg).ty()).and_then(Class::width) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(a) = e.get(r.arg) else { return false };
        let v = if from == 1 { a } else { e.zext(a, from) };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.mlir.constant（整数 / 布尔；浮点见 `float.rs`）
struct Constant;

impl<'a> Rule<'a> for Constant {
    type Root = llvm::ConstantOp;

    fn rewrite(&self, r: &llvm::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, op);
        if Class::of(&r.res).and_then(Class::width).is_none() {
            return false;
        }
        let Some(v) = e.const_int(e.rw.ssa().op(op).result(0)) else { return false };
        let x = e.li(v);
        Cast::replace(e.rw, op, &[x]);
        true
    }
}

/// llvm.mlir.zero / poison / undef（整数、指针）：0
struct Zero<T>(core::marker::PhantomData<fn() -> T>);

impl<T> Zero<T> {
    fn new() -> Self {
        Self(core::marker::PhantomData)
    }
}

impl<'a> Rule<'a> for Zero<llvm::ZeroOp> {
    type Root = llvm::ZeroOp;

    fn rewrite(&self, r: &llvm::ZeroOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero(rw, op, &r.res)
    }
}

impl<'a> Rule<'a> for Zero<llvm::PoisonOp> {
    type Root = llvm::PoisonOp;

    fn rewrite(&self, r: &llvm::PoisonOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero(rw, op, &r.res)
    }
}

impl<'a> Rule<'a> for Zero<llvm::UndefOp> {
    type Root = llvm::UndefOp;

    fn rewrite(&self, r: &llvm::UndefOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero(rw, op, &r.res)
    }
}

fn zero(rw: &mut Rewriter<'_, '_>, op: OpId, ty: &mlircontext::Type<'_>) -> bool {
    let class = Class::of(ty);
    if let Some(size) = class.and_then(Class::fp) {
        // 浮点：零寄存器 `fmov` 过去
        let mut e = Emit::new(rw, op);
        let x = e.zero();
        let v = e.v(&aarch64::FmovToFp { rn: x, rd: Fpr { size, num: None }, wide: size == FpSize::D });
        Cast::replace(e.rw, op, &[v]);
        return true;
    }
    if class.and_then(Class::width).is_none() {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let v = e.li(0);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 二元运算的规则：根是 llvm op `T`，运算为 `k`
struct Binary<T> {
    k: Bin,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<T> Binary<T> {
    const fn new(k: Bin) -> Self {
        Self { k, _t: core::marker::PhantomData }
    }
}

impl<'a> Rule<'a> for Binary<llvm::AddOp> {
    type Root = llvm::AddOp;

    fn rewrite(&self, r: &llvm::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::SubOp> {
    type Root = llvm::SubOp;

    fn rewrite(&self, r: &llvm::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::MulOp> {
    type Root = llvm::MulOp;

    fn rewrite(&self, r: &llvm::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::AndOp> {
    type Root = llvm::AndOp;

    fn rewrite(&self, r: &llvm::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::OrOp> {
    type Root = llvm::OrOp;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::XOrOp> {
    type Root = llvm::XOrOp;

    fn rewrite(&self, r: &llvm::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::ShlOp> {
    type Root = llvm::ShlOp;

    fn rewrite(&self, r: &llvm::ShlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::LShrOp> {
    type Root = llvm::LShrOp;

    fn rewrite(&self, r: &llvm::LShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::AShrOp> {
    type Root = llvm::AShrOp;

    fn rewrite(&self, r: &llvm::AShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::SDivOp> {
    type Root = llvm::SDivOp;

    fn rewrite(&self, r: &llvm::SDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::UDivOp> {
    type Root = llvm::UDivOp;

    fn rewrite(&self, r: &llvm::UDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::SRemOp> {
    type Root = llvm::SRemOp;

    fn rewrite(&self, r: &llvm::SRemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<llvm::URemOp> {
    type Root = llvm::URemOp;

    fn rewrite(&self, r: &llvm::URemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.k, r.lhs, r.rhs)
    }
}

/// 登记本文件的规则
pub(super) fn register(t: &mut RuleTable) {
    t.add(Binary::<llvm::AddOp>::new(Bin::Add));
    t.add(Binary::<llvm::SubOp>::new(Bin::Sub));
    t.add(Binary::<llvm::MulOp>::new(Bin::Mul));
    t.add(Binary::<llvm::AndOp>::new(Bin::And));
    t.add(Binary::<llvm::OrOp>::new(Bin::Or));
    t.add(Binary::<llvm::XOrOp>::new(Bin::Xor));
    t.add(Binary::<llvm::ShlOp>::new(Bin::Shl));
    t.add(Binary::<llvm::LShrOp>::new(Bin::LShr));
    t.add(Binary::<llvm::AShrOp>::new(Bin::AShr));
    t.add(Binary::<llvm::SDivOp>::new(Bin::SDiv));
    t.add(Binary::<llvm::UDivOp>::new(Bin::UDiv));
    t.add(Binary::<llvm::SRemOp>::new(Bin::SRem));
    t.add(Binary::<llvm::URemOp>::new(Bin::URem));
    t.add(ICmp).add(Select).add(ZExt).add(SExt).add(Trunc).add(PtrToInt).add(IntToPtr).add(Constant);
    t.add(Zero::<llvm::ZeroOp>::new()).add(Zero::<llvm::PoisonOp>::new()).add(Zero::<llvm::UndefOp>::new());
}
