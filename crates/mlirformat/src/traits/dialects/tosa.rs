//! tosa 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `TosaTypesBase.td`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, FloatKind, Context, ShapedKind, Signedness, Ty, TypeData, TypeTrait};

use crate::{Const, Constraint, Printer};
use crate::shaped::Shaped;
use crate::traits::type_constraint;
use crate::dialects::quant::UniformQuantized;
use crate::traits::QuantTy;
use crate::dialects::tosa::{BlockScaledType, MXInt8Type, ShapeType};

/// 类型的查询，`traits` 与 `verifys` 里的约束共用
pub(crate) struct TosaTy;

impl TosaTy {
    /// 张量类型的（秩，各维；无秩为 `None`）
    pub(crate) fn tensor_dims(ctx: &Context, t: Ty) -> Option<Option<Vec<Dim>>> {
        let x = Shaped::tensor(t, ctx)?;
        Some(x.shape.map(<[Dim]>::to_vec))
    }

    /// 上游 `verifySameElementTypes`（缺省名字 input / output）
    pub(crate) fn same_elem(ctx: &Context, a: Ty, b: Ty, an: &str, bn: &str) -> Result<(), String> {
        if Shaped::tensor(a, ctx).is_none() {
            return Err(format!("expect shaped tensor for{an}, got {a}", a = Printer::type_text(ctx, a)));
        }
        if Shaped::tensor(b, ctx).is_none() {
            return Err(format!("expect shaped tensor for{bn}, got{b}", b = Printer::type_text(ctx, b)));
        }
        let (Some(x), Some(y)) = (TosaTy::elem_of(ctx, a), TosaTy::elem_of(ctx, b)) else { return Ok(()) };
        let checkable = |t: Ty| matches!(ctx.ty_data(t), TypeData::Integer { .. } | TypeData::Index | TypeData::Float(_)) || UniformQuantized::of(t, ctx).is_some();
        if checkable(x) && checkable(y) && x != y {
            return Err(format!("expect {an} and {bn} to have same element type, got {x} and {y}", x = Printer::type_text(ctx, x), y = Printer::type_text(ctx, y)));
        }
        Ok(())
    }

    /// 张量的元素类型
    pub(crate) fn elem_of(ctx: &Context, t: Ty) -> Option<Ty> {
        Shaped::of(t, ctx).map(|s| s.elem)
    }

    /// `!tosa.shape<N>` 的秩
    pub(crate) fn shape_rank(ctx: &Context, t: Ty) -> Option<usize> {
        usize::try_from(ShapeType::of(t, ctx)?.rank).ok()
    }

    /// 宽 `w` 的无符号性整数
    pub(crate) fn int_w(ctx: &Context, t: Ty, w: u32) -> bool {
        matches!(ctx.ty_data(t), TypeData::Integer { signedness: Signedness::Signless, width } if *width == w)
    }

    /// 上游 `verifyRanksMatch`
    pub(crate) fn ranks_match(ctx: &Context, a: Ty, b: Ty, an: &str, bn: &str) -> Result<(), String> {
        if let (Some(Some(x)), Some(Some(y))) = (TosaTy::tensor_dims(ctx, a), TosaTy::tensor_dims(ctx, b))
            && x.len() != y.len()
        {
            return Err(format!("{an} rank ({}) does not match {bn} rank ({})", x.len(), y.len()));
        }
        Ok(())
    }
}

/// `Tosa_Int`：无符号或无符号性整数（不含有符号）
fn int(ctx: &Context, t: Ty) -> bool {
    matches!(ctx.ty_data(t), TypeData::Integer { signedness: Signedness::Signless | Signedness::Unsigned, .. })
}

/// `Tosa_MXFPValue`：微缩放格式的数据元素（fp8 / fp6 / fp4、mxint8）
fn mxfp_value(ctx: &Context, t: Ty) -> bool {
    matches!(ctx.ty_data(t), TypeData::Float(FloatKind::F8E4M3FN | FloatKind::F8E5M2 | FloatKind::F6E2M3FN | FloatKind::F6E3M2FN | FloatKind::F4E2M1FN))
        || MXInt8Type::of(t, ctx).is_some()
}

/// `Tosa_MXFPScale`：微缩放格式的缩放元素（`f8E8M0FNU`）
fn mxfp_scale(ctx: &Context, t: Ty) -> bool {
    matches!(ctx.ty_data(t), TypeData::Float(FloatKind::F8E8M0FNU))
}

