//! 整数运算、比较、选择、扩展与截断、常量的选指令规则。不是 pass。
//!
//! 值的约定见 `emit.rs`：比 XLEN 窄的整数符号扩展，`i1` 为 0 / 1。按位宽选指令：
//! 与 XLEN 等宽的用基本指令，RV64 上的 `i32` 用 `*w` 指令（结果自带符号扩展），更窄的运算后补一次符号扩展，
//! `i1` 的加减即异或、乘即与。右边是放得下 12 位的常量时用立即数形式。
//!
//! 与源方言无关的部分（[`binary`]、[`compare`]、[`select`] …）也给 `arith_to_riscv` 用。

use crate::passes::RvXlen;
use mlircontext::{IntoStatic, OpId, ValueId};
use mlirformat::At;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::dialects::riscv;

use super::super::Cast;
use super::emit::{Class, Emit, RV32, RV64, fits12};
use crate::{Rewriter, Rule, RuleTable};

/// 二元整数运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Bin {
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

/// 二元运算：转换并替换 `op`（寄存器宽 `xlen`）；类型不支持时返回 `false`
pub(in super::super) fn binary<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, k: Bin, lhs: ValueId, rhs: ValueId) -> bool {
    let xlen = X::BITS;
    let Some(w) = Class::of_xlen(rw.ssa().value(lhs).ty(), xlen).and_then(Class::width) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let imm = e.const_int(rhs);
    let r = if w == 1 { bool_op(&mut e, k, a, b) } else { int_op(&mut e, k, w, a, b, imm) };
    Cast::replace(e.rw, op, &[r]);
    true
}

/// `i1` 的运算（0 / 1）
fn bool_op<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, k: Bin, a: ValueId, b: ValueId) -> ValueId {
    match k {
        Bin::Add | Bin::Sub | Bin::Xor => e.xor(a, b),
        Bin::Mul | Bin::And => e.and(a, b),
        Bin::Or => e.or(a, b),
        // 移位量只能是 0；除数只能是 1
        Bin::Shl | Bin::LShr | Bin::AShr | Bin::SDiv | Bin::UDiv => a,
        Bin::SRem | Bin::URem => e.li(0),
    }
}

