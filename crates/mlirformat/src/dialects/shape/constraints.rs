//! shape 方言自己的结构约束（`Shape.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4）。报错同上游。

use alloc::string::String;

use mlircontext::{Context, OpId, ShapedType as _, Type, ValueId};

use crate::{Constraint, SsaCfg};

/// 类型是 `!shape.<name>`
fn is_shape_type(t: &Type<'_>, name: &str) -> bool {
    matches!(t, Type::Extended(e) if e.name.strip_prefix("shape.") == Some(name))
}

/// 有操作数能带错误值（`!shape.size` / `!shape.shape` / `!shape.value_shape`，上游 `isErrorPropagationPossible`）
fn error_propagation_possible(ssa: &SsaCfg<'_>, op: OpId) -> bool {
    ssa.op(op).operands().iter().any(|&v| ["size", "shape", "value_shape"].iter().any(|n| is_shape_type(ssa.value(v).ty(), n)))
}

/// `SizeOrIndex(result)`：有操作数能带错误值时结果须是 `!shape.size`（上游 `verifySizeOrIndexOp`）
pub struct SizeOrIndex;

impl Constraint<(&Type<'static>,)> for SizeOrIndex {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (result,): (&Type<'static>,)) -> Result<(), String> {
        if error_propagation_possible(ssa, op) && !is_shape_type(result, "size") {
            return Err(String::from("if at least one of the operands can hold error values then the result must be of type `size` to propagate them"));
        }
        Ok(())
    }
}

/// `ShapeOrExtentTensor(result)`：有操作数能带错误值时结果须是 `!shape.shape`（上游 `verifyShapeOrExtentTensorOp`）
pub struct ShapeOrExtentTensor;

impl Constraint<(&Type<'static>,)> for ShapeOrExtentTensor {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (result,): (&Type<'static>,)) -> Result<(), String> {
        if error_propagation_possible(ssa, op) && !is_shape_type(result, "shape") {
            return Err(String::from("if at least one of the operands can hold error values then the result must be of type `shape` to propagate them"));
        }
        Ok(())
    }
}

/// `AssumingAllInputs(inputs)`：至少一个操作数（`AssumingAllOp::verify`）
pub struct AssumingAllInputs;

impl Constraint<(&alloc::vec::Vec<ValueId>,)> for AssumingAllInputs {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (inputs,): (&alloc::vec::Vec<ValueId>,)) -> Result<(), String> {
        if inputs.is_empty() {
            return Err(String::from("no operands specified"));
        }
        Ok(())
    }
}

/// `CstrBroadcastableShapes(shapes)`：至少两个操作数（`CstrBroadcastableOp::verify`）
pub struct CstrBroadcastableShapes;

impl Constraint<(&alloc::vec::Vec<ValueId>,)> for CstrBroadcastableShapes {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (shapes,): (&alloc::vec::Vec<ValueId>,)) -> Result<(), String> {
        if shapes.len() < 2 {
            return Err(String::from("required at least 2 input shapes"));
        }
        Ok(())
    }
}

/// `YieldMatchesParent(operands)`：个数与类型同所在 op 的结果（`shape::YieldOp::verify`）
pub struct YieldMatchesParent;

impl Constraint<(&alloc::vec::Vec<ValueId>,)> for YieldMatchesParent {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (operands,): (&alloc::vec::Vec<ValueId>,)) -> Result<(), String> {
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
fn extent_tensor(t: &Type<'_>) -> bool {
    mlircontext::TensorType::try_from(t).is_ok_and(|x| x.rank() == Some(1) && *x.elem() == Type::Index)
}

/// shape 方言的类型约束：上游这几个 TypeDef 的 summary 为空，报错里就是空的（"must be , but got .."）
macro_rules! shape_type {
    ($name:ident, $summary:literal, |$t:ident| $holds:expr) => {
        #[allow(non_camel_case_types)]
        pub struct $name;

        impl crate::TypeConstraint for $name {
            fn holds($t: &Type<'_>) -> bool {
                $holds
            }

            fn summary() -> String {
                String::from($summary)
            }
        }
    };
}

shape_type!(Shape_ShapeType, "", |t| is_shape_type(t, "shape"));
shape_type!(Shape_SizeType, "", |t| is_shape_type(t, "size"));
shape_type!(Shape_WitnessType, "", |t| is_shape_type(t, "witness"));
shape_type!(Shape_ValueShapeType, "", |t| is_shape_type(t, "value_shape"));
shape_type!(Shape_ExtentTensorType, "1D tensor of index values", |t| extent_tensor(t));
shape_type!(Shape_ShapeOrExtentTensorType, "shape or extent tensor", |t| is_shape_type(t, "shape") || extent_tensor(t));
shape_type!(Shape_SizeOrIndexType, "size or index", |t| is_shape_type(t, "size") || *t == Type::Index);
shape_type!(Shape_ShapeOrSizeType, "shape or size", |t| is_shape_type(t, "shape") || is_shape_type(t, "size"));
shape_type!(Shape_AnyShapeOrSizeType, "any shape or size", |t| is_shape_type(t, "shape") || is_shape_type(t, "size") || extent_tensor(t) || *t == Type::Index);
shape_type!(IndexTensor, "tensor of index values", |t| mlircontext::TensorType::try_from(t).is_ok_and(|x| *x.elem() == Type::Index));
shape_type!(AnyShaped, "shaped of any non-token type values", |t| matches!(t, Type::Shaped(_)));
shape_type!(ShapedOrValueShape, "shaped of any non-token type values or ", |t| matches!(t, Type::Shaped(_)) || is_shape_type(t, "value_shape"));
shape_type!(ValueAsShapeArg, "1D tensor of integer or index values or ", |t| {
    mlircontext::TensorType::try_from(t).is_ok_and(|x| x.rank() == Some(1) && matches!(x.elem(), Type::Integer { .. } | Type::Index)) || is_shape_type(t, "value_shape")
});

/// `IndexElementsAttr`：元素为 `index` 的 dense 属性
pub struct IndexElementsAttr;

impl crate::AttrConstraint for IndexElementsAttr {
    fn holds(a: &mlircontext::Attribute<'_>) -> bool {
        match a {
            mlircontext::Attribute::Builtin { name, ty: Some(t), .. } if &**name == "dense" => {
                mlircontext::TensorType::try_from(t).is_ok_and(|x| *x.elem() == Type::Index)
            }
            _ => false,
        }
    }

    fn summary() -> String {
        String::from("index elements attribute")
    }
}