/// `Tosa_AnyNumber`：整数、量化整数、浮点、mxint8、块缩放格式
fn number(ctx: &Context, t: Ty) -> bool {
    int(ctx, t) || matches!(ctx.ty_data(t), TypeData::Float(_)) || QuantTy::quantized(ctx, t) || MXInt8Type::of(t, ctx).is_some() || BlockScaledType::of(t, ctx).is_some()
}

/// 有秩且没有 0 维
fn no_zero_dims(t: &Shaped<'_>) -> bool {
    t.shape.is_some_and(|d| d.iter().all(|x| *x != Dim::Static(0)))
}

/// `TosaTensorOf<[..]>`：有秩没有 0 维、或无秩，元素满足 `elem`
fn tosa_tensor(ctx: &Context, t: Ty, elem: fn(&Context, Ty) -> bool) -> bool {
    Shaped::tensor(t, ctx).is_some_and(|x| (x.rank().is_none() || no_zero_dims(&x)) && elem(ctx, x.elem))
}

/// 无秩张量，元素满足 `elem`
fn unranked(ctx: &Context, t: Ty, elem: fn(&Context, Ty) -> bool) -> bool {
    Shaped::tensor(t, ctx).is_some_and(|x| x.rank().is_none() && elem(ctx, x.elem))
}

/// 秩是 `ranks` 之一、没有 0 维的张量，元素满足 `elem`
fn ranked_of(ctx: &Context, t: Ty, elem: fn(&Context, Ty) -> bool, ranks: &[usize]) -> bool {
    Shaped::tensor(t, ctx).is_some_and(|x| x.rank().is_some_and(|r| ranks.contains(&r)) && no_zero_dims(&x) && elem(ctx, x.elem))
}

/// 秩为 1、各维都是 1 的张量（`TosaScalarTensorOf<.., [1]>`）
fn scalar_of(ctx: &Context, t: Ty, elem: fn(&Context, Ty) -> bool) -> bool {
    Shaped::tensor(t, ctx).is_some_and(|x| x.rank() == Some(1) && x.shape.is_some_and(|d| d.iter().all(|v| *v == Dim::Static(1))) && elem(ctx, x.elem))
}

/// 一维张量（`1DTensorOf`，可有 0 维）
fn one_d(ctx: &Context, t: Ty, elem: fn(&Context, Ty) -> bool) -> bool {
    Shaped::tensor(t, ctx).is_some_and(|x| x.rank() == Some(1) && elem(ctx, x.elem))
}

/// 整数 / 向量 / 张量（`Tosa_TypeLike`）里的元素
fn like(ctx: &Context, t: Ty, elem: fn(&Context, Ty) -> bool) -> bool {
    match Shaped::of(t, ctx) {
        Some(s) if s.kind != ShapedKind::MemRef => elem(ctx, s.elem),
        _ => elem(ctx, t),
    }
}

type_constraint!(Tosa_Tensor, "tosa-conformant tensor of number values", |ctx, t| tosa_tensor(ctx, t, number));

type_constraint!(Tosa_I1Tensor, "tosa-conformant tensor of 1-bit signless integer values", |ctx, t| tosa_tensor(ctx, t, |ctx, e| TosaTy::int_w(ctx, e, 1)));

type_constraint!(Tosa_FloatTensor, "tosa-conformant tensor of floating-point values", |ctx, t| tosa_tensor(ctx, t, |ctx, e| matches!(ctx.ty_data(e), TypeData::Float(_))));

type_constraint!(Tosa_Int32Or64Tensor, "tosa-conformant tensor of 32-bit signless integer or 64-bit signless integer values", |ctx, t| tosa_tensor(ctx, t, |ctx, e| TosaTy::int_w(ctx, e, 32) || TosaTy::int_w(ctx, e, 64)));

type_constraint!(Tosa_TensorAtLeast1D, "tosa-conformant tensor of at least rank 1", |ctx, t| unranked(ctx, t, number)
    || Shaped::tensor(t, ctx).is_some_and(|x| x.rank().is_some_and(|r| r >= 1) && no_zero_dims(&x) && number(ctx, x.elem)));

type_constraint!(Tosa_Tensor1D, "1-d tosa-conformant tensor", |ctx, t| unranked(ctx, t, number) || ranked_of(ctx, t, number, &[1]));

