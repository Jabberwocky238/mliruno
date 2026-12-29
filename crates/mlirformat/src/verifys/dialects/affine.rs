//! affine 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `AffineOps.cpp`。报错同上游。

use alloc::vec::Vec;

use mlircontext::{Context, OpId, StaticSingleAssignment, ValueId};

use crate::{ContextConstraint, VerifyMsg};
use crate::dialects::affine::{ForOp, IfOp, ParallelOp};

/// `affine.yield`：父 op 是 affine.if / for / parallel，个数、类型同父 op 的结果
pub struct YieldParent;

impl ContextConstraint<(&Vec<ValueId>,)> for YieldParent {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), VerifyMsg> {
        let Some(p) = ssa.op(op).parent_op() else { return Ok(()) };
        let parent = ssa.op(p);
        if !(parent.is::<ParallelOp>() || parent.is::<IfOp>() || parent.is::<ForOp>()) {
            return Err(VerifyMsg::from("only terminates affine.if/for/parallel regions"));
        }
        let results = parent.results();
        if results.len() != operands.len() {
            return Err(VerifyMsg::from("parent of yield must have same number of results as the yield operands"));
        }
        if results.iter().zip(operands).any(|(&r, &v)| ssa.value(r).ty() != ssa.value(v).ty()) {
            return Err(VerifyMsg::from("types mismatch between yield op and its parent"));
        }
        Ok(())
    }
}
