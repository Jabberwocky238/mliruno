//! arith / index 的整数规则：二元运算、最小最大、向上 / 向下取整的除法、比较、选择、扩展与截断、带溢出位 /
//! 高半部的运算、常量。不是 pass。
//!
//! 能对上 llvm op 的直接用 `llvm_to_riscv` 的部件（[`binary`]、[`icmp`] …，值的约定见那里的 `emit.rs`）；
//! 其余的在这里展开成几条指令：
//! - `min` / `max`：比较后选（[`min_max_value`]）。
//! - `ceildivui`：`a == 0 ? 0 : (a - 1) / b + 1`；`ceildivsi` / `floordivsi`：先截断除，余数不为 0 且两边同号
//!   （异号）时加一（减一）。
//! - `addui_extended` / `subui_extended`：溢出位为 `sum <u a` / `a <u b`（符号扩展的值按无符号比较次序不变）。
//! - `mulsi_extended` / `mului_extended`：与 XLEN 等宽用 `mulh` / `mulhu`；不到一半宽的乘积放得下，乘完拆。

use crate::passes::RvXlen;
use core::marker::PhantomData;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm::ICmpPredicate;
use mlirformat::dialects::{arith, index, riscv};

use super::super::Cast;
use super::super::llvm_to_riscv::{Bin, Class, Emit, binary, constant, extend, fconstant, icmp, int_op, min_max_value, select, truncate};
use crate::{Rewriter, Rule, RuleTable};

/// 二元运算的规则：根是 `T`，运算为 `k`，寄存器宽 `xlen`
struct Binary<T, X> {
    k: Bin,
    _x: core::marker::PhantomData<fn() -> X>,
    _t: PhantomData<fn() -> T>,
}