type_constraint!(Tosa_Tensor3D, "3-d tosa-conformant tensor", |ctx, t| unranked(ctx, t, number) || ranked_of(ctx, t, number, &[3]));

type_constraint!(Tosa_Tensor4D, "4-d tosa-conformant tensor", |ctx, t| unranked(ctx, t, number) || ranked_of(ctx, t, number, &[4]));

type_constraint!(Tosa_Tensor5D, "5-d tosa-conformant tensor", |ctx, t| unranked(ctx, t, number) || ranked_of(ctx, t, number, &[5]));

type_constraint!(
    Tosa_ScalarIntOrFloatTensor,
    "tosa-conformant unranked tensor of unsigned integer or signless integer or floating-point values or tosa-conformant scalar tensor of unsigned integer or signless integer or floating-point values",
    |ctx, t| {
        let e: fn(&Context, Ty) -> bool = |ctx, e| int(ctx, e) || matches!(ctx.ty_data(e), TypeData::Float(_));
        unranked(ctx, t, e) || scalar_of(ctx, t, e)
    }
);

type_constraint!(
    Tosa_ScalarTensor,
    "tosa-conformant unranked tensor of unsigned integer or signless integer or floating-point values or tosa-conformant scalar tensor of number values",
    |ctx, t| unranked(ctx, t, |ctx, e| int(ctx, e) || matches!(ctx.ty_data(e), TypeData::Float(_))) || scalar_of(ctx, t, number)
);

type_constraint!(
    Tosa_ScalarInt32Tensor,
    "tosa-conformant unranked tensor of 32-bit signless integer values or tosa-conformant scalar tensor of 32-bit signless integer values",
    |ctx, t| unranked(ctx, t, |ctx, e| TosaTy::int_w(ctx, e, 32)) || scalar_of(ctx, t, |ctx, e| TosaTy::int_w(ctx, e, 32))
);

type_constraint!(
    Tosa_ScalarInt8Tensor,
    "tosa-conformant unranked tensor of 8-bit signless integer values or tosa-conformant scalar tensor of 8-bit signless integer values",
    |ctx, t| unranked(ctx, t, |ctx, e| TosaTy::int_w(ctx, e, 8)) || scalar_of(ctx, t, |ctx, e| TosaTy::int_w(ctx, e, 8))
);

type_constraint!(
    Tosa_IndexTensor2D,
    "tosa-conformant unranked tensor of number values or 2D tensor of 32-bit signless integer or 64-bit signless integer values",
    |ctx, t| unranked(ctx, t, number) || ranked_of(ctx, t, |ctx, e| TosaTy::int_w(ctx, e, 32) || TosaTy::int_w(ctx, e, 64), &[2])
);

type_constraint!(Tosa_1DInt8Tensor, "1D tensor of 8-bit signless integer values", |ctx, t| one_d(ctx, t, |ctx, e| TosaTy::int_w(ctx, e, 8)));

type_constraint!(Tosa_1DInt16Or32Tensor, "1D tensor of 16-bit signless integer or 32-bit signless integer values", |ctx, t| one_d(ctx, t, |ctx, e| TosaTy::int_w(ctx, e, 16) || TosaTy::int_w(ctx, e, 32)));

type_constraint!(Tosa_Shape, "Shape with static rank and Index element type", |ctx, t| TosaTy::shape_rank(ctx, t).is_some());

type_constraint!(Rank2TosaShape, "Tosa shape type of rank 2", |ctx, t| TosaTy::shape_rank(ctx, t) == Some(2));

type_constraint!(Rank4TosaShape, "Tosa shape type of rank 4", |ctx, t| TosaTy::shape_rank(ctx, t) == Some(4));

type_constraint!(Tosa_IntLike, "signless-integer-like", |ctx, t| like(ctx, t, int));

type_constraint!(Tosa_Int8Like, "signless-integer-8-bit-like", |ctx, t| like(ctx, t, |ctx, e| TosaTy::int_w(ctx, e, 8)));

type_constraint!(Tosa_MXFPDataTensorAtLeast1D, "tosa-conformant tensor of at least rank 1", |ctx, t| unranked(ctx, t, mxfp_value)
    || Shaped::tensor(t, ctx).is_some_and(|x| x.rank().is_some_and(|r| r >= 1) && no_zero_dims(&x) && mxfp_value(ctx, x.elem)));

