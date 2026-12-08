//! arith / index 的整数规则：二元运算、最小最大、向上 / 向下取整的除法、比较、选择、扩展与截断、带溢出位 /
//! 高半部的运算、常量。不是 pass。
//!
//! 能对上 llvm op 的直接用 `llvm_to_riscv` 的部件（[`binary`]、[`icmp`] …，值的约定见那里的 `emit.rs`）；
//! 其余的在这里展开成几条指令：
//! - `min` / `max`：比较后用 [`select_value`] 选。
//! - `ceildivui`：`a == 0 ? 0 : (a - 1) / b + 1`；`ceildivsi` / `floordivsi`：先截断除，余数不为 0 且两边同号
//!   （异号）时加一（减一）。
//! - `addui_extended` / `subui_extended`：溢出位为 `sum <u a` / `a <u b`（符号扩展的值按无符号比较次序不变）。
//! - `mulsi_extended` / `mului_extended`：与 XLEN 等宽用 `mulh` / `mulhu`；不到一半宽的乘积放得下，乘完拆。

use core::marker::PhantomData;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm::ICmpPredicate;
use mlirformat::dialects::{arith, index, riscv};

use super::super::Cast;
use super::super::llvm_to_riscv::{Bin, Class, Emit, binary, constant, extend, fconstant, icmp, int_op, select, select_value, truncate};
use crate::{Rewriter, Rule, RuleTable};

/// 二元运算的规则：根是 `T`，运算为 `k`，寄存器宽 `xlen`
struct Binary<T> {
    k: Bin,
    xlen: u32,
    _t: PhantomData<fn() -> T>,
}

impl<T> Binary<T> {
    const fn new(k: Bin, xlen: u32) -> Self {
        Self { k, xlen, _t: PhantomData }
    }
}

