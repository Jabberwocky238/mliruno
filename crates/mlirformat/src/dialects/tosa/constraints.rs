//! tosa 方言自己的类型 / 属性约束（`TosaTypesBase.td`），写在各 op 的 `traits(..)` 里（SPEC 6.4）。summary 逐字照上游。

use alloc::string::String;

use mlircontext::{Attribute, Dim, FloatKind, IntoStatic as _, ShapedType as _, Signedness, TensorType, Type};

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

// ---- 上游手写的 verify()（`TosaOps.cpp`） ----

use alloc::format;
use alloc::vec::Vec;

use mlircontext::{Context, OpId, ValueId};

use crate::{Constraint, SsaCfg};

/// 张量类型的（秩，各维；无秩为 `None`）
fn tensor_dims(t: &Type<'_>) -> Option<Option<Vec<Dim>>> {
    let x = TensorType::try_from(t).ok()?;
    Some(x.shape().map(<[Dim]>::to_vec))
}

/// 张量的元素类型
fn elem_of<'t>(t: &'t Type<'_>) -> Option<&'t Type<'t>> {
    match t {
        Type::Shaped(s) => Some(&s.elem),
        _ => None,
    }
}

/// 维的整数（动态为上游 `ShapedType::kDynamic`，即 i64 最小值）
fn dim_i64(d: &Dim) -> i64 {
    match d {
        Dim::Static(n) | Dim::Scalable(n) => *n,
        Dim::Dynamic => i64::MIN,
    }
}

/// 上游 `ArrayRef<int64_t>` 进报错的写法：逗号分隔
fn dims_text(ds: &[i64]) -> String {
    ds.iter().map(|d| format!("{d}")).collect::<Vec<_>>().join(", ")
}

/// 上游 `verifyRanksMatch`
fn ranks_match(a: &Type<'_>, b: &Type<'_>, an: &str, bn: &str) -> Result<(), String> {
    if let (Some(Some(x)), Some(Some(y))) = (tensor_dims(a), tensor_dims(b))
        && x.len() != y.len()
    {
        return Err(format!("{an} rank ({}) does not match {bn} rank ({})", x.len(), y.len()));
    }
    Ok(())
}

/// 上游 `verifySameElementTypes`（缺省名字 input / output）
fn same_elem(a: &Type<'_>, b: &Type<'_>, an: &str, bn: &str) -> Result<(), String> {
    if TensorType::try_from(a).is_err() {
        return Err(format!("expect shaped tensor for{an}, got {a}"));
    }
    if TensorType::try_from(b).is_err() {
        return Err(format!("expect shaped tensor for{bn}, got{b}"));
    }
    let (Some(x), Some(y)) = (elem_of(a), elem_of(b)) else { return Ok(()) };
    let checkable = |t: &Type<'_>| matches!(t, Type::Integer { .. } | Type::Index | Type::Float(_)) || matches!(t, Type::Extended(e) if e.name.starts_with("quant.uniform"));
    if checkable(x) && checkable(y) && x != y {
        return Err(format!("expect {an} and {bn} to have same element type, got {x} and {y}"));
    }
    Ok(())
}

/// `ReduceAxis(input, axis, output)`：上游 `verifyReduceOp`（reduce_all / any / max / min / product / sum）
pub struct ReduceAxis;