type_constraint!(Tosa_MXFPScaleTensorAtLeast1D, "tosa-conformant tensor of at least rank 1", |ctx, t| unranked(ctx, t, mxfp_scale)
    || Shaped::tensor(t, ctx).is_some_and(|x| x.rank().is_some_and(|r| r >= 1) && no_zero_dims(&x) && mxfp_scale(ctx, x.elem)));

type_constraint!(
    Tosa_MXFPDataTensor3D,
    "tosa-conformant unranked tensor of micro-scaling format number values or 3D tensor of micro-scaling format number values",
    |ctx, t| unranked(ctx, t, mxfp_value) || ranked_of(ctx, t, mxfp_value, &[3])
);

type_constraint!(
    Tosa_MXFPScaleTensor3D,
    "tosa-conformant unranked tensor of micro-scaling format scale number values or 3D tensor of micro-scaling format scale number values",
    |ctx, t| unranked(ctx, t, mxfp_scale) || ranked_of(ctx, t, mxfp_scale, &[3])
);

type_constraint!(
    Tosa_MXFPDataTensor4D,
    "tosa-conformant unranked tensor of micro-scaling format number values or 4D tensor of micro-scaling format number values",
    |ctx, t| unranked(ctx, t, mxfp_value) || ranked_of(ctx, t, mxfp_value, &[4])
);

type_constraint!(
    Tosa_MXFPScaleTensor4D,
    "tosa-conformant unranked tensor of micro-scaling format scale number values or 4D tensor of micro-scaling format scale number values",
    |ctx, t| unranked(ctx, t, mxfp_scale) || ranked_of(ctx, t, mxfp_scale, &[4])
);

/// `Tosa_IntOrFloatAttr`：整数属性或浮点属性
#[allow(non_camel_case_types)]
pub struct Tosa_IntOrFloatAttr;

impl crate::AttrConstraint for Tosa_IntOrFloatAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Int { .. } | AttrData::WideInt { .. } | AttrData::Float { .. })
    }

    fn summary() -> String {
        String::from("arbitrary integer attribute or arbitrary float attribute")
    }
}

/// 上游 `ArrayRef<int64_t>` 进报错的写法：逗号分隔
fn dims_text(ds: &[i64]) -> String {
    ds.iter().map(|d| format!("{d}")).collect::<Vec<_>>().join(", ")
}

/// `ReduceAxis(input, axis, output)`：上游 `verifyReduceOp`（reduce_all / any / max / min / product / sum）
pub struct ReduceAxis;

impl Constraint<(Ty, &Attr, Ty)> for ReduceAxis {
    fn check(ctx: &Context, (input, &axis, output): (Ty, &Attr, Ty)) -> Result<(), String> {
        let Some(axis) = ctx.attr_data(axis).as_i64() else { return Ok(()) };
        if axis < 0 {
            return Err(String::from("reduce axis must not be negative"));
        }
        let in_rank = TosaTy::tensor_dims(ctx, input).flatten().map(|d| d.len() as i64);
        if let Some(r) = in_rank
            && axis >= r
            && (axis != 0 || r != 0)
        {
            return Err(format!("expect input tensor rank ({r}) to be larger than reduce axis ({axis})"));
        }
        if let Some(Some(out)) = TosaTy::tensor_dims(ctx, output) {
            let r = out.len() as i64;
            if in_rank.is_some_and(|i| i != r) {
                return Err(String::from("expect output tensor rank to be equal to input tensor rank"));
            }
            if axis >= r && (axis != 0 || r != 0) {
                return Err(format!("expect output tensor rank ({r}) to be larger than reduce axis ({axis})"));
            }
            if r != 0
                && let Dim::Static(n) = out[axis as usize]
                && n != 1
            {
                return Err(format!("expect reduced dimension size to be 1, got {n}"));
            }
        }
        Ok(())
    }
}

/// `ConstShape(values, output)`（`ConstShapeOp::verify`）
pub struct ConstShape;