/// `w` 位（2..=XLEN）整数的运算；`imm`：右边是常量时的值
pub(in super::super) fn int_op<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, k: Bin, w: u32, a: ValueId, b: ValueId, imm: Option<i64>) -> ValueId {
    // 比 XLEN 窄（要补扩展）；RV64 上的 32 位（用 `*w` 指令）
    let small = w < 32;
    let w32 = w == 32 && e.xlen() == RV64;
    // 立即数形式
    if let Some(c) = imm {
        let shift = u8::try_from(c).ok().filter(|&s| u32::from(s) < w);
        match (k, shift) {
            (Bin::Add, _) if fits12(c) => {
                return if w32 {
                    e.addiw(a, c)
                } else {
                    let r = e.addi(a, c);
                    if small { e.sext(r, w) } else { r }
                };
            }
            (Bin::Sub, _) if fits12(-c) => return int_op(e, Bin::Add, w, a, b, Some(-c)),
            (Bin::And, _) if fits12(c) => return e.andi(a, c),
            (Bin::Or, _) if fits12(c) => return e.v(&riscv::Ori { rs1: a, imm: riscv::Lo12::Imm(c), ..Default::default() }),
            (Bin::Xor, _) if fits12(c) => return e.xori(a, c),
            (Bin::Shl, Some(s)) => {
                return if w32 {
                    e.v(&riscv::Slliw { rs1: a, shamt: mlirformat::UImm(u32::from(s)), ..Default::default() })
                } else {
                    let r = e.slli(a, s);
                    if small { e.sext(r, w) } else { r }
                };
            }
            (Bin::LShr, Some(0) | None) | (Bin::AShr, Some(0)) | (Bin::Shl, None) => {}
            (Bin::LShr, Some(s)) => {
                return if w32 {
                    e.v(&riscv::Srliw { rs1: a, shamt: mlirformat::UImm(u32::from(s)), ..Default::default() })
                } else if small {
                    let z = e.zext(a, w);
                    e.srli(z, s)
                } else {
                    e.srli(a, s)
                };
            }
            (Bin::AShr, Some(s)) => return if w32 { e.v(&riscv::Sraiw { rs1: a, shamt: mlirformat::UImm(u32::from(s)), ..Default::default() }) } else { e.srai(a, s) },
            _ => {}
        }
    }
    let (rs1, rs2) = (a, b);
    match k {
        Bin::And => return e.and(a, b),
        Bin::Or => return e.or(a, b),
        Bin::Xor => return e.xor(a, b),
        _ => {}
    }
    if w32 {
        return match k {
            Bin::Add => e.v(&riscv::Addw { rs1, rs2, ..Default::default() }),
            Bin::Sub => e.v(&riscv::Subw { rs1, rs2, ..Default::default() }),
            Bin::Mul => e.v(&riscv::Mulw { rs1, rs2, ..Default::default() }),
            Bin::Shl => e.v(&riscv::Sllw { rs1, rs2, ..Default::default() }),
            Bin::LShr => e.v(&riscv::Srlw { rs1, rs2, ..Default::default() }),
            Bin::AShr => e.v(&riscv::Sraw { rs1, rs2, ..Default::default() }),
            Bin::SDiv => e.v(&riscv::Divw { rs1, rs2, ..Default::default() }),
            Bin::UDiv => e.v(&riscv::Divuw { rs1, rs2, ..Default::default() }),
            Bin::SRem => e.v(&riscv::Remw { rs1, rs2, ..Default::default() }),
            Bin::URem => e.v(&riscv::Remuw { rs1, rs2, ..Default::default() }),
            Bin::And | Bin::Or | Bin::Xor => unreachable!("上面已返回"),
        };
    }
    // 无符号的除法与右移要先零扩展
    let (rs1, rs2) = if small && matches!(k, Bin::UDiv | Bin::URem) {
        (e.zext(a, w), e.zext(b, w))
    } else if small && k == Bin::LShr {
        (e.zext(a, w), b)
    } else {
        (a, b)
    };
    let r = match k {
        Bin::Add => e.add(rs1, rs2),
        Bin::Sub => e.sub(rs1, rs2),
        Bin::Mul => e.mul(rs1, rs2),
        Bin::Shl => e.v(&riscv::Sll { rs1, rs2, ..Default::default() }),
        Bin::LShr => e.v(&riscv::Srl { rs1, rs2, ..Default::default() }),
        Bin::AShr => e.v(&riscv::Sra { rs1, rs2, ..Default::default() }),
        Bin::SDiv => e.v(&riscv::Div { rs1, rs2, ..Default::default() }),
        Bin::UDiv => e.v(&riscv::Divu { rs1, rs2, ..Default::default() }),
        Bin::SRem => e.v(&riscv::Rem { rs1, rs2, ..Default::default() }),
        Bin::URem => e.v(&riscv::Remu { rs1, rs2, ..Default::default() }),
        Bin::And | Bin::Or | Bin::Xor => unreachable!("上面已返回"),
    };
    // 回绕的运算补符号扩展（有符号的除法、余数与算术右移不会越出 w 位）
    if small && !matches!(k, Bin::SDiv | Bin::SRem | Bin::AShr) { e.sext(r, w) } else { r }
}

// ---- 比较 ----