impl Constraint<(&ValueId, &Attribute<'static>, &Type<'static>)> for ReduceAxis {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, axis, output): (&ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let Some(axis) = axis.as_i64() else { return Ok(()) };
        if axis < 0 {
            return Err(String::from("reduce axis must not be negative"));
        }
        let in_rank = tensor_dims(ssa.value(*input).ty()).flatten().map(|d| d.len() as i64);
        if let Some(r) = in_rank
            && axis >= r
            && (axis != 0 || r != 0)
        {
            return Err(format!("expect input tensor rank ({r}) to be larger than reduce axis ({axis})"));
        }
        if let Some(Some(out)) = tensor_dims(output) {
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

impl Constraint<(&Attribute<'static>, &Type<'static>)> for ConstShape {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (values, output): (&Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let Attribute::Builtin { ty: Some(t), .. } = values else { return Ok(()) };
        let Some(Some(dims)) = tensor_dims(t) else { return Ok(()) };
        if dims.len() != 1 {
            return Err(String::from("expect elements in attribute values with rank 1"));
        }
        let count = dim_i64(&dims[0]);
        let Some(rank) = shape_rank(output).map(|r| r as i64) else { return Ok(()) };
        if count != rank && (count != 1 || rank != 0) {
            return Err(format!("expect number of elements in attribute values ({count}) to be equal to the rank ({rank}) for the result shape type"));
        }
        Ok(())
    }
}

/// `DimAxis(input1, axis, output)`（`DimOp::verify`）
pub struct DimAxis;

impl Constraint<(&ValueId, &Attribute<'static>, &Type<'static>)> for DimAxis {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, axis, output): (&ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        if shape_rank(output) != Some(1) {
            return Err(format!("expect output shape type to contain one element, got {output}"));
        }
        if let Some(Some(d)) = tensor_dims(ssa.value(*input).ty())
            && let Some(a) = axis.as_i64()
            && (a < 0 || a >= d.len() as i64)
        {
            return Err(format!("expect axis to be in the range [0, {}), got {a}", d.len()));
        }
        Ok(())
    }
}

/// `ReverseAxis(input1, axis)`（`ReverseOp::verify`）
pub struct ReverseAxis;

impl Constraint<(&ValueId, &Attribute<'static>)> for ReverseAxis {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, axis): (&ValueId, &Attribute<'static>)) -> Result<(), String> {
        let Some(a) = axis.as_i64() else { return Ok(()) };
        if a < 0 {
            return Err(String::from("expected non-negative reverse axis"));
        }
        if let Some(Some(d)) = tensor_dims(ssa.value(*input).ty()) {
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

impl Constraint<(&ValueId, &Type<'static>)> for TableShape {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, output): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let it = ssa.value(*input).ty();
        let (Some(Some(i)), Some(Some(o))) = (tensor_dims(it), tensor_dims(output)) else { return Ok(()) };
        ranks_match(it, output, "input", "result")?;
        for (k, (a, b)) in i.iter().zip(&o).enumerate() {
            if let Dim::Static(n) = b
                && dim_i64(a) != *n
            {
                return Err(format!("dim(result, {k}) = {n} doesn't match dim(input, {k}) = {}", dim_i64(a)));
            }
        }
        Ok(())
    }
}

/// `SelectTypes(input1, input2, input3, output)`（`SelectOp::verify`）
pub struct SelectTypes;

impl Constraint<(&ValueId, &ValueId, &ValueId, &Type<'static>)> for SelectTypes {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (pred, on_true, on_false, output): (&ValueId, &ValueId, &ValueId, &Type<'static>)) -> Result<(), String> {
        same_elem(ssa.value(*on_true).ty(), output, "input", "output")?;
        same_elem(ssa.value(*on_false).ty(), output, "input", "output")?;
        let pt = ssa.value(*pred).ty();
        let Some(e) = elem_of(pt) else { return Err(format!("expect shaped tensor for input1, got {pt}")) };
        if !int_w(e, 1) {
            return Err(format!("expect element type of bool for input1, got {e}"));
        }
        Ok(())
    }
}

/// `ConcatShapeRanks(input, output)`（`ConcatShapeOp::verify`）
pub struct ConcatShapeRanks;

impl Constraint<(&Vec<ValueId>, &Type<'static>)> for ConcatShapeRanks {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (inputs, output): (&Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        if inputs.is_empty() {
            return Err(String::from("requires at least one input shape"));
        }
        let ranks: Vec<usize> = inputs.iter().filter_map(|&v| shape_rank(ssa.value(v).ty())).collect();
        if ranks.contains(&0) {
            return Err(String::from("requires all inputs shapes have a rank greater than 0"));
        }
        let sum: usize = ranks.iter().sum();
        if let Some(r) = shape_rank(output)
            && r != sum
        {
            return Err(format!("requires output shape rank to be equal to the sum of the input shape ranks ({sum}), got {r}"));
        }
        Ok(())
    }
}

/// `ArgMaxAxis(input, axis, output)`（`ArgMaxOp::verify`）
pub struct ArgMaxAxis;