impl Constraint<(&Attr, Ty)> for ConstShape {
    fn check(ctx: &Context, (&values, output): (&Attr, Ty)) -> Result<(), String> {
        let AttrData::Builtin { ty: Some(t), .. } = ctx.attr_data(values) else { return Ok(()) };
        let Some(Some(dims)) = TosaTy::tensor_dims(ctx, *t) else { return Ok(()) };
        if dims.len() != 1 {
            return Err(String::from("expect elements in attribute values with rank 1"));
        }
        let count = Shaped::dim_len(&dims[0]);
        let Some(rank) = TosaTy::shape_rank(ctx, output).map(|r| r as i64) else { return Ok(()) };
        if count != rank && (count != 1 || rank != 0) {
            return Err(format!("expect number of elements in attribute values ({count}) to be equal to the rank ({rank}) for the result shape type"));
        }
        Ok(())
    }
}

/// `DimAxis(input1, axis, output)`（`DimOp::verify`）
pub struct DimAxis;

impl Constraint<(Ty, &Attr, Ty)> for DimAxis {
    fn check(ctx: &Context, (input, &axis, output): (Ty, &Attr, Ty)) -> Result<(), String> {
        if TosaTy::shape_rank(ctx, output) != Some(1) {
            return Err(format!("expect output shape type to contain one element, got {output}", output = Printer::type_text(ctx, output)));
        }
        if let Some(Some(d)) = TosaTy::tensor_dims(ctx, input)
            && let Some(a) = ctx.attr_data(axis).as_i64()
            && (a < 0 || a >= d.len() as i64)
        {
            return Err(format!("expect axis to be in the range [0, {}), got {a}", d.len()));
        }
        Ok(())
    }
}

/// `ReverseAxis(input1, axis)`（`ReverseOp::verify`）
pub struct ReverseAxis;

impl Constraint<(Ty, &Attr)> for ReverseAxis {
    fn check(ctx: &Context, (input, &axis): (Ty, &Attr)) -> Result<(), String> {
        let Some(a) = ctx.attr_data(axis).as_i64() else { return Ok(()) };
        if a < 0 {
            return Err(String::from("expected non-negative reverse axis"));
        }
        if let Some(Some(d)) = TosaTy::tensor_dims(ctx, input) {
            let r = d.len() as i64;
            if a >= r && (a != 0 || r != 0) {
                return Err(format!("expect input tensor rank ({r}) to be larger than reverse axis ({a})"));
            }
        }
        Ok(())
    }
}

/// `TableShape(input1, output)`（`TableOp::verify`）
pub struct TableShape;

impl Constraint<(Ty, Ty)> for TableShape {
    fn check(ctx: &Context, (input, output): (Ty, Ty)) -> Result<(), String> {
        let it = input;
        let (Some(Some(i)), Some(Some(o))) = (TosaTy::tensor_dims(ctx, it), TosaTy::tensor_dims(ctx, output)) else { return Ok(()) };
        TosaTy::ranks_match(ctx, it, output, "input", "result")?;
        for (k, (a, b)) in i.iter().zip(&o).enumerate() {
            if let Dim::Static(n) = b
                && Shaped::dim_len(a) != *n
            {
                return Err(format!("dim(result, {k}) = {n} doesn't match dim(input, {k}) = {}", Shaped::dim_len(a)));
            }
        }
        Ok(())
    }
}

/// `SelectTypes(input1, input2, input3, output)`（`SelectOp::verify`）
pub struct SelectTypes;

impl Constraint<(Ty, Ty, Ty, Ty)> for SelectTypes {
    fn check(ctx: &Context, (pred, on_true, on_false, output): (Ty, Ty, Ty, Ty)) -> Result<(), String> {
        TosaTy::same_elem(ctx, on_true, output, "input", "output")?;
        TosaTy::same_elem(ctx, on_false, output, "input", "output")?;
        let pt = pred;
        let Some(e) = TosaTy::elem_of(ctx, pt) else { return Err(format!("expect shaped tensor for input1, got {pt}", pt = Printer::type_text(ctx, pt))) };
        if !TosaTy::int_w(ctx, e, 1) {
            return Err(format!("expect element type of bool for input1, got {e}", e = Printer::type_text(ctx, e)));
        }
        Ok(())
    }
}

/// `ConcatShapeRanks(input, output)`（`ConcatShapeOp::verify`）
pub struct ConcatShapeRanks;

