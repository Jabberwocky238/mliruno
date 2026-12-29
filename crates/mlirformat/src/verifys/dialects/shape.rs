//! shape 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `Shape.cpp`。报错同上游。

use alloc::string::String;

use mlircontext::{Context, OpId, StaticSingleAssignment, Ty, ValueId, TypeTrait};

use crate::ContextConstraint;
use crate::dialects::shape::{ShapeType, SizeType, ValueShapeType};

/// 有操作数能带错误值（`!shape.size` / `!shape.shape` / `!shape.value_shape`，上游 `isErrorPropagationPossible`）
fn error_propagation_possible(ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
    let ctx = ssa.ctx();
    ssa.op(op).operands().iter().any(|&v| {
        let t = ssa.value(v).ty();
        SizeType::of(t, ctx).is_some() || ShapeType::of(t, ctx).is_some() || ValueShapeType::of(t, ctx).is_some()
    })
}

/// `SizeOrIndex(result)`：有操作数能带错误值时结果须是 `!shape.size`（上游 `verifySizeOrIndexOp`）
pub struct SizeOrIndex;

impl ContextConstraint<(Ty,)> for SizeOrIndex {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (result,): (Ty,)) -> Result<(), String> {
        let ctx = ssa.ctx();
        if error_propagation_possible(ssa, op) && !SizeType::of(result, ctx).is_some() {
            return Err(String::from("if at least one of the operands can hold error values then the result must be of type `size` to propagate them"));
        }
        Ok(())
    }
}

/// `ShapeOrExtentTensor(result)`：有操作数能带错误值时结果须是 `!shape.shape`（上游 `verifyShapeOrExtentTensorOp`）
pub struct ShapeOrExtentTensor;

impl ContextConstraint<(Ty,)> for ShapeOrExtentTensor {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (result,): (Ty,)) -> Result<(), String> {
        let ctx = ssa.ctx();
        if error_propagation_possible(ssa, op) && !ShapeType::of(result, ctx).is_some() {
            return Err(String::from("if at least one of the operands can hold error values then the result must be of type `shape` to propagate them"));
        }
        Ok(())
    }
}

/// `YieldMatchesParent(operands)`：个数与类型同所在 op 的结果（`shape::YieldOp::verify`）
pub struct YieldMatchesParent;

impl ContextConstraint<(&alloc::vec::Vec<ValueId>,)> for YieldMatchesParent {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (operands,): (&alloc::vec::Vec<ValueId>,)) -> Result<(), String> {
        let Some(parent) = ssa.op(op).parent_op() else { return Ok(()) };
        let results = ssa.op(parent).results();
        if results.len() != operands.len() {
            return Err(String::from("number of operands does not match number of results of its parent"));
        }
        if results.iter().zip(operands).any(|(&r, &v)| ssa.value(r).ty() != ssa.value(v).ty()) {
            return Err(String::from("types mismatch between yield op and its parent"));
        }
        Ok(())
    }
}