/// 条件跳转的条件（funct3）与是否交换两边：`(cond, swap)`
pub(in super::super) fn branch_cond(p: ICmpPredicate, w: u32) -> (u8, bool) {
    // i1 为 0 / 1：有符号次序（1 即 -1）恰与无符号相反
    let p = if w == 1 { bool_signed(p) } else { p };
    match p {
        ICmpPredicate::Eq => (0, false),
        ICmpPredicate::Ne => (1, false),
        ICmpPredicate::Slt => (4, false),
        ICmpPredicate::Sge => (5, false),
        ICmpPredicate::Sgt => (4, true),
        ICmpPredicate::Sle => (5, true),
        ICmpPredicate::Ult => (6, false),
        ICmpPredicate::Uge => (7, false),
        ICmpPredicate::Ugt => (6, true),
        ICmpPredicate::Ule => (7, true),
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

/// 比较的结果（0 / 1）
fn compare<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, p: ICmpPredicate, w: u32, a: ValueId, b: ValueId, imm: Option<i64>) -> ValueId {
    let (cond, swap) = branch_cond(p, w);
    match cond {
        0 | 1 => {
            let d = match imm {
                Some(0) => a,
                Some(c) if fits12(c.wrapping_neg()) => e.addi(a, c.wrapping_neg()),
                _ => e.xor(a, b),
            };
            if cond == 0 { e.seqz(d) } else { e.snez(d) }
        }
        _ => {
            let unsigned = cond >= 6;
            // `lt` 直接算；`ge` 是 `lt` 取反
            let lt = if !swap && let Some(c) = imm.filter(|&c| fits12(c)) {
                if unsigned {
                    e.v(&riscv::Sltiu { rs1: a, imm: riscv::Lo12::Imm(c), ..Default::default() })
                } else {
                    e.v(&riscv::Slti { rs1: a, imm: riscv::Lo12::Imm(c), ..Default::default() })
                }
            } else {
                let (x, y) = if swap { (b, a) } else { (a, b) };
                if unsigned { e.sltu(x, y) } else { e.slt(x, y) }
            };
            if cond & 1 == 1 { e.xori(lt, 1) } else { lt }
        }
    }
}

/// 整数比较（结果 0 / 1）：转换并替换 `op`；只给同一块里的 `cond_br` 用一次时不转（返回 `false`），留给
/// `cond_br` 合成一条比较跳转
pub(in super::super) fn icmp<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, p: ICmpPredicate, lhs: ValueId, rhs: ValueId) -> bool {
    let xlen = X::BITS;
    if fused_into_branch(rw, op).is_some() {
        return false;
    }
    let Some(w) = Class::of_xlen(rw.ssa().value(lhs).ty(), xlen).and_then(Class::width) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let imm = e.const_int(rhs);
    let v = compare(&mut e, p, w, a, b, imm);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 比较（`icmp` / `arith.cmpi` / `index.cmp`）的结果只给一个 `cond_br`（llvm / cf）当条件时，返回那个 `cond_br`。
/// 不要求同块：比较只有这一个使用者，比较的操作数支配比较、比较支配跳转，在跳转处直接比是对的（整数 select
/// 拆块后，比较与跳转常被分到前后两块）
pub(in super::super) fn fused_into_branch(rw: &Rewriter<'_, '_>, icmp: OpId) -> Option<OpId> {
    let ssa = rw.ssa();
    let v = ssa.op(icmp).result(0);
    let [u] = ssa.value(v).uses() else { return None };
    let user = u.op;
    (matches!(ssa.op(user).name(), "llvm.cond_br" | "cf.cond_br") && ssa.op(user).operands().first() == Some(&v)).then_some(user)
}

/// 选择 `c ? t : f`（结果类型 `res`，寄存器宽 `xlen`）：`f ^ ((t ^ f) & -c)`；浮点先把位搬到通用寄存器
/// （`fmv.x.*`），选完再搬回。RV32 上 `f64` 搬不进通用寄存器，拆块用分支选（`bnez c` 跳到汇合块带 `t`，否则
/// 落到中间块带 `f`）
pub(in super::super) fn select<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cond: ValueId, t: ValueId, f: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let xlen = X::BITS;
    let Some(class) = Class::of_xlen(res, xlen) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let (Some(c), Some(a), Some(b)) = (e.get(cond), e.get(t), e.get(f)) else { return false };
    let v = select_value(&mut e, class, c, a, b);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 寄存器里的 `c ? a : b`（类 `class`），见 [`select`]：插在 `e` 的位置之前（用分支时位置所在块从那里拆开）
pub(in super::super) fn select_value<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, class: Class, c: ValueId, a: ValueId, b: ValueId) -> ValueId {
    // 整数：同 LLVM 的 riscv 后端（没有 Zicond 时 `Select_GPR_Using_CC` 展开成短的前向分支），分支比
    // 无分支的 `b ^ ((a ^ b) & -c)` 少三条，同条件的几个 select 也不必各算一遍掩码
    if (e.xlen() == RV32 && class == Class::F64) || matches!(class, Class::X(_)) {
        let z = e.zero();
        return select_branch(e, (c, z, 1), a, b);
    }
    let (a, b) = match class {
        Class::X(_) | Class::H => (a, b),
        Class::F32 => (e.v(&riscv::FmvXW { rs1: a, ..Default::default() }), e.v(&riscv::FmvXW { rs1: b, ..Default::default() })),
        Class::F64 => (e.v(&riscv::FmvXD { rs1: a, ..Default::default() }), e.v(&riscv::FmvXD { rs1: b, ..Default::default() })),
    };
    let mask = e.neg(c);
    let d = e.xor(a, b);
    let d = e.and(d, mask);
    let v = e.xor(b, d);
    match class {
        Class::X(_) | Class::H => v,
        Class::F32 => e.v(&riscv::FmvWX { rs1: v, ..Default::default() }),
        Class::F64 => e.v(&riscv::FmvDX { rs1: v, ..Default::default() }),
    }
}

/// 用分支选：所在块从插入位置拆成 本块 → 中间块 → 汇合块，`b<cond> rs1, rs2` 成立时带 `a` 跳到汇合块，否则落到
/// 中间块带 `b` 再落到汇合块；结果是汇合块的参数
pub(super) fn select_branch<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, (rs1, rs2, cond): (ValueId, ValueId, u8), a: ValueId, b: ValueId) -> ValueId {
    let at = e.at();
    let from = e.rw.ssa().op(at).parent_block().expect("插入位置在块里");
    let ty = e.rw.ssa().value(a).ty().clone().into_static();
    let mid = e.rw.split_block(at);
    let join = e.rw.split_block(at);
    let v = e.rw.add_arg(join, ty);
    e.rw.create_at(&riscv::Bcond { rs1, rs2, cond, dest: join, dest_args: alloc::vec![a], fall: mid, fall_args: alloc::vec::Vec::new() }, At::End(from));
    e.rw.create_at(&riscv::Fallthrough { dest: join, dest_args: alloc::vec![b] }, At::End(mid));
    v
}

