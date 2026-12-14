//! tosa 方言自己的类型 / 属性约束（`TosaTypesBase.td`），写在各 op 的 `traits(..)` 里（SPEC 6.4）。summary 逐字照上游。

use alloc::string::String;

use mlircontext::{Attribute, Dim, FloatKind, ShapedType as _, Signedness, TensorType, Type};

/// `Tosa_Int`：无符号或无符号性整数（不含有符号）
fn int(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { signedness: Signedness::Signless | Signedness::Unsigned, .. })
}

/// 宽 `w` 的无符号性整数
fn int_w(t: &Type<'_>, w: u32) -> bool {
    matches!(t, Type::Integer { signedness: Signedness::Signless, width } if *width == w)
}

/// `Tosa_MXFPValue`：微缩放格式的数据元素（fp8 / fp6 / fp4、mxint8）
fn mxfp_value(t: &Type<'_>) -> bool {
    matches!(t, Type::Float(FloatKind::F8E4M3FN | FloatKind::F8E5M2 | FloatKind::F6E2M3FN | FloatKind::F6E3M2FN | FloatKind::F4E2M1FN))
        || matches!(t, Type::Extended(e) if &*e.name == "tosa.mxint8")
}

/// `Tosa_MXFPScale`：微缩放格式的缩放元素（`f8E8M0FNU`）
fn mxfp_scale(t: &Type<'_>) -> bool {
    matches!(t, Type::Float(FloatKind::F8E8M0FNU))
}

/// `Tosa_AnyNumber`：整数、量化整数、浮点、mxint8、块缩放格式
fn number(t: &Type<'_>) -> bool {
    int(t) || matches!(t, Type::Float(_)) || matches!(t, Type::Extended(e) if e.name.starts_with("quant.") || e.name.starts_with("tosa."))
}

/// 有秩且没有 0 维
fn no_zero_dims(t: &TensorType<'_, '_>) -> bool {
    t.shape().is_some_and(|d| d.iter().all(|x| *x != Dim::Static(0)))
}

/// `TosaTensorOf<[..]>`：有秩没有 0 维、或无秩，元素满足 `elem`
fn tosa_tensor(t: &Type<'_>, elem: fn(&Type<'_>) -> bool) -> bool {
    TensorType::try_from(t).is_ok_and(|x| (x.rank().is_none() || no_zero_dims(&x)) && elem(x.elem()))
}

/// 无秩张量，元素满足 `elem`
fn unranked(t: &Type<'_>, elem: fn(&Type<'_>) -> bool) -> bool {
    TensorType::try_from(t).is_ok_and(|x| x.rank().is_none() && elem(x.elem()))
}

/// 秩是 `ranks` 之一、没有 0 维的张量，元素满足 `elem`
fn ranked_of(t: &Type<'_>, elem: fn(&Type<'_>) -> bool, ranks: &[usize]) -> bool {
    TensorType::try_from(t).is_ok_and(|x| x.rank().is_some_and(|r| ranks.contains(&r)) && no_zero_dims(&x) && elem(x.elem()))
}

/// 秩为 1、各维都是 1 的张量（`TosaScalarTensorOf<.., [1]>`）
fn scalar_of(t: &Type<'_>, elem: fn(&Type<'_>) -> bool) -> bool {
    TensorType::try_from(t).is_ok_and(|x| x.rank() == Some(1) && x.shape().is_some_and(|d| d.iter().all(|v| *v == Dim::Static(1))) && elem(x.elem()))
}

/// 一维张量（`1DTensorOf`，可有 0 维）
fn one_d(t: &Type<'_>, elem: fn(&Type<'_>) -> bool) -> bool {
    TensorType::try_from(t).is_ok_and(|x| x.rank() == Some(1) && elem(x.elem()))
}

/// `!tosa.shape<N>` 的秩
fn shape_rank(t: &Type<'_>) -> Option<usize> {
    let Type::Extended(e) = t else { return None };
    if &*e.name != "tosa.shape" {
        return None;
    }
    e.inner()?.trim().parse().ok()
}

/// 整数 / 向量 / 张量（`Tosa_TypeLike`）里的元素
fn like(t: &Type<'_>, elem: fn(&Type<'_>) -> bool) -> bool {
    match t {
        Type::Shaped(s) if s.kind != mlircontext::ShapedKind::MemRef => elem(&s.elem),
        _ => elem(t),
    }
}