impl Constraint<(&ValueId, &Attribute<'static>, &Type<'static>)> for ArgMaxAxis {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, axis, output): (&ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        if !elem_of(output).is_some_and(|e| matches!(e, Type::Integer { .. } | Type::Index)) {
            return Err(String::from("result tensor is not of integer type"));
        }
        let Some(Some(i)) = tensor_dims(ssa.value(*input).ty()) else { return Ok(()) };
        let Some(a) = axis.as_i64() else { return Ok(()) };
        if a < 0 || a >= i.len() as i64 {
            return Err(String::from("specified axis is outside the rank of the tensor"));
        }
        let Some(Some(o)) = tensor_dims(output) else { return Ok(()) };
        let mut want: Vec<i64> = i.iter().map(dim_i64).collect();
        want.remove(a as usize);
        let got: Vec<i64> = o.iter().map(dim_i64).collect();
        let compatible = want.len() == got.len() && want.iter().zip(&got).all(|(x, y)| *x == i64::MIN || *y == i64::MIN || x == y);
        if !compatible {
            return Err(format!("expected output shape '{}', got '{}'", dims_text(&want), dims_text(&got)));
        }
        Ok(())
    }
}

/// `tosa.const_shape` 定义的值：它的各个整数
fn const_shape_values(ssa: &SsaCfg<'_>, v: ValueId) -> Option<Vec<i64>> {
    let c = ssa.value(v).defining::<super::ConstShapeOp>()?;
    let k = mlircontext::Const::try_from(&c.values).ok()?;
    let n = TensorType::try_from(&k.ty).ok()?.shape()?.iter().map(dim_i64).product::<i64>();
    (0..n as usize).map(|i| k.at(i).int().and_then(|x| x.as_i64())).collect()
}

/// `TileMultiples(input1, multiples, output)`（`TileOp::verify`）
pub struct TileMultiples;

impl Constraint<(&ValueId, &ValueId, &Type<'static>)> for TileMultiples {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, multiples, output): (&ValueId, &ValueId, &Type<'static>)) -> Result<(), String> {
        let it = ssa.value(*input).ty();
        same_elem(it, output, "input", "output")?;
        let Some(m) = shape_rank(ssa.value(*multiples).ty()) else { return Ok(()) };
        match (tensor_dims(it), tensor_dims(output)) {
            (Some(Some(i)), o) => {
                if i.len() != m {
                    return Err(format!("expect 'multiples' to have rank {} but got {m}.", i.len()));
                }
                if let Some(Some(_)) = o {
                    ranks_match(it, output, "input", "output")?;
                }
            }
            (_, Some(Some(o))) if o.len() != m => return Err(format!("expect 'multiples' array to have length {} but got {m}.", o.len())),
            _ => {}
        }
        if const_shape_values(ssa, *multiples).is_some_and(|ms| ms.iter().any(|&v| v <= 0 && v != -1)) {
            return Err(String::from("expect element of 'multiples' to be positive integer or -1."));
        }
        Ok(())
    }
}

/// 值由 `tosa.const` 定义时的全部整数元素
fn const_ints(ssa: &SsaCfg<'_>, v: ValueId) -> Option<Vec<i64>> {
    let c = ssa.value(v).defining::<super::ConstOp>()?;
    let k = mlircontext::Const::try_from(&c.values).ok()?;
    let n = TensorType::try_from(&k.ty).ok()?.shape()?.iter().map(dim_i64).product::<i64>();
    (0..n as usize).map(|i| k.at(i).int().and_then(|x| x.as_i64())).collect()
}

/// 上游 `getZeroPoint`：值由 `tosa.const` 定义时它的第 0 个元素；浮点为 0 时得 0，其余浮点得 -1（让检查报错）
fn zero_point_value(ssa: &SsaCfg<'_>, zp: ValueId) -> Option<i64> {
    let c = ssa.value(zp).defining::<super::ConstOp>()?;
    let k = mlircontext::Const::try_from(&c.values).ok()?;
    let x = k.at(0);
    match x.float() {
        Some(f) => Some(if f.is_zero() { 0 } else { -1 }),
        None => x.int().and_then(|v| v.as_i64()),
    }
}