// ---- 扩展、截断、常量 ----

/// 整数扩展（`signed` 为符号扩展）：转换并替换 `op`。符号扩展：源已符号扩展，不用指令，`i1` 取负（0 / 1 →
/// 0 / -1）；零扩展：`i1` 本来就是 0 / 1，更宽的零扩展后仍在目标位宽的正数范围里，符号扩展的约定不破
pub(in super::super) fn extend<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let xlen = X::BITS;
    let Some(from) = Class::of_xlen(rw.ssa().value(arg).ty(), xlen).and_then(Class::width) else { return false };
    if Class::of_xlen(res, xlen).and_then(Class::width).is_none() {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(a) = e.get(arg) else { return false };
    let v = match (from, signed) {
        (1, true) => e.neg(a),
        (_, true) | (1, false) => a,
        (_, false) => e.zext(a, from),
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 整数截断：转换并替换 `op`。截到 `i1` 取最低位，截到更窄的整数补符号扩展
pub(in super::super) fn truncate<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let xlen = X::BITS;
    let Some(to) = Class::of_xlen(res, xlen).and_then(Class::width) else { return false };
    if Class::of_xlen(rw.ssa().value(arg).ty(), xlen).and_then(Class::width).is_none() {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(a) = e.get(arg) else { return false };
    let v = if to == 1 { e.andi(a, 1) } else { e.sext(a, to) };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 整数常量（[`Emit::const_int`] 认得的）：`li`
pub(in super::super) fn constant<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, res: &mlircontext::Type<'_>) -> bool {
    let mut e = Emit::<X>::new(rw, op);
    if e.class(res).and_then(Class::width).is_none() {
        return false;
    }
    let Some(v) = e.const_int(e.rw.ssa().op(op).result(0)) else { return false };
    let x = e.li(v);
    Cast::replace(e.rw, op, &[x]);
    true
}


/// 整数最小 / 最大（`signed` 有符号，`max` 为最大，位宽 `w`）的值：`slt` / `sltu` 后用 [`select_value`] 选
pub(in super::super) fn min_max_value<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, signed: bool, max: bool, w: u32, a: ValueId, b: ValueId) -> ValueId {
    let lt = if signed { e.slt(a, b) } else { e.sltu(a, b) };
    if max { select_value(e, Class::X(w), lt, b, a) } else { select_value(e, Class::X(w), lt, a, b) }
}

/// 整数最小 / 最大：转换并替换 `op`
fn min_max<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, max: bool, lhs: ValueId, rhs: ValueId) -> bool {
    let xlen = X::BITS;
    let Some(w) = Class::of_xlen(rw.ssa().value(lhs).ty(), xlen).and_then(Class::width) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let v = min_max_value(&mut e, signed, max, w, a, b);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.intr.smax
struct SMax<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SMax<X> {
    type Root = llvm::SMaxOp;

    fn rewrite(&self, r: &llvm::SMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max::<X>(rw, op, true, true, r.a, r.b)
    }
}

/// llvm.intr.smin
struct SMin<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SMin<X> {
    type Root = llvm::SMinOp;

    fn rewrite(&self, r: &llvm::SMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max::<X>(rw, op, true, false, r.a, r.b)
    }
}

/// llvm.intr.umax
struct UMax<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for UMax<X> {
    type Root = llvm::UMaxOp;

    fn rewrite(&self, r: &llvm::UMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max::<X>(rw, op, false, true, r.a, r.b)
    }
}

/// llvm.intr.umin
struct UMin<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for UMin<X> {
    type Root = llvm::UMinOp;

    fn rewrite(&self, r: &llvm::UMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max::<X>(rw, op, false, false, r.a, r.b)
    }
}

/// 登记本文件的规则
/// 登记本文件的规则（llvm 的整数运算、比较、扩展截断、常量走公共的 Select，见 `isel.rs`）
pub(super) fn register<X: RvXlen>(t: &mut RuleTable) {
    t.add(SMax::<X> { _x: core::marker::PhantomData }).add(SMin::<X> { _x: core::marker::PhantomData }).add(UMax::<X> { _x: core::marker::PhantomData }).add(UMin::<X> { _x: core::marker::PhantomData });
}