impl<'a> Rule<'a> for Binary<arith::AddI> {
    type Root = arith::AddI;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::SubI> {
    type Root = arith::SubI;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::MulI> {
    type Root = arith::MulI;

    fn rewrite(&self, r: &arith::MulI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::AndI> {
    type Root = arith::AndI;

    fn rewrite(&self, r: &arith::AndI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::OrI> {
    type Root = arith::OrI;

    fn rewrite(&self, r: &arith::OrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::XOrI> {
    type Root = arith::XOrI;

    fn rewrite(&self, r: &arith::XOrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::ShLI> {
    type Root = arith::ShLI;

    fn rewrite(&self, r: &arith::ShLI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::ShRUI> {
    type Root = arith::ShRUI;

    fn rewrite(&self, r: &arith::ShRUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::ShRSI> {
    type Root = arith::ShRSI;

    fn rewrite(&self, r: &arith::ShRSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::DivSI> {
    type Root = arith::DivSI;

    fn rewrite(&self, r: &arith::DivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::DivUI> {
    type Root = arith::DivUI;

    fn rewrite(&self, r: &arith::DivUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::RemSI> {
    type Root = arith::RemSI;

    fn rewrite(&self, r: &arith::RemSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<arith::RemUI> {
    type Root = arith::RemUI;

    fn rewrite(&self, r: &arith::RemUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::AddOp> {
    type Root = index::AddOp;

    fn rewrite(&self, r: &index::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::SubOp> {
    type Root = index::SubOp;

    fn rewrite(&self, r: &index::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::MulOp> {
    type Root = index::MulOp;

    fn rewrite(&self, r: &index::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::AndOp> {
    type Root = index::AndOp;

    fn rewrite(&self, r: &index::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::OrOp> {
    type Root = index::OrOp;

    fn rewrite(&self, r: &index::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::XOrOp> {
    type Root = index::XOrOp;

    fn rewrite(&self, r: &index::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::ShlOp> {
    type Root = index::ShlOp;

    fn rewrite(&self, r: &index::ShlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::ShrUOp> {
    type Root = index::ShrUOp;

    fn rewrite(&self, r: &index::ShrUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::ShrSOp> {
    type Root = index::ShrSOp;

    fn rewrite(&self, r: &index::ShrSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::DivSOp> {
    type Root = index::DivSOp;

    fn rewrite(&self, r: &index::DivSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::DivUOp> {
    type Root = index::DivUOp;

    fn rewrite(&self, r: &index::DivUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::RemSOp> {
    type Root = index::RemSOp;

    fn rewrite(&self, r: &index::RemSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Binary<index::RemUOp> {
    type Root = index::RemUOp;

    fn rewrite(&self, r: &index::RemUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

/// 展开成几条指令的二元运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Expand {
    MinS,
    MaxS,
    MinU,
    MaxU,
    CeilDivS,
    CeilDivU,
    FloorDivS,
}

/// 展开的二元运算：转换并替换 `op`；`i1` 与放不进寄存器的类型不做
fn expand(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, k: Expand, lhs: ValueId, rhs: ValueId) -> bool {
    let Some(w) = Class::of_xlen(rw.ssa().value(lhs).ty(), xlen).and_then(Class::width) else { return false };
    if w == 1 {
        return false;
    }
    let mut e = Emit::with_xlen(rw, op, xlen);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let x = Class::X(w);
    let v = match k {
        Expand::MinS => {
            let lt = e.slt(a, b);
            select_value(&mut e, x, lt, a, b)
        }
        Expand::MaxS => {
            let lt = e.slt(a, b);
            select_value(&mut e, x, lt, b, a)
        }
        Expand::MinU => {
            let lt = e.sltu(a, b);
            select_value(&mut e, x, lt, a, b)
        }
        Expand::MaxU => {
            let lt = e.sltu(a, b);
            select_value(&mut e, x, lt, b, a)
        }
        Expand::CeilDivU => {
            let am1 = int_op(&mut e, Bin::Add, w, a, a, Some(-1));
            let q = int_op(&mut e, Bin::UDiv, w, am1, b, None);
            let q1 = int_op(&mut e, Bin::Add, w, q, q, Some(1));
            let nz = e.snez(a);
            let mask = e.neg(nz);
            e.and(q1, mask)
        }
        Expand::CeilDivS | Expand::FloorDivS => {
            let q = int_op(&mut e, Bin::SDiv, w, a, b, None);
            let r = int_op(&mut e, Bin::SRem, w, a, b, None);
            // 两边异号：`(a ^ b) < 0`（值都符号扩展到 XLEN）
            let d = e.xor(a, b);
            let z = e.zero();
            let neg = e.slt(d, z);
            let nz = e.snez(r);
            if k == Expand::CeilDivS {
                let same = e.xori(neg, 1);
                let adj = e.and(nz, same);
                int_op(&mut e, Bin::Add, w, q, adj, None)
            } else {
                let adj = e.and(nz, neg);
                int_op(&mut e, Bin::Sub, w, q, adj, None)
            }
        }
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 展开的二元运算的规则：根是 `T`
struct Expanded<T> {
    k: Expand,
    xlen: u32,
    _t: PhantomData<fn() -> T>,
}

impl<T> Expanded<T> {
    const fn new(k: Expand, xlen: u32) -> Self {
        Self { k, xlen, _t: PhantomData }
    }
}

impl<'a> Rule<'a> for Expanded<arith::MinSI> {
    type Root = arith::MinSI;

    fn rewrite(&self, r: &arith::MinSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<arith::MaxSI> {
    type Root = arith::MaxSI;

    fn rewrite(&self, r: &arith::MaxSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<arith::MinUI> {
    type Root = arith::MinUI;

    fn rewrite(&self, r: &arith::MinUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<arith::MaxUI> {
    type Root = arith::MaxUI;

    fn rewrite(&self, r: &arith::MaxUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<arith::CeilDivSI> {
    type Root = arith::CeilDivSI;

    fn rewrite(&self, r: &arith::CeilDivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<arith::CeilDivUI> {
    type Root = arith::CeilDivUI;

    fn rewrite(&self, r: &arith::CeilDivUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<arith::FloorDivSI> {
    type Root = arith::FloorDivSI;

    fn rewrite(&self, r: &arith::FloorDivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<index::MinSOp> {
    type Root = index::MinSOp;

    fn rewrite(&self, r: &index::MinSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<index::MaxSOp> {
    type Root = index::MaxSOp;

    fn rewrite(&self, r: &index::MaxSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<index::MinUOp> {
    type Root = index::MinUOp;

    fn rewrite(&self, r: &index::MinUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<index::MaxUOp> {
    type Root = index::MaxUOp;

    fn rewrite(&self, r: &index::MaxUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<index::CeilDivSOp> {
    type Root = index::CeilDivSOp;

    fn rewrite(&self, r: &index::CeilDivSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<index::CeilDivUOp> {
    type Root = index::CeilDivUOp;

    fn rewrite(&self, r: &index::CeilDivUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

impl<'a> Rule<'a> for Expanded<index::FloorDivSOp> {
    type Root = index::FloorDivSOp;

    fn rewrite(&self, r: &index::FloorDivSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand(rw, op, self.xlen, self.k, r.lhs, r.rhs)
    }
}

// ---- 比较、选择 ----

/// `arith.cmpi` 的谓词对应的 llvm 谓词
pub(super) const fn cmpi_predicate(p: arith::CmpIPredicate) -> ICmpPredicate {
    match p {
        arith::CmpIPredicate::eq => ICmpPredicate::Eq,
        arith::CmpIPredicate::ne => ICmpPredicate::Ne,
        arith::CmpIPredicate::slt => ICmpPredicate::Slt,
        arith::CmpIPredicate::sle => ICmpPredicate::Sle,
        arith::CmpIPredicate::sgt => ICmpPredicate::Sgt,
        arith::CmpIPredicate::sge => ICmpPredicate::Sge,
        arith::CmpIPredicate::ult => ICmpPredicate::Ult,
        arith::CmpIPredicate::ule => ICmpPredicate::Ule,
        arith::CmpIPredicate::ugt => ICmpPredicate::Ugt,
        arith::CmpIPredicate::uge => ICmpPredicate::Uge,
    }
}

/// `index.cmp` 的谓词对应的 llvm 谓词
pub(super) const fn index_predicate(p: index::IndexCmpPredicate) -> ICmpPredicate {
    match p {
        index::IndexCmpPredicate::eq => ICmpPredicate::Eq,
        index::IndexCmpPredicate::ne => ICmpPredicate::Ne,
        index::IndexCmpPredicate::slt => ICmpPredicate::Slt,
        index::IndexCmpPredicate::sle => ICmpPredicate::Sle,
        index::IndexCmpPredicate::sgt => ICmpPredicate::Sgt,
        index::IndexCmpPredicate::sge => ICmpPredicate::Sge,
        index::IndexCmpPredicate::ult => ICmpPredicate::Ult,
        index::IndexCmpPredicate::ule => ICmpPredicate::Ule,
        index::IndexCmpPredicate::ugt => ICmpPredicate::Ugt,
        index::IndexCmpPredicate::uge => ICmpPredicate::Uge,
    }
}

/// arith.cmpi：只给同一块里的 `cf.cond_br` 用一次时留给它合成比较跳转
struct CmpI {
    xlen: u32,
}

impl<'a> Rule<'a> for CmpI {
    type Root = arith::CmpI;

    fn rewrite(&self, r: &arith::CmpI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        icmp(rw, op, self.xlen, cmpi_predicate(r.predicate), r.lhs, r.rhs)
    }
}

/// index.cmp（同 `arith.cmpi`）
struct IndexCmp {
    xlen: u32,
}

impl<'a> Rule<'a> for IndexCmp {
    type Root = index::CmpOp;

    fn rewrite(&self, r: &index::CmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        icmp(rw, op, self.xlen, index_predicate(r.pred), r.lhs, r.rhs)
    }
}

/// arith.select（标量条件）
struct Select {
    xlen: u32,
}

impl<'a> Rule<'a> for Select {
    type Root = arith::Select;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        select(rw, op, self.xlen, r.condition, r.true_value, r.false_value, &r.result)
    }
}

// ---- 扩展、截断、常量 ----

/// 整数位宽转换（含 `index`）：变宽时扩展（`signed` 为符号扩展），变窄时截断，等宽不用指令
fn resize(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, signed: bool, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let from = Class::of_xlen(rw.ssa().value(arg).ty(), xlen).and_then(Class::width);
    let to = Class::of_xlen(res, xlen).and_then(Class::width);
    match (from, to) {
        (Some(f), Some(t)) if f > t => truncate(rw, op, xlen, arg, res),
        (Some(_), Some(_)) => extend(rw, op, xlen, signed, arg, res),
        _ => false,
    }
}

/// 整数位宽转换的规则：根是 `T`，`signed` 为符号扩展
struct Resize<T> {
    signed: bool,
    xlen: u32,
    _t: PhantomData<fn() -> T>,
}

impl<T> Resize<T> {
    const fn new(signed: bool, xlen: u32) -> Self {
        Self { signed, xlen, _t: PhantomData }
    }
}

impl<'a> Rule<'a> for Resize<arith::ExtSI> {
    type Root = arith::ExtSI;

    fn rewrite(&self, r: &arith::ExtSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize(rw, op, self.xlen, self.signed, r.input, &r.out)
    }
}

impl<'a> Rule<'a> for Resize<arith::ExtUI> {
    type Root = arith::ExtUI;

    fn rewrite(&self, r: &arith::ExtUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize(rw, op, self.xlen, self.signed, r.input, &r.out)
    }
}

impl<'a> Rule<'a> for Resize<arith::TruncI> {
    type Root = arith::TruncI;

    fn rewrite(&self, r: &arith::TruncI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize(rw, op, self.xlen, self.signed, r.input, &r.out)
    }
}

impl<'a> Rule<'a> for Resize<arith::IndexCast> {
    type Root = arith::IndexCast;

    fn rewrite(&self, r: &arith::IndexCast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize(rw, op, self.xlen, self.signed, r.input, &r.out)
    }
}

impl<'a> Rule<'a> for Resize<arith::IndexCastUI> {
    type Root = arith::IndexCastUI;

    fn rewrite(&self, r: &arith::IndexCastUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize(rw, op, self.xlen, self.signed, r.input, &r.out)
    }
}

impl<'a> Rule<'a> for Resize<index::CastSOp> {
    type Root = index::CastSOp;

    fn rewrite(&self, r: &index::CastSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize(rw, op, self.xlen, self.signed, r.input, &r.output)
    }
}

impl<'a> Rule<'a> for Resize<index::CastUOp> {
    type Root = index::CastUOp;

    fn rewrite(&self, r: &index::CastUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize(rw, op, self.xlen, self.signed, r.input, &r.output)
    }
}

/// arith.constant（整数、布尔、`index`、浮点）
struct Constant {
    xlen: u32,
}

impl<'a> Rule<'a> for Constant {
    type Root = arith::Constant;

    fn rewrite(&self, r: &arith::Constant, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        constant(rw, op, self.xlen, &r.result) || fconstant(rw, op, self.xlen, &r.value, &r.result)
    }
}

/// index.constant
struct IndexConstant {
    xlen: u32,
}

impl<'a> Rule<'a> for IndexConstant {
    type Root = index::ConstantOp;

    fn rewrite(&self, r: &index::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        constant(rw, op, self.xlen, &r.result)
    }
}

/// index.bool.constant
struct BoolConstant {
    xlen: u32,
}

impl<'a> Rule<'a> for BoolConstant {
    type Root = index::BoolConstantOp;

    fn rewrite(&self, r: &index::BoolConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        constant(rw, op, self.xlen, &r.result)
    }
}

/// index.sizeof：`index` 的字节数
struct SizeOf {
    xlen: u32,
}

impl<'a> Rule<'a> for SizeOf {
    type Root = index::SizeOfOp;

    fn rewrite(&self, _: &index::SizeOfOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::with_xlen(rw, op, self.xlen);
        let v = e.li(i64::from(self.xlen / 8));
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

// ---- 带溢出位 / 高半部的运算 ----

/// arith.addui_extended：和与进位（`sum <u a`）
struct AddUIExtended {
    xlen: u32,
}

impl<'a> Rule<'a> for AddUIExtended {
    type Root = arith::AddUIExtended;

    fn rewrite(&self, r: &arith::AddUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = Class::of_xlen(rw.ssa().value(r.lhs).ty(), self.xlen).and_then(Class::width) else { return false };
        if w == 1 {
            return false;
        }
        let mut e = Emit::with_xlen(rw, op, self.xlen);
        let (Some(a), Some(b)) = (e.get(r.lhs), e.get(r.rhs)) else { return false };
        let sum = int_op(&mut e, Bin::Add, w, a, b, None);
        let carry = e.sltu(sum, a);
        Cast::replace(e.rw, op, &[sum, carry]);
        true
    }
}

/// arith.subui_extended：差与借位（`a <u b`）
struct SubUIExtended {
    xlen: u32,
}

impl<'a> Rule<'a> for SubUIExtended {
    type Root = arith::SubUIExtended;

    fn rewrite(&self, r: &arith::SubUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = Class::of_xlen(rw.ssa().value(r.lhs).ty(), self.xlen).and_then(Class::width) else { return false };
        if w == 1 {
            return false;
        }
        let mut e = Emit::with_xlen(rw, op, self.xlen);
        let (Some(a), Some(b)) = (e.get(r.lhs), e.get(r.rhs)) else { return false };
        let diff = int_op(&mut e, Bin::Sub, w, a, b, None);
        let borrow = e.sltu(a, b);
        Cast::replace(e.rw, op, &[diff, borrow]);
        true
    }
}

/// 全宽乘积的低半与高半（`signed` 为有符号）：与 XLEN 等宽用 `mul` + `mulh[u]`；不到一半宽的乘积放得下，乘完拆；
/// 其余（RV64 上 33..63 位）不做
fn mul_extended(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, signed: bool, lhs: ValueId, rhs: ValueId) -> bool {
    let Some(w) = Class::of_xlen(rw.ssa().value(lhs).ty(), xlen).and_then(Class::width) else { return false };
    if w == 1 || (w != xlen && 2 * w > xlen) {
        return false;
    }
    let mut e = Emit::with_xlen(rw, op, xlen);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let (low, high) = if w == xlen {
        let low = e.mul(a, b);
        let high = if signed { e.v(&riscv::Mulh { rs1: a, rs2: b, ..Default::default() }) } else { e.v(&riscv::Mulhu { rs1: a, rs2: b, ..Default::default() }) };
        (low, high)
    } else if signed {
        let p = e.mul(a, b);
        (e.sext(p, w), e.srai(p, w as u8))
    } else {
        let (za, zb) = (e.zext(a, w), e.zext(b, w));
        let p = e.mul(za, zb);
        let low = e.sext(p, w);
        let h = e.srli(p, w as u8);
        (low, e.sext(h, w))
    };
    Cast::replace(e.rw, op, &[low, high]);
    true
}

/// arith.mulsi_extended
struct MulSIExtended {
    xlen: u32,
}

impl<'a> Rule<'a> for MulSIExtended {
    type Root = arith::MulSIExtended;

    fn rewrite(&self, r: &arith::MulSIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        mul_extended(rw, op, self.xlen, true, r.lhs, r.rhs)
    }
}

/// arith.mului_extended
struct MulUIExtended {
    xlen: u32,
}

impl<'a> Rule<'a> for MulUIExtended {
    type Root = arith::MulUIExtended;

    fn rewrite(&self, r: &arith::MulUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        mul_extended(rw, op, self.xlen, false, r.lhs, r.rhs)
    }
}

/// 登记本文件的规则（寄存器宽 `xlen`）
pub(super) fn register(t: &mut RuleTable, xlen: u32) {

    t.add(Binary::<arith::AddI>::new(Bin::Add, xlen));
    t.add(Binary::<arith::SubI>::new(Bin::Sub, xlen));
    t.add(Binary::<arith::MulI>::new(Bin::Mul, xlen));
    t.add(Binary::<arith::AndI>::new(Bin::And, xlen));
    t.add(Binary::<arith::OrI>::new(Bin::Or, xlen));
    t.add(Binary::<arith::XOrI>::new(Bin::Xor, xlen));
    t.add(Binary::<arith::ShLI>::new(Bin::Shl, xlen));
    t.add(Binary::<arith::ShRUI>::new(Bin::LShr, xlen));
    t.add(Binary::<arith::ShRSI>::new(Bin::AShr, xlen));
    t.add(Binary::<arith::DivSI>::new(Bin::SDiv, xlen));
    t.add(Binary::<arith::DivUI>::new(Bin::UDiv, xlen));
    t.add(Binary::<arith::RemSI>::new(Bin::SRem, xlen));
    t.add(Binary::<arith::RemUI>::new(Bin::URem, xlen));
    t.add(Binary::<index::AddOp>::new(Bin::Add, xlen));
    t.add(Binary::<index::SubOp>::new(Bin::Sub, xlen));
    t.add(Binary::<index::MulOp>::new(Bin::Mul, xlen));
    t.add(Binary::<index::AndOp>::new(Bin::And, xlen));
    t.add(Binary::<index::OrOp>::new(Bin::Or, xlen));
    t.add(Binary::<index::XOrOp>::new(Bin::Xor, xlen));
    t.add(Binary::<index::ShlOp>::new(Bin::Shl, xlen));
    t.add(Binary::<index::ShrUOp>::new(Bin::LShr, xlen));
    t.add(Binary::<index::ShrSOp>::new(Bin::AShr, xlen));
    t.add(Binary::<index::DivSOp>::new(Bin::SDiv, xlen));
    t.add(Binary::<index::DivUOp>::new(Bin::UDiv, xlen));
    t.add(Binary::<index::RemSOp>::new(Bin::SRem, xlen));
    t.add(Binary::<index::RemUOp>::new(Bin::URem, xlen));
    t.add(Expanded::<arith::MinSI>::new(Expand::MinS, xlen));
    t.add(Expanded::<arith::MaxSI>::new(Expand::MaxS, xlen));
    t.add(Expanded::<arith::MinUI>::new(Expand::MinU, xlen));
    t.add(Expanded::<arith::MaxUI>::new(Expand::MaxU, xlen));
    t.add(Expanded::<arith::CeilDivSI>::new(Expand::CeilDivS, xlen));
    t.add(Expanded::<arith::CeilDivUI>::new(Expand::CeilDivU, xlen));
    t.add(Expanded::<arith::FloorDivSI>::new(Expand::FloorDivS, xlen));
    t.add(Expanded::<index::MinSOp>::new(Expand::MinS, xlen));
    t.add(Expanded::<index::MaxSOp>::new(Expand::MaxS, xlen));
    t.add(Expanded::<index::MinUOp>::new(Expand::MinU, xlen));
    t.add(Expanded::<index::MaxUOp>::new(Expand::MaxU, xlen));
    t.add(Expanded::<index::CeilDivSOp>::new(Expand::CeilDivS, xlen));
    t.add(Expanded::<index::CeilDivUOp>::new(Expand::CeilDivU, xlen));
    t.add(Expanded::<index::FloorDivSOp>::new(Expand::FloorDivS, xlen));
    t.add(Resize::<arith::ExtSI>::new(true, xlen));
    t.add(Resize::<arith::ExtUI>::new(false, xlen));
    t.add(Resize::<arith::TruncI>::new(true, xlen));
    t.add(Resize::<arith::IndexCast>::new(true, xlen));
    t.add(Resize::<arith::IndexCastUI>::new(false, xlen));
    t.add(Resize::<index::CastSOp>::new(true, xlen));
    t.add(Resize::<index::CastUOp>::new(false, xlen));
    t.add(CmpI { xlen }).add(IndexCmp { xlen }).add(Select { xlen });
    t.add(Constant { xlen }).add(IndexConstant { xlen }).add(BoolConstant { xlen }).add(SizeOf { xlen });
    t.add(AddUIExtended { xlen }).add(SubUIExtended { xlen }).add(MulSIExtended { xlen }).add(MulUIExtended { xlen });
}
