//! 一类 op 共有的行为（选指令用）：整数比较（`llvm.icmp` / `arith.cmpi` / `index.cmp`）与条件跳转（`llvm.cond_br` /
//! `cf.cond_br`）。各 op 自己实现，公共选指令按类型列表静态派发查（[`int_compare`]、[`cond_branch_condition`]），
//! 不按某一个源方言的 op 写死。

use mlircontext::{Op, OpId, ValueId};
use mlirformat::SsaCfg;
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
pub(crate) trait IntCompare<'a>: Op<'a> {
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
pub(crate) fn int_compare(ssa: &SsaCfg<'_>, op: OpId) -> Option<IntCmp> {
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
pub(crate) trait CondBranch<'a>: Op<'a> {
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
pub(crate) fn cond_branch_condition(ssa: &SsaCfg<'_>, op: OpId) -> Option<ValueId> {
    let o = ssa.op(op);
    if let Some(b) = o.get::<llvm::CondBrOp>() {
        return Some(b.condition());
    }
    o.get::<cf::CondBr>().map(|b| b.condition())
}