impl Constraint<(&[Ty], Ty)> for ConcatShapeRanks {
    fn check(ctx: &Context, (inputs, output): (&[Ty], Ty)) -> Result<(), String> {
        if inputs.is_empty() {
            return Err(String::from("requires at least one input shape"));
        }
        let ranks: Vec<usize> = inputs.iter().filter_map(|&v| TosaTy::shape_rank(ctx, v)).collect();
        if ranks.contains(&0) {
            return Err(String::from("requires all inputs shapes have a rank greater than 0"));
        }
        let sum: usize = ranks.iter().sum();
        if let Some(r) = TosaTy::shape_rank(ctx, output)
            && r != sum
        {
            return Err(format!("requires output shape rank to be equal to the sum of the input shape ranks ({sum}), got {r}"));
        }
        Ok(())
    }
}

/// `ArgMaxAxis(input, axis, output)`（`ArgMaxOp::verify`）
pub struct ArgMaxAxis;

impl Constraint<(Ty, &Attr, Ty)> for ArgMaxAxis {
    fn check(ctx: &Context, (input, &axis, output): (Ty, &Attr, Ty)) -> Result<(), String> {
        if !TosaTy::elem_of(ctx, output).is_some_and(|e| matches!(ctx.ty_data(e), TypeData::Integer { .. } | TypeData::Index)) {
            return Err(String::from("result tensor is not of integer type"));
        }
        let Some(Some(i)) = TosaTy::tensor_dims(ctx, input) else { return Ok(()) };
        let Some(a) = ctx.attr_data(axis).as_i64() else { return Ok(()) };
        if a < 0 || a >= i.len() as i64 {
            return Err(String::from("specified axis is outside the rank of the tensor"));
        }
        let Some(Some(o)) = TosaTy::tensor_dims(ctx, output) else { return Ok(()) };
        let mut want: Vec<i64> = i.iter().map(Shaped::dim_len).collect();
        want.remove(a as usize);
        let got: Vec<i64> = o.iter().map(Shaped::dim_len).collect();
        let compatible = want.len() == got.len() && want.iter().zip(&got).all(|(x, y)| *x == i64::MIN || *y == i64::MIN || x == y);
        if !compatible {
            return Err(format!("expected output shape '{}', got '{}'", dims_text(&want), dims_text(&got)));
        }
        Ok(())
    }
}

/// `TransposePerms(input1, perms, output)`（`TransposeOp::verify`）
pub struct TransposePerms;

impl Constraint<(Ty, &Attr, Ty)> for TransposePerms {
    fn check(ctx: &Context, (input, &perms, output): (Ty, &Attr, Ty)) -> Result<(), String> {
        let it = input;
        TosaTy::same_elem(ctx, it, output, "input", "output")?;
        let Some(p) = Const::ints_of(ctx, perms) else { return Ok(()) };
        let (i, o) = (TosaTy::tensor_dims(ctx, it).flatten(), TosaTy::tensor_dims(ctx, output).flatten());
        if let Some(i) = &i
            && p.len() != i.len()
        {
            return Err(format!("expected perms attribute to have size {} (input rank) but got size {}", i.len(), p.len()));
        }
        if let (Some(i), Some(o)) = (&i, &o)
            && i.len() != o.len()
        {
            return Err(String::from("expected input tensor rank to equal result tensor rank"));
        }
        if let Some(o) = &o
            && p.len() != o.len()
        {
            return Err(format!("expected perms attribute to have size {} (output rank) but got size {}", o.len(), p.len()));
        }
        let mut seen = alloc::vec![false; p.len()];
        if !p.iter().all(|&s| s >= 0 && (s as usize) < p.len() && !core::mem::replace(&mut seen[s as usize], true)) {
            return Err(String::from("expected valid permutation indices"));
        }
        let (Some(i), Some(o)) = (i, o) else { return Ok(()) };
        let stat = |d: &[Dim]| d.iter().all(|x| matches!(x, Dim::Static(_)));
        if stat(&i) && stat(&o) {
            let n = |d: &[Dim]| d.iter().map(Shaped::dim_len).product::<i64>();
            if n(&i) != n(&o) {
                return Err(format!("expected input1 and output to have same numbers of elements, got {} and {}", n(&i), n(&o)));
            }
        }
        for (k, &pk) in p.iter().enumerate() {
            let (a, b) = (&i[pk as usize], &o[k]);
            if let (Dim::Static(x), Dim::Static(y)) = (a, b)
                && x != y
            {
                return Err(format!("expected output tensor dim {k} to match input dim {pk} with value of {x}"));
            }
        }
        Ok(())
    }
}