/// 类型约束：名字、summary、判定
macro_rules! tosa_type {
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

tosa_type!(Tosa_Tensor, "tosa-conformant tensor of number values", |t| tosa_tensor(t, number));
tosa_type!(Tosa_I1Tensor, "tosa-conformant tensor of 1-bit signless integer values", |t| tosa_tensor(t, |e| int_w(e, 1)));
tosa_type!(Tosa_FloatTensor, "tosa-conformant tensor of floating-point values", |t| tosa_tensor(t, |e| matches!(e, Type::Float(_))));
tosa_type!(Tosa_Int32Or64Tensor, "tosa-conformant tensor of 32-bit signless integer or 64-bit signless integer values", |t| tosa_tensor(t, |e| int_w(e, 32) || int_w(e, 64)));
tosa_type!(Tosa_TensorAtLeast1D, "tosa-conformant tensor of at least rank 1", |t| unranked(t, number)
    || TensorType::try_from(t).is_ok_and(|x| x.rank().is_some_and(|r| r >= 1) && no_zero_dims(&x) && number(x.elem())));
tosa_type!(Tosa_Tensor1D, "1-d tosa-conformant tensor", |t| unranked(t, number) || ranked_of(t, number, &[1]));
tosa_type!(Tosa_Tensor3D, "3-d tosa-conformant tensor", |t| unranked(t, number) || ranked_of(t, number, &[3]));
tosa_type!(Tosa_Tensor4D, "4-d tosa-conformant tensor", |t| unranked(t, number) || ranked_of(t, number, &[4]));
tosa_type!(Tosa_Tensor5D, "5-d tosa-conformant tensor", |t| unranked(t, number) || ranked_of(t, number, &[5]));
tosa_type!(
    Tosa_ScalarIntOrFloatTensor,
    "tosa-conformant unranked tensor of unsigned integer or signless integer or floating-point values or tosa-conformant scalar tensor of unsigned integer or signless integer or floating-point values",
    |t| {
        let e: fn(&Type<'_>) -> bool = |e| int(e) || matches!(e, Type::Float(_));
        unranked(t, e) || scalar_of(t, e)
    }
);
tosa_type!(
    Tosa_ScalarTensor,
    "tosa-conformant unranked tensor of unsigned integer or signless integer or floating-point values or tosa-conformant scalar tensor of number values",
    |t| unranked(t, |e| int(e) || matches!(e, Type::Float(_))) || scalar_of(t, number)
);
tosa_type!(
    Tosa_ScalarInt32Tensor,
    "tosa-conformant unranked tensor of 32-bit signless integer values or tosa-conformant scalar tensor of 32-bit signless integer values",
    |t| unranked(t, |e| int_w(e, 32)) || scalar_of(t, |e| int_w(e, 32))
);
tosa_type!(
    Tosa_ScalarInt8Tensor,
    "tosa-conformant unranked tensor of 8-bit signless integer values or tosa-conformant scalar tensor of 8-bit signless integer values",
    |t| unranked(t, |e| int_w(e, 8)) || scalar_of(t, |e| int_w(e, 8))
);
tosa_type!(
    Tosa_IndexTensor2D,
    "tosa-conformant unranked tensor of number values or 2D tensor of 32-bit signless integer or 64-bit signless integer values",
    |t| unranked(t, number) || ranked_of(t, |e| int_w(e, 32) || int_w(e, 64), &[2])
);
tosa_type!(Tosa_1DInt8Tensor, "1D tensor of 8-bit signless integer values", |t| one_d(t, |e| int_w(e, 8)));
tosa_type!(Tosa_1DInt16Or32Tensor, "1D tensor of 16-bit signless integer or 32-bit signless integer values", |t| one_d(t, |e| int_w(e, 16) || int_w(e, 32)));
tosa_type!(Tosa_Shape, "Shape with static rank and Index element type", |t| shape_rank(t).is_some());
tosa_type!(Rank2TosaShape, "Tosa shape type of rank 2", |t| shape_rank(t) == Some(2));
tosa_type!(Rank4TosaShape, "Tosa shape type of rank 4", |t| shape_rank(t) == Some(4));
tosa_type!(Tosa_IntLike, "signless-integer-like", |t| like(t, int));
tosa_type!(Tosa_Int8Like, "signless-integer-8-bit-like", |t| like(t, |e| int_w(e, 8)));
tosa_type!(Tosa_MXFPDataTensorAtLeast1D, "tosa-conformant tensor of at least rank 1", |t| unranked(t, mxfp_value)
    || TensorType::try_from(t).is_ok_and(|x| x.rank().is_some_and(|r| r >= 1) && no_zero_dims(&x) && mxfp_value(x.elem())));
tosa_type!(Tosa_MXFPScaleTensorAtLeast1D, "tosa-conformant tensor of at least rank 1", |t| unranked(t, mxfp_scale)
    || TensorType::try_from(t).is_ok_and(|x| x.rank().is_some_and(|r| r >= 1) && no_zero_dims(&x) && mxfp_scale(x.elem())));
tosa_type!(
    Tosa_MXFPDataTensor3D,
    "tosa-conformant unranked tensor of micro-scaling format number values or 3D tensor of micro-scaling format number values",
    |t| unranked(t, mxfp_value) || ranked_of(t, mxfp_value, &[3])
);
tosa_type!(
    Tosa_MXFPScaleTensor3D,
    "tosa-conformant unranked tensor of micro-scaling format scale number values or 3D tensor of micro-scaling format scale number values",
    |t| unranked(t, mxfp_scale) || ranked_of(t, mxfp_scale, &[3])
);
tosa_type!(
    Tosa_MXFPDataTensor4D,
    "tosa-conformant unranked tensor of micro-scaling format number values or 4D tensor of micro-scaling format number values",
    |t| unranked(t, mxfp_value) || ranked_of(t, mxfp_value, &[4])
);
tosa_type!(
    Tosa_MXFPScaleTensor4D,
    "tosa-conformant unranked tensor of micro-scaling format scale number values or 4D tensor of micro-scaling format scale number values",
    |t| unranked(t, mxfp_scale) || ranked_of(t, mxfp_scale, &[4])
);

/// `Tosa_IntOrFloatAttr`：整数属性或浮点属性
#[allow(non_camel_case_types)]
pub struct Tosa_IntOrFloatAttr;

impl crate::AttrConstraint for Tosa_IntOrFloatAttr {
    fn holds(a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Int { .. } | Attribute::Float { .. })
    }

    fn summary() -> String {
        String::from("arbitrary integer attribute or arbitrary float attribute")
    }
}
