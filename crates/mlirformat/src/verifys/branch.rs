//! 分支类 op 的通用检查（上游 `ControlFlowInterfaces.cpp`：`BranchOpInterface::verifyBranchSuccessorOperands`、
//! `WeightedBranchOpInterface::verifyBranchWeights`），cf、llvm 等共用。上游都是 `emitError()`（不带 op 前缀）。

use alloc::{format, vec::Vec};

use mlircontext::{Attr, BlockId, Context, OpId, StaticSingleAssignment, ValueId};

use super::verify_msg::VerifyMsg;
use crate::{Const, ContextConstraint};

/// `SuccessorOperands(后继, 实参, ..)`：每个后继收到的实参个数与类型同目标块的参数（`verifyBranchSuccessorOperands`）。
/// 后继按写的次序编号（同 op 的第几个后继）；一个后继写 `(dest, operands)`，两个写 `(true_dest, true_operands, false_dest, false_operands)`
pub struct SuccessorOperands;

impl SuccessorOperands {
    fn one(ssa: &StaticSingleAssignment<'_>, k: usize, dest: BlockId, operands: &[ValueId]) -> Result<(), VerifyMsg> {
        let args = ssa.block(dest).args();
        if operands.len() != args.len() {
            return Err(VerifyMsg::plain(format!("branch has {} operands for successor #{k}, but target block has {}", operands.len(), args.len())));
        }
        if let Some(i) = operands.iter().zip(args).position(|(v, a)| ssa.value(*v).ty() != ssa.value(*a).ty()) {
            return Err(VerifyMsg::plain(format!("type mismatch for bb argument #{i} of successor #{k}")));
        }
        Ok(())
    }
}

impl ContextConstraint<(&BlockId, &Vec<ValueId>)> for SuccessorOperands {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (dest, operands): (&BlockId, &Vec<ValueId>)) -> Result<(), VerifyMsg> {
        Self::one(ssa, 0, *dest, operands)
    }
}

impl ContextConstraint<(&BlockId, &Vec<ValueId>, &BlockId, &Vec<ValueId>)> for SuccessorOperands {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (a, xs, b, ys): (&BlockId, &Vec<ValueId>, &BlockId, &Vec<ValueId>)) -> Result<(), VerifyMsg> {
        Self::one(ssa, 0, *a, xs)?;
        Self::one(ssa, 1, *b, ys)
    }
}

/// `BranchWeights(branch_weights)`：有分支权重时个数同后继数、不全为 0（`verifyBranchWeights`）
pub struct BranchWeights;

impl ContextConstraint<(&Option<Attr>,)> for BranchWeights {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (weights,): (&Option<Attr>,)) -> Result<(), VerifyMsg> {
        let Some(w) = weights.and_then(|a| Const::ints_of(ssa.cfg().interners(), a)) else { return Ok(()) };
        if w.is_empty() {
            return Ok(());
        }
        let n = ssa.op(op).successors().len();
        if w.len() != n {
            return Err(VerifyMsg::plain(format!("expects number of branch weights to match number of successors: {} vs {n}", w.len())));
        }
        if w.iter().all(|x| *x == 0) {
            return Err(VerifyMsg::plain("branch weights cannot all be zero"));
        }
        Ok(())
    }
}
