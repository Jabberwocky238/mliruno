//! 整数运算、比较、选择、扩展与截断、常量的选指令规则。不是 pass。
//!
//! 值的约定见 `emit.rs`：一律 64 位运算，`i8` / `i16` / `i32` 回绕的运算（加、减、乘、左移）后补一次符号扩展，
//! 无符号的除法、余数、右移先零扩展；`i1` 的加减即异或、乘即与。右边是放得进 32 位的常量时用立即数形式。
//! 除法：被除数拷进 `rax`，有符号的 `cqo` 扩展进 `rdx`、无符号的 `rdx` 清零，`idiv` / `div` 后商在 `rax`、余数在 `rdx`。

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::x86;
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::super::isel::Isel as _;
use super::super::Cast;
use super::emit::{CC_A, CC_AE, CC_B, CC_BE, CC_E, CC_G, CC_GE, CC_L, CC_LE, CC_NE, Class, Emit, XV, imm32, phys};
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

/// 二元运算：转换并替换 `op`；类型不支持时返回 `false`
fn binary(rw: &mut Rewriter<'_, '_>, op: OpId, k: Bin, lhs: ValueId, rhs: ValueId) -> bool {
    let Some(w) = Class::of(rw.ssa().value(lhs).ty()).and_then(Class::width) else { return false };
    let mut e = Emit::new(rw, op);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let imm = e.const_int(rhs);
    let r = if w == 1 { bool_op(&mut e, k, a, b) } else { int_op(&mut e, k, w, a, b, imm) };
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

/// 除法：返回（商, 余数）
pub(super) fn divide(e: &mut Emit<'_, '_, '_>, signed: bool, a: ValueId, b: ValueId) -> (ValueId, ValueId) {
    let rax = e.mv_to(a, phys(0));
    let (rax, rdx) = if signed {
        let c = e.op(&x86::Cqo { rax, rax_out: phys(0), rdx_out: phys(2), ..Default::default() });
        (e.rw.ssa().op(c).result(0), e.rw.ssa().op(c).result(1))
    } else {
        (rax, e.li_to(0, 2))
    };
    let d = if signed {
        e.op(&x86::IdivR64 { src1: b, rax, rdx, rax_out: phys(0), rdx_out: phys(2), ..Default::default() })
    } else {
        e.op(&x86::DivR64 { src1: b, rax, rdx, rax_out: phys(0), rdx_out: phys(2), ..Default::default() })
    };
    let (q, r) = (e.rw.ssa().op(d).result(0), e.rw.ssa().op(d).result(1));
    (e.mv_to(q, XV), e.mv_to(r, XV))
}

/// `w` 位（2..=64）整数的运算；`imm`：右边是常量时的值
fn int_op(e: &mut Emit<'_, '_, '_>, k: Bin, w: u32, a: ValueId, b: ValueId, imm: Option<i64>) -> ValueId {
    let small = w < 64;
    let wrap = |e: &mut Emit<'_, '_, '_>, r: ValueId| if small { e.sext(r, w) } else { r };
    // 立即数形式
    if let Some(c) = imm {
        let shift = u8::try_from(c).ok().filter(|&s| u32::from(s) < w);
        match (k, shift) {
            (Bin::Add, _) if imm32(c) => {
                let r = e.add_imm(a, c);
                return wrap(e, r);
            }
            (Bin::Sub, _) if imm32(c) && c != i64::from(i32::MIN) => {
                let r = e.add_imm(a, -c);
                return wrap(e, r);
            }
            (Bin::And, _) if imm32(c) => return e.and_imm(a, c as u64),
            (Bin::Or, _) if imm32(c) => return e.or_imm(a, c),
            (Bin::Xor, _) if imm32(c) => return e.xor_imm(a, c),
            (Bin::Shl, Some(s)) => {
                let r = e.shl(a, s);
                return wrap(e, r);
            }
            (Bin::LShr | Bin::AShr, Some(0)) => return a,
            (Bin::LShr, Some(s)) => {
                let z = if small { e.zext(a, w) } else { a };
                let r = e.lshr(z, s);
                return wrap(e, r);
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
    let (x, y) = if small && matches!(k, Bin::UDiv | Bin::URem) {
        (e.zext(a, w), e.zext(b, w))
    } else if small && k == Bin::LShr {
        (e.zext(a, w), b)
    } else {
        (a, b)
    };
    let r = match k {
        Bin::Add => e.add(x, y),
        Bin::Sub => e.sub(x, y),
        Bin::Mul => e.mul(x, y),
        Bin::Shl => e.shift_var(0, x, y),
        Bin::LShr => e.shift_var(1, x, y),
        Bin::AShr => e.shift_var(2, x, y),
        Bin::SDiv => divide(e, true, x, y).0,
        Bin::UDiv => divide(e, false, x, y).0,
        Bin::SRem => divide(e, true, x, y).1,
        Bin::URem => divide(e, false, x, y).1,
        Bin::And | Bin::Or | Bin::Xor => unreachable!("上面已返回"),
    };
    match k {
        Bin::Add | Bin::Sub | Bin::Mul | Bin::Shl => wrap(e, r),
        // 无符号的结果可能越出有符号的范围，补符号扩展
        Bin::UDiv | Bin::URem | Bin::LShr if small => e.sext(r, w),
        _ => r,
    }
}

// ---- 比较 ----

/// 整数比较的条件码（`cmp a, b` 之后）
pub(super) fn int_cond(p: ICmpPredicate, w: u32) -> u8 {
    // i1 为 0 / 1：有符号次序（1 即 -1）恰与无符号相反
    let p = if w == 1 { bool_signed(p) } else { p };
    match p {
        ICmpPredicate::Eq => CC_E,
        ICmpPredicate::Ne => CC_NE,
        ICmpPredicate::Uge => CC_AE,
        ICmpPredicate::Ult => CC_B,
        ICmpPredicate::Ugt => CC_A,
        ICmpPredicate::Ule => CC_BE,
        ICmpPredicate::Sge => CC_GE,
        ICmpPredicate::Slt => CC_L,
        ICmpPredicate::Sgt => CC_G,
        ICmpPredicate::Sle => CC_LE,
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
        Some(k) if imm32(k) => e.cmp_imm(a, k),
        _ => {
            let b = e.get(c.rhs)?;
            e.cmp(a, b)
        }
    };
    Some((flags, int_cond(c.predicate, w)))
}

/// llvm.icmp：只被同一块里的 `cond_br` 用一次时不在这里转，留给 `cond_br` 合成 `cmp` + `jcc`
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

/// `icmp` / `fcmp` 的结果只给同一块里的 `cond_br` 当条件时，返回那个 `cond_br`
pub(super) fn fused_into_branch(rw: &Rewriter<'_, '_>, cmp: OpId) -> Option<OpId> {
    let ssa = rw.ssa();
    let v = ssa.op(cmp).result(0);
    let [u] = ssa.value(v).uses() else { return None };
    if ssa.op(cmp).get::<llvm::ICmpOp>().is_some_and(|c| Class::of(ssa.value(c.lhs).ty()).is_none()) {
        return None;
    }
    let user = u.op;
    (ssa.op(user).name() == "llvm.cond_br" && ssa.op(user).parent_block() == ssa.op(cmp).parent_block() && ssa.op(user).operands().first() == Some(&v)).then_some(user)
}

/// llvm.select：整数 `test c, c` + `cmovne`；浮点见 `float.rs`
struct Select;

impl<'a> Rule<'a> for Select {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(Class::X(_)) = Class::of(&r.res) else { return false };
        let mut e = Emit::new(rw, op);
        let (Some(c), Some(a), Some(b)) = (e.get(r.condition), e.get(r.true_value), e.get(r.false_value)) else { return false };
        let flags = e.test(c);
        let v = e.select(flags, CC_NE, a, b);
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
        let v = if from == 1 || from >= to { a } else { e.zext(a, from) };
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
    if Class::of(ty).and_then(Class::width).is_none() {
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
