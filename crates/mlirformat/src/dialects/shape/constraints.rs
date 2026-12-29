//! shape 方言自己的结构约束（`Shape.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4）。报错同上游。

use crate::shaped::{Shaped, dialect_type};
use crate::traits::type_constraint;
use alloc::string::String;

use mlircontext::{Attr, AttrData, Context, Interners, OpId, StaticSingleAssignment, Ty, TypeData, ValueId};

use crate::{Constraint, ContextConstraint};

/// 类型是 `!shape.<name>`
fn is_shape_type(itn: &Interners, t: Ty, name: &str) -> bool {
    dialect_type(itn, t).and_then(|n| n.strip_prefix("shape.")) == Some(name)
}

/// 有操作数能带错误值（`!shape.size` / `!shape.shape` / `!shape.value_shape`，上游 `isErrorPropagationPossible`）
fn error_propagation_possible(ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
    let itn = ssa.cfg().interners();
    ssa.op(op).operands().iter().any(|&v| ["size", "shape", "value_shape"].iter().any(|n| is_shape_type(itn, ssa.value(v).ty(), n)))
}

/// `SizeOrIndex(result)`：有操作数能带错误值时结果须是 `!shape.size`（上游 `verifySizeOrIndexOp`）
pub struct SizeOrIndex;

impl ContextConstraint<(Ty,)> for SizeOrIndex {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (result,): (Ty,)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        if error_propagation_possible(ssa, op) && !is_shape_type(itn, result, "size") {
            return Err(String::from("if at least one of the operands can hold error values then the result must be of type `size` to propagate them"));
        }
        Ok(())
    }
}

/// `ShapeOrExtentTensor(result)`：有操作数能带错误值时结果须是 `!shape.shape`（上游 `verifyShapeOrExtentTensorOp`）
pub struct ShapeOrExtentTensor;

impl ContextConstraint<(Ty,)> for ShapeOrExtentTensor {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (result,): (Ty,)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        if error_propagation_possible(ssa, op) && !is_shape_type(itn, result, "shape") {
            return Err(String::from("if at least one of the operands can hold error values then the result must be of type `shape` to propagate them"));
        }
        Ok(())
    }
}

/// `AssumingAllInputs(inputs)`：至少一个操作数（`AssumingAllOp::verify`）
pub struct AssumingAllInputs;

impl Constraint<(&[Ty],)> for AssumingAllInputs {
    fn check(_: &Interners, (inputs,): (&[Ty],)) -> Result<(), String> {
        if inputs.is_empty() {
            return Err(String::from("no operands specified"));
        }
        Ok(())
    }
}

/// `CstrBroadcastableShapes(shapes)`：至少两个操作数（`CstrBroadcastableOp::verify`）
pub struct CstrBroadcastableShapes;

impl Constraint<(&[Ty],)> for CstrBroadcastableShapes {
    fn check(_: &Interners, (shapes,): (&[Ty],)) -> Result<(), String> {
        if shapes.len() < 2 {
            return Err(String::from("required at least 2 input shapes"));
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

/// 有秩、一维、元素为 `index` 的张量（上游 `Shape_ExtentTensorType`）
fn extent_tensor(itn: &Interners, t: Ty) -> bool {
    Shaped::tensor(t, itn).is_some_and(|x| x.rank() == Some(1) && x.elem == Ty::INDEX)
}

type_constraint!(Shape_ShapeType, "", |itn, t| is_shape_type(itn, t, "shape"));
type_constraint!(Shape_SizeType, "", |itn, t| is_shape_type(itn, t, "size"));
type_constraint!(Shape_WitnessType, "", |itn, t| is_shape_type(itn, t, "witness"));
type_constraint!(Shape_ValueShapeType, "", |itn, t| is_shape_type(itn, t, "value_shape"));
type_constraint!(Shape_ExtentTensorType, "1D tensor of index values", |itn, t| extent_tensor(itn, t));
type_constraint!(Shape_ShapeOrExtentTensorType, "shape or extent tensor", |itn, t| is_shape_type(itn, t, "shape") || extent_tensor(itn, t));
type_constraint!(Shape_SizeOrIndexType, "size or index", |itn, t| is_shape_type(itn, t, "size") || t == Ty::INDEX);
type_constraint!(Shape_ShapeOrSizeType, "shape or size", |itn, t| is_shape_type(itn, t, "shape") || is_shape_type(itn, t, "size"));
type_constraint!(Shape_AnyShapeOrSizeType, "any shape or size", |itn, t| is_shape_type(itn, t, "shape") || is_shape_type(itn, t, "size") || extent_tensor(itn, t) || t == Ty::INDEX);
type_constraint!(IndexTensor, "tensor of index values", |itn, t| Shaped::tensor(t, itn).is_some_and(|x| x.elem == Ty::INDEX));
type_constraint!(ShapedOrValueShape, "shaped of any non-token type values or ", |itn, t| Shaped::of(t, itn).is_some() || is_shape_type(itn, t, "value_shape"));
type_constraint!(ValueAsShapeArg, "1D tensor of integer or index values or ", |itn, t| {
    Shaped::tensor(t, itn).is_some_and(|x| x.rank() == Some(1) && matches!(itn.ty_data(x.elem), TypeData::Integer { .. } | TypeData::Index)) || is_shape_type(itn, t, "value_shape")
});

/// `IndexElementsAttr`：元素为 `index` 的 dense 属性
pub struct IndexElementsAttr;

impl crate::AttrConstraint for IndexElementsAttr {
    fn holds(itn: &Interners, a: Attr) -> bool {
        match itn.attr_data(a) {
            AttrData::Builtin { name, ty: Some(t), .. } if itn.sym_str(*name) == "dense" => {
                Shaped::tensor(*t, itn).is_some_and(|x| x.elem == Ty::INDEX)
            }
            _ => false,
        }
    }

    fn summary() -> String {
        String::from("index elements attribute")
    }
}