/// 上游 `verifyZeroPoint`（一般的 op）：零点不是 i8 时必须是 0
fn zero_point(ssa: &SsaCfg<'_>, zp: ValueId, operand: &str) -> Result<(), String> {
    let Some(z) = zero_point_value(ssa, zp) else { return Ok(()) };
    let et = elem_of(ssa.value(zp).ty()).cloned().unwrap_or_else(|| ssa.value(zp).ty().clone());
    if !int_w(&et, 8) && z != 0 {
        return Err(format!("{} zero point must be zero for non-int8 integer types", operand.to_ascii_lowercase()));
    }
    Ok(())
}

/// 两个形状相容（上游 `verifyCompatibleShapes`）：都有秩时秩相同、各维相同或有一边动态
fn compatible_shapes(a: &Type<'_>, b: &Type<'_>) -> bool {
    match (tensor_dims(a).flatten(), tensor_dims(b).flatten()) {
        (Some(x), Some(y)) => x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| *p == Dim::Dynamic || *q == Dim::Dynamic || p == q),
        _ => true,
    }
}

/// `NegateOperands(input1, input1_zp, output_zp, output)`（`NegateOp::verify`）
pub struct NegateOperands;

impl Constraint<(&ValueId, &ValueId, &ValueId, &Type<'static>)> for NegateOperands {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, izp, ozp, output): (&ValueId, &ValueId, &ValueId, &Type<'static>)) -> Result<(), String> {
        let it = ssa.value(*input).ty();
        same_elem(it, output, "input", "output")?;
        if !compatible_shapes(it, output) {
            return Err(String::from("requires the same shape for input1 and output"));
        }
        let e = |t: &Type<'_>| elem_of(t).map(|x| x.clone().into_static()).unwrap_or_else(|| t.clone().into_static());
        let (ie, ize) = (e(it), e(ssa.value(*izp).ty()));
        if ie != ize {
            return Err(format!("expect both input1 and its zero point are the same element type, got {ie} and {ize}"));
        }
        let (oe, oze) = (e(output), e(ssa.value(*ozp).ty()));
        if oe != oze {
            return Err(format!("expect both output and its zero point are the same element type, got {oe} and {oze}"));
        }
        zero_point(ssa, *izp, "Input1")?;
        zero_point(ssa, *ozp, "Output")
    }
}

/// `TransposePerms(input1, perms, output)`（`TransposeOp::verify`）
pub struct TransposePerms;

impl Constraint<(&ValueId, &Attribute<'static>, &Type<'static>)> for TransposePerms {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, perms, output): (&ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let it = ssa.value(*input).ty();
        same_elem(it, output, "input", "output")?;
        let Some(p) = perms.dense_values() else { return Ok(()) };
        let (i, o) = (tensor_dims(it).flatten(), tensor_dims(output).flatten());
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
            let n = |d: &[Dim]| d.iter().map(dim_i64).product::<i64>();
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

/// `PadShape(input1, padding, pad_const, output)`（`PadOp::verify`）
pub struct PadShape;

impl Constraint<(&ValueId, &ValueId, &ValueId, &Type<'static>)> for PadShape {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, padding, pad_const, output): (&ValueId, &ValueId, &ValueId, &Type<'static>)) -> Result<(), String> {
        let it = ssa.value(*input).ty();
        same_elem(it, output, "input", "output")?;
        same_elem(ssa.value(*pad_const).ty(), output, "input", "output")?;
        let (Some(Some(i)), Some(Some(o))) = (tensor_dims(it), tensor_dims(output)) else { return Ok(()) };
        ranks_match(it, output, "input", "output")?;
        let Some(pads) = const_shape_values(ssa, *padding).or_else(|| const_ints(ssa, *padding)) else { return Ok(()) };
        let r = i.len();
        if pads.len() != r * 2 {
            return Err(format!("padding tensor must have {r} * 2 = {} elements, but got {}", r * 2, pads.len()));
        }
        for k in 0..r {
            let (s, e) = (pads[2 * k], pads[2 * k + 1]);
            if (s < 0 && s != -1) || (e < 0 && e != -1) {
                return Err(format!("invalid padding values at dimension {k}: values must be non-negative or -1 for dynamic padding, got [{s}, {e}]"));
            }
            if let (Dim::Static(a), Dim::Static(b)) = (&i[k], &o[k])
                && *b != a + s + e
            {
                return Err(format!("mismatch in output shape at dimension {k}: expected {a} + {s} + {e} = {}, but got {b}", a + s + e));
            }
        }
        Ok(())
    }
}
