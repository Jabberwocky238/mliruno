//! 一类 op 共有的行为（选指令用）：整数比较（`llvm.icmp` / `arith.cmpi` / `index.cmp`）与条件跳转（`llvm.cond_br` /
//! `cf.cond_br`）与条件选择（`llvm.select` / `arith.select`）。各 op 自己实现，公共选指令按类型列表静态派发查（[`int_compare`]、[`cond_branch_condition`]），
//! 不按某一个源方言的 op 写死。

use mlircontext::{Op, OpId, ValueId};
use StaticSingleAssignment;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::dialects::{arith, cf, index};

/// 整数比较：左边、右边、谓词（llvm 的谓词）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IntCmp {
    pub(crate) lhs: ValueId,
    pub(crate) rhs: ValueId,
    pub(crate) predicate: ICmpPredicate,
}

/// 整数比较的 op
pub(crate) trait IntCompare<'a>: Op {
    fn int_cmp(&self) -> IntCmp;
}

impl IntCompare<'_> for llvm::ICmpOp {
    fn int_cmp(&self) -> IntCmp {
        IntCmp { lhs: self.lhs, rhs: self.rhs, predicate: self.predicate }
    }
}

impl IntCompare<'_> for arith::CmpI {
    fn int_cmp(&self) -> IntCmp {
        let predicate = match self.predicate {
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
        };
        IntCmp { lhs: self.lhs, rhs: self.rhs, predicate }
    }
}

impl IntCompare<'_> for index::CmpOp {
    fn int_cmp(&self) -> IntCmp {
        let predicate = match self.pred {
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
        };
        IntCmp { lhs: self.lhs, rhs: self.rhs, predicate }
    }
}

/// `op` 是整数比较时的比较（按类型列表查）
pub(crate) fn int_compare(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<IntCmp> {
    let o = ssa.op(op);
    if let Some(c) = o.get::<llvm::ICmpOp>() {
        return Some(c.int_cmp());
    }
    if let Some(c) = o.get::<arith::CmpI>() {
        return Some(c.int_cmp());
    }
    o.get::<index::CmpOp>().map(|c| c.int_cmp())
}

/// 条件跳转的 op
pub(crate) trait CondBranch<'a>: Op {
    /// 条件（i1）
    fn condition(&self) -> ValueId;
}

impl CondBranch<'_> for llvm::CondBrOp {
    fn condition(&self) -> ValueId {
        self.condition
    }
}

impl CondBranch<'_> for cf::CondBr {
    fn condition(&self) -> ValueId {
        self.condition
    }
}

/// `op` 是条件跳转时的条件（按类型列表查）
pub(crate) fn cond_branch_condition(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<ValueId> {
    let o = ssa.op(op);
    if let Some(b) = o.get::<llvm::CondBrOp>() {
        return Some(b.condition());
    }
    o.get::<cf::CondBr>().map(|b| b.condition())
}

/// 条件选择：条件、真值、假值、结果类型
#[derive(Debug, Clone)]
pub(crate) struct Choice {
    pub(crate) condition: ValueId,
    pub(crate) true_value: ValueId,
    pub(crate) false_value: ValueId,
    pub(crate) res: Ty,
}

/// 条件选择的 op
pub(crate) trait Choose<'a>: Op {
    fn choice(&self, itn: &mlircontext::Interners) -> Choice;
}

impl Choose<'_> for llvm::SelectOp {
    fn choice(&self, itn: &mlircontext::Interners) -> Choice {
        Choice { condition: self.condition, true_value: self.true_value, false_value: self.false_value, res: itn.legacy_type(self.res).clone() }
    }
}

impl Choose<'_> for arith::Select {
    fn choice(&self, itn: &mlircontext::Interners) -> Choice {
        Choice { condition: self.condition, true_value: self.true_value, false_value: self.false_value, res: itn.legacy_type(self.result).clone() }
    }
}

/// `op` 是条件选择时的选择（按类型列表查）
pub(crate) fn choice(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Choice> {
    let o = ssa.op(op);
    if let Some(s) = o.get::<llvm::SelectOp>() {
        return Some(s.choice(ssa.cfg().interners()));
    }
    o.get::<arith::Select>().map(|s| s.choice(ssa.cfg().interners()))
}
