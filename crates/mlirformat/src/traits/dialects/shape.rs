//! shape 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `Shape.cpp`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::string::String;

use mlircontext::{Attr, AttrData, Context, Ty, TypeData};

use crate::{Body, Constraint};
use crate::shaped::Shaped;
use crate::traits::type_constraint;

/// 类型的查询，`traits` 与 `verifys` 里的约束共用
pub(crate) struct ShapeTy;

impl ShapeTy {
    /// 类型是 `!shape.<name>`
    pub(crate) fn is_shape_type(ctx: &Context, t: Ty, name: &str) -> bool {
        Body::name_ty(ctx, t).and_then(|n| n.strip_prefix("shape.")) == Some(name)
    }
}

/// `AssumingAllInputs(inputs)`：至少一个操作数（`AssumingAllOp::verify`）
pub struct AssumingAllInputs;

impl Constraint<(&[Ty],)> for AssumingAllInputs {
    fn check(_: &Context, (inputs,): (&[Ty],)) -> Result<(), String> {
        if inputs.is_empty() {
            return Err(String::from("no operands specified"));
        }
        Ok(())
    }
}

/// `CstrBroadcastableShapes(shapes)`：至少两个操作数（`CstrBroadcastableOp::verify`）
pub struct CstrBroadcastableShapes;

impl Constraint<(&[Ty],)> for CstrBroadcastableShapes {
    fn check(_: &Context, (shapes,): (&[Ty],)) -> Result<(), String> {
        if shapes.len() < 2 {
            return Err(String::from("required at least 2 input shapes"));
        }
        Ok(())
    }
}

/// 有秩、一维、元素为 `index` 的张量（上游 `Shape_ExtentTensorType`）
fn extent_tensor(ctx: &Context, t: Ty) -> bool {
    Shaped::tensor(t, ctx).is_some_and(|x| x.rank() == Some(1) && x.elem == Ty::INDEX)
}

type_constraint!(Shape_ShapeType, "", |ctx, t| ShapeTy::is_shape_type(ctx, t, "shape"));

type_constraint!(Shape_SizeType, "", |ctx, t| ShapeTy::is_shape_type(ctx, t, "size"));

type_constraint!(Shape_WitnessType, "", |ctx, t| ShapeTy::is_shape_type(ctx, t, "witness"));

type_constraint!(Shape_ValueShapeType, "", |ctx, t| ShapeTy::is_shape_type(ctx, t, "value_shape"));

type_constraint!(Shape_ExtentTensorType, "1D tensor of index values", |ctx, t| extent_tensor(ctx, t));

type_constraint!(Shape_ShapeOrExtentTensorType, "shape or extent tensor", |ctx, t| ShapeTy::is_shape_type(ctx, t, "shape") || extent_tensor(ctx, t));

type_constraint!(Shape_SizeOrIndexType, "size or index", |ctx, t| ShapeTy::is_shape_type(ctx, t, "size") || t == Ty::INDEX);

type_constraint!(Shape_ShapeOrSizeType, "shape or size", |ctx, t| ShapeTy::is_shape_type(ctx, t, "shape") || ShapeTy::is_shape_type(ctx, t, "size"));

type_constraint!(Shape_AnyShapeOrSizeType, "any shape or size", |ctx, t| ShapeTy::is_shape_type(ctx, t, "shape") || ShapeTy::is_shape_type(ctx, t, "size") || extent_tensor(ctx, t) || t == Ty::INDEX);

type_constraint!(IndexTensor, "tensor of index values", |ctx, t| Shaped::tensor(t, ctx).is_some_and(|x| x.elem == Ty::INDEX));

type_constraint!(ShapedOrValueShape, "shaped of any non-token type values or ", |ctx, t| Shaped::of(t, ctx).is_some() || ShapeTy::is_shape_type(ctx, t, "value_shape"));

type_constraint!(ValueAsShapeArg, "1D tensor of integer or index values or ", |ctx, t| {
    Shaped::tensor(t, ctx).is_some_and(|x| x.rank() == Some(1) && matches!(ctx.ty_data(x.elem), TypeData::Integer { .. } | TypeData::Index)) || ShapeTy::is_shape_type(ctx, t, "value_shape")
});

/// `IndexElementsAttr`：元素为 `index` 的 dense 属性
pub struct IndexElementsAttr;

impl crate::AttrConstraint for IndexElementsAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        match ctx.attr_data(a) {
            AttrData::Builtin { name, ty: Some(t), .. } if ctx.sym_str(*name) == "dense" => {
                Shaped::tensor(*t, ctx).is_some_and(|x| x.elem == Ty::INDEX)
            }
            _ => false,
        }
    }

    fn summary() -> String {
        String::from("index elements attribute")
    }
}
