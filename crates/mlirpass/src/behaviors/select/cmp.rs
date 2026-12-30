//! 一类 op 共有的行为（选指令用）：整数比较（`llvm.icmp` / `arith.cmpi` / `index.cmp`）与条件跳转（`llvm.cond_br` /
//! `cf.cond_br`）与条件选择（`llvm.select` / `arith.select`）。各 op 自己实现，公共选指令按类型列表静态派发查（[`int_compare`]、[`cond_branch_condition`]），
//! 不按某一个源方言的 op 写死。

use mlircontext::{Op, OpId, ValueId, Context, Ty};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::dialects::{arith, cf, index};

use crate::behaviors::CmpPred;

/// 整数比较：左边、右边、谓词（llvm 的谓词）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IntCmp {
    pub(crate) lhs: ValueId,
    pub(crate) rhs: ValueId,
    pub(crate) predicate: ICmpPredicate,
}

impl From<CmpPred> for ICmpPredicate {
    fn from(p: CmpPred) -> Self {
        match p {
            CmpPred::Eq => Self::Eq,
            CmpPred::Ne => Self::Ne,
            CmpPred::Slt => Self::Slt,
            CmpPred::Sle => Self::Sle,
            CmpPred::Sgt => Self::Sgt,
            CmpPred::Sge => Self::Sge,
            CmpPred::Ult => Self::Ult,
            CmpPred::Ule => Self::Ule,
            CmpPred::Ugt => Self::Ugt,
            CmpPred::Uge => Self::Uge,
        }
    }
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
        IntCmp { lhs: self.lhs, rhs: self.rhs, predicate: CmpPred::from(self.predicate).into() }
    }
}

impl IntCompare<'_> for index::CmpOp {
    fn int_cmp(&self) -> IntCmp {
        IntCmp { lhs: self.lhs, rhs: self.rhs, predicate: CmpPred::from(self.pred).into() }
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
    fn choice(&self, ctx: &Context) -> Choice;
}

impl Choose<'_> for llvm::SelectOp {
    fn choice(&self, _: &Context) -> Choice {
        Choice { condition: self.condition, true_value: self.true_value, false_value: self.false_value, res: self.res }
    }
}

impl Choose<'_> for arith::Select {
    fn choice(&self, _: &Context) -> Choice {
        Choice { condition: self.condition, true_value: self.true_value, false_value: self.false_value, res: self.result }
    }
}

/// `op` 是条件选择时的选择（按类型列表查）
pub(crate) fn choice(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Choice> {
    let o = ssa.op(op);
    if let Some(s) = o.get::<llvm::SelectOp>() {
        return Some(s.choice(ssa.ctx()));
    }
    o.get::<arith::Select>().map(|s| s.choice(ssa.ctx()))
}

/// 有符号谓词换成无符号的，其余原样
pub(crate) fn unsigned_predicate(p: ICmpPredicate) -> ICmpPredicate {
    match p {
        ICmpPredicate::Slt => ICmpPredicate::Ult,
        ICmpPredicate::Sle => ICmpPredicate::Ule,
        ICmpPredicate::Sgt => ICmpPredicate::Ugt,
        ICmpPredicate::Sge => ICmpPredicate::Uge,
        p => p,
    }
}