impl<T, X: RvXlen> Binary<T, X> {
    const fn new(k: Bin) -> Self {
        Self { k, _x: core::marker::PhantomData, _t: PhantomData }
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::AddI, X> {
    type Root = arith::AddI;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::SubI, X> {
    type Root = arith::SubI;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::MulI, X> {
    type Root = arith::MulI;

    fn rewrite(&self, r: &arith::MulI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::AndI, X> {
    type Root = arith::AndI;

    fn rewrite(&self, r: &arith::AndI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::OrI, X> {
    type Root = arith::OrI;

    fn rewrite(&self, r: &arith::OrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::XOrI, X> {
    type Root = arith::XOrI;

    fn rewrite(&self, r: &arith::XOrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::ShLI, X> {
    type Root = arith::ShLI;

    fn rewrite(&self, r: &arith::ShLI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::ShRUI, X> {
    type Root = arith::ShRUI;

    fn rewrite(&self, r: &arith::ShRUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::ShRSI, X> {
    type Root = arith::ShRSI;

    fn rewrite(&self, r: &arith::ShRSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::DivSI, X> {
    type Root = arith::DivSI;

    fn rewrite(&self, r: &arith::DivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::DivUI, X> {
    type Root = arith::DivUI;

    fn rewrite(&self, r: &arith::DivUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::RemSI, X> {
    type Root = arith::RemSI;

    fn rewrite(&self, r: &arith::RemSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<arith::RemUI, X> {
    type Root = arith::RemUI;

    fn rewrite(&self, r: &arith::RemUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::AddOp, X> {
    type Root = index::AddOp;

    fn rewrite(&self, r: &index::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::SubOp, X> {
    type Root = index::SubOp;

    fn rewrite(&self, r: &index::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::MulOp, X> {
    type Root = index::MulOp;

    fn rewrite(&self, r: &index::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::AndOp, X> {
    type Root = index::AndOp;

    fn rewrite(&self, r: &index::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::OrOp, X> {
    type Root = index::OrOp;

    fn rewrite(&self, r: &index::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::XOrOp, X> {
    type Root = index::XOrOp;

    fn rewrite(&self, r: &index::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::ShlOp, X> {
    type Root = index::ShlOp;

    fn rewrite(&self, r: &index::ShlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::ShrUOp, X> {
    type Root = index::ShrUOp;

    fn rewrite(&self, r: &index::ShrUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::ShrSOp, X> {
    type Root = index::ShrSOp;

    fn rewrite(&self, r: &index::ShrSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::DivSOp, X> {
    type Root = index::DivSOp;

    fn rewrite(&self, r: &index::DivSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::DivUOp, X> {
    type Root = index::DivUOp;

    fn rewrite(&self, r: &index::DivUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::RemSOp, X> {
    type Root = index::RemSOp;

    fn rewrite(&self, r: &index::RemSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Binary<index::RemUOp, X> {
    type Root = index::RemUOp;

    fn rewrite(&self, r: &index::RemUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary::<X>(rw, op, self.k, r.lhs, r.rhs)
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
fn expand<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, k: Expand, lhs: ValueId, rhs: ValueId) -> bool {
    let xlen = X::BITS;
    let Some(w) = Class::of_xlen(rw.ssa().value(lhs).ty(), xlen).and_then(Class::width) else { return false };
    if w == 1 {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
    let v = match k {
        Expand::MinS => min_max_value(&mut e, true, false, w, a, b),
        Expand::MaxS => min_max_value(&mut e, true, true, w, a, b),
        Expand::MinU => min_max_value(&mut e, false, false, w, a, b),
        Expand::MaxU => min_max_value(&mut e, false, true, w, a, b),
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
struct Expanded<T, X> {
    k: Expand,
    _x: core::marker::PhantomData<fn() -> X>,
    _t: PhantomData<fn() -> T>,
}

impl<T, X: RvXlen> Expanded<T, X> {
    const fn new(k: Expand) -> Self {
        Self { k, _x: core::marker::PhantomData, _t: PhantomData }
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<arith::MinSI, X> {
    type Root = arith::MinSI;

    fn rewrite(&self, r: &arith::MinSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<arith::MaxSI, X> {
    type Root = arith::MaxSI;

    fn rewrite(&self, r: &arith::MaxSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<arith::MinUI, X> {
    type Root = arith::MinUI;

    fn rewrite(&self, r: &arith::MinUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<arith::MaxUI, X> {
    type Root = arith::MaxUI;

    fn rewrite(&self, r: &arith::MaxUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<arith::CeilDivSI, X> {
    type Root = arith::CeilDivSI;

    fn rewrite(&self, r: &arith::CeilDivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<arith::CeilDivUI, X> {
    type Root = arith::CeilDivUI;

    fn rewrite(&self, r: &arith::CeilDivUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<arith::FloorDivSI, X> {
    type Root = arith::FloorDivSI;

    fn rewrite(&self, r: &arith::FloorDivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<index::MinSOp, X> {
    type Root = index::MinSOp;

    fn rewrite(&self, r: &index::MinSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<index::MaxSOp, X> {
    type Root = index::MaxSOp;

    fn rewrite(&self, r: &index::MaxSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<index::MinUOp, X> {
    type Root = index::MinUOp;

    fn rewrite(&self, r: &index::MinUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<index::MaxUOp, X> {
    type Root = index::MaxUOp;

    fn rewrite(&self, r: &index::MaxUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<index::CeilDivSOp, X> {
    type Root = index::CeilDivSOp;

    fn rewrite(&self, r: &index::CeilDivSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<index::CeilDivUOp, X> {
    type Root = index::CeilDivUOp;

    fn rewrite(&self, r: &index::CeilDivUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Expanded<index::FloorDivSOp, X> {
    type Root = index::FloorDivSOp;

    fn rewrite(&self, r: &index::FloorDivSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        expand::<X>(rw, op, self.k, r.lhs, r.rhs)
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
struct CmpI<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for CmpI<X> {
    type Root = arith::CmpI;

    fn rewrite(&self, r: &arith::CmpI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        icmp::<X>(rw, op, cmpi_predicate(r.predicate), r.lhs, r.rhs)
    }
}

/// index.cmp（同 `arith.cmpi`）
struct IndexCmp<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for IndexCmp<X> {
    type Root = index::CmpOp;

    fn rewrite(&self, r: &index::CmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        icmp::<X>(rw, op, index_predicate(r.pred), r.lhs, r.rhs)
    }
}

/// arith.select（标量条件）
struct Select<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Select<X> {
    type Root = arith::Select;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        select::<X>(rw, op, r.condition, r.true_value, r.false_value, &r.result)
    }
}

// ---- 扩展、截断、常量 ----

/// 整数位宽转换（含 `index`）：变宽时扩展（`signed` 为符号扩展），变窄时截断，等宽不用指令
fn resize<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let xlen = X::BITS;
    let from = Class::of_xlen(rw.ssa().value(arg).ty(), xlen).and_then(Class::width);
    let to = Class::of_xlen(res, xlen).and_then(Class::width);
    match (from, to) {
        (Some(f), Some(t)) if f > t => truncate::<X>(rw, op, arg, res),
        (Some(_), Some(_)) => extend::<X>(rw, op, signed, arg, res),
        _ => false,
    }
}

/// 整数位宽转换的规则：根是 `T`，`signed` 为符号扩展
struct Resize<T, X> {
    signed: bool,
    _x: core::marker::PhantomData<fn() -> X>,
    _t: PhantomData<fn() -> T>,
}

impl<T, X: RvXlen> Resize<T, X> {
    const fn new(signed: bool) -> Self {
        Self { signed, _x: core::marker::PhantomData, _t: PhantomData }
    }
}

impl<'a, X: RvXlen> Rule<'a> for Resize<arith::ExtSI, X> {
    type Root = arith::ExtSI;

    fn rewrite(&self, r: &arith::ExtSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize::<X>(rw, op, self.signed, r.input, &r.out)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Resize<arith::ExtUI, X> {
    type Root = arith::ExtUI;

    fn rewrite(&self, r: &arith::ExtUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize::<X>(rw, op, self.signed, r.input, &r.out)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Resize<arith::TruncI, X> {
    type Root = arith::TruncI;

    fn rewrite(&self, r: &arith::TruncI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize::<X>(rw, op, self.signed, r.input, &r.out)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Resize<arith::IndexCast, X> {
    type Root = arith::IndexCast;

    fn rewrite(&self, r: &arith::IndexCast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize::<X>(rw, op, self.signed, r.input, &r.out)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Resize<arith::IndexCastUI, X> {
    type Root = arith::IndexCastUI;

    fn rewrite(&self, r: &arith::IndexCastUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize::<X>(rw, op, self.signed, r.input, &r.out)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Resize<index::CastSOp, X> {
    type Root = index::CastSOp;

    fn rewrite(&self, r: &index::CastSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize::<X>(rw, op, self.signed, r.input, &r.output)
    }
}

impl<'a, X: RvXlen> Rule<'a> for Resize<index::CastUOp, X> {
    type Root = index::CastUOp;

    fn rewrite(&self, r: &index::CastUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        resize::<X>(rw, op, self.signed, r.input, &r.output)
    }
}

/// arith.constant（整数、布尔、`index`、浮点）
struct Constant<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Constant<X> {
    type Root = arith::Constant;

    fn rewrite(&self, r: &arith::Constant, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        constant::<X>(rw, op, &r.result) || fconstant::<X>(rw, op, &r.value, &r.result)
    }
}

/// index.constant
struct IndexConstant<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for IndexConstant<X> {
    type Root = index::ConstantOp;

    fn rewrite(&self, r: &index::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        constant::<X>(rw, op, &r.result)
    }
}

/// index.bool.constant
struct BoolConstant<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for BoolConstant<X> {
    type Root = index::BoolConstantOp;

    fn rewrite(&self, r: &index::BoolConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        constant::<X>(rw, op, &r.result)
    }
}

/// index.sizeof：`index` 的字节数
struct SizeOf<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SizeOf<X> {
    type Root = index::SizeOfOp;

    fn rewrite(&self, _: &index::SizeOfOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::<X>::new(rw, op);
        let v = e.li(i64::from(X::BITS / 8));
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

// ---- 带溢出位 / 高半部的运算 ----

/// arith.addui_extended：和与进位（`sum <u a`）
struct AddUIExtended<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for AddUIExtended<X> {
    type Root = arith::AddUIExtended;

    fn rewrite(&self, r: &arith::AddUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = Class::of_xlen(rw.ssa().value(r.lhs).ty(), X::BITS).and_then(Class::width) else { return false };
        if w == 1 {
            return false;
        }
        let mut e = Emit::<X>::new(rw, op);
        let (Some(a), Some(b)) = (e.get(r.lhs), e.get(r.rhs)) else { return false };
        let sum = int_op(&mut e, Bin::Add, w, a, b, None);
        let carry = e.sltu(sum, a);
        Cast::replace(e.rw, op, &[sum, carry]);
        true
    }
}

/// arith.subui_extended：差与借位（`a <u b`）
struct SubUIExtended<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SubUIExtended<X> {
    type Root = arith::SubUIExtended;

    fn rewrite(&self, r: &arith::SubUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = Class::of_xlen(rw.ssa().value(r.lhs).ty(), X::BITS).and_then(Class::width) else { return false };
        if w == 1 {
            return false;
        }
        let mut e = Emit::<X>::new(rw, op);
        let (Some(a), Some(b)) = (e.get(r.lhs), e.get(r.rhs)) else { return false };
        let diff = int_op(&mut e, Bin::Sub, w, a, b, None);
        let borrow = e.sltu(a, b);
        Cast::replace(e.rw, op, &[diff, borrow]);
        true
    }
}

/// 全宽乘积的低半与高半（`signed` 为有符号）：与 XLEN 等宽用 `mul` + `mulh[u]`；不到一半宽的乘积放得下，乘完拆；
/// 其余（RV64 上 33..63 位）不做
fn mul_extended<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, lhs: ValueId, rhs: ValueId) -> bool {
    let xlen = X::BITS;
    let Some(w) = Class::of_xlen(rw.ssa().value(lhs).ty(), xlen).and_then(Class::width) else { return false };
    if w == 1 || (w != xlen && 2 * w > xlen) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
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
struct MulSIExtended<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for MulSIExtended<X> {
    type Root = arith::MulSIExtended;

    fn rewrite(&self, r: &arith::MulSIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        mul_extended::<X>(rw, op, true, r.lhs, r.rhs)
    }
}

/// arith.mului_extended
struct MulUIExtended<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for MulUIExtended<X> {
    type Root = arith::MulUIExtended;

    fn rewrite(&self, r: &arith::MulUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        mul_extended::<X>(rw, op, false, r.lhs, r.rhs)
    }
}

/// 登记本文件的规则（寄存器宽 `xlen`）
pub(super) fn register<X: RvXlen>(t: &mut RuleTable) {

    t.add(Binary::<arith::AddI, X>::new(Bin::Add));
    t.add(Binary::<arith::SubI, X>::new(Bin::Sub));
    t.add(Binary::<arith::MulI, X>::new(Bin::Mul));
    t.add(Binary::<arith::AndI, X>::new(Bin::And));
    t.add(Binary::<arith::OrI, X>::new(Bin::Or));
    t.add(Binary::<arith::XOrI, X>::new(Bin::Xor));
    t.add(Binary::<arith::ShLI, X>::new(Bin::Shl));
    t.add(Binary::<arith::ShRUI, X>::new(Bin::LShr));
    t.add(Binary::<arith::ShRSI, X>::new(Bin::AShr));
    t.add(Binary::<arith::DivSI, X>::new(Bin::SDiv));
    t.add(Binary::<arith::DivUI, X>::new(Bin::UDiv));
    t.add(Binary::<arith::RemSI, X>::new(Bin::SRem));
    t.add(Binary::<arith::RemUI, X>::new(Bin::URem));
    t.add(Binary::<index::AddOp, X>::new(Bin::Add));
    t.add(Binary::<index::SubOp, X>::new(Bin::Sub));
    t.add(Binary::<index::MulOp, X>::new(Bin::Mul));
    t.add(Binary::<index::AndOp, X>::new(Bin::And));
    t.add(Binary::<index::OrOp, X>::new(Bin::Or));
    t.add(Binary::<index::XOrOp, X>::new(Bin::Xor));
    t.add(Binary::<index::ShlOp, X>::new(Bin::Shl));
    t.add(Binary::<index::ShrUOp, X>::new(Bin::LShr));
    t.add(Binary::<index::ShrSOp, X>::new(Bin::AShr));
    t.add(Binary::<index::DivSOp, X>::new(Bin::SDiv));
    t.add(Binary::<index::DivUOp, X>::new(Bin::UDiv));
    t.add(Binary::<index::RemSOp, X>::new(Bin::SRem));
    t.add(Binary::<index::RemUOp, X>::new(Bin::URem));
    t.add(Expanded::<arith::MinSI, X>::new(Expand::MinS));
    t.add(Expanded::<arith::MaxSI, X>::new(Expand::MaxS));
    t.add(Expanded::<arith::MinUI, X>::new(Expand::MinU));
    t.add(Expanded::<arith::MaxUI, X>::new(Expand::MaxU));
    t.add(Expanded::<arith::CeilDivSI, X>::new(Expand::CeilDivS));
    t.add(Expanded::<arith::CeilDivUI, X>::new(Expand::CeilDivU));
    t.add(Expanded::<arith::FloorDivSI, X>::new(Expand::FloorDivS));
    t.add(Expanded::<index::MinSOp, X>::new(Expand::MinS));
    t.add(Expanded::<index::MaxSOp, X>::new(Expand::MaxS));
    t.add(Expanded::<index::MinUOp, X>::new(Expand::MinU));
    t.add(Expanded::<index::MaxUOp, X>::new(Expand::MaxU));
    t.add(Expanded::<index::CeilDivSOp, X>::new(Expand::CeilDivS));
    t.add(Expanded::<index::CeilDivUOp, X>::new(Expand::CeilDivU));
    t.add(Expanded::<index::FloorDivSOp, X>::new(Expand::FloorDivS));
    t.add(Resize::<arith::ExtSI, X>::new(true));
    t.add(Resize::<arith::ExtUI, X>::new(false));
    t.add(Resize::<arith::TruncI, X>::new(true));
    t.add(Resize::<arith::IndexCast, X>::new(true));
    t.add(Resize::<arith::IndexCastUI, X>::new(false));
    t.add(Resize::<index::CastSOp, X>::new(true));
    t.add(Resize::<index::CastUOp, X>::new(false));
    t.add(CmpI::<X> { _x: core::marker::PhantomData }).add(IndexCmp::<X> { _x: core::marker::PhantomData }).add(Select::<X> { _x: core::marker::PhantomData });
    t.add(Constant::<X> { _x: core::marker::PhantomData }).add(IndexConstant::<X> { _x: core::marker::PhantomData }).add(BoolConstant::<X> { _x: core::marker::PhantomData }).add(SizeOf::<X> { _x: core::marker::PhantomData });
    t.add(AddUIExtended::<X> { _x: core::marker::PhantomData }).add(SubUIExtended::<X> { _x: core::marker::PhantomData }).add(MulSIExtended::<X> { _x: core::marker::PhantomData }).add(MulUIExtended::<X> { _x: core::marker::PhantomData });
}
