//! tosa 方言自己的类型 / 属性约束（`TosaTypesBase.td`），写在各 op 的 `traits(..)` 里（SPEC 6.4）。summary 逐字照上游。

use crate::shaped::{Shaped, dialect_type};
use crate::constraint::type_constraint;
use alloc::string::String;

use mlircontext::{Attribute, Dim, FloatKind, Interners, ShapedKind, Signedness, Ty, TypeData};

/// `Tosa_Int`：无符号或无符号性整数（不含有符号）
fn int(itn: &Interners, t: Ty) -> bool {
    matches!(itn.ty_data(t), TypeData::Integer { signedness: Signedness::Signless | Signedness::Unsigned, .. })
}

/// 宽 `w` 的无符号性整数
fn int_w(itn: &Interners, t: Ty, w: u32) -> bool {
    matches!(itn.ty_data(t), TypeData::Integer { signedness: Signedness::Signless, width } if *width == w)
}

/// `Tosa_MXFPValue`：微缩放格式的数据元素（fp8 / fp6 / fp4、mxint8）
fn mxfp_value(itn: &Interners, t: Ty) -> bool {
    matches!(itn.ty_data(t), TypeData::Float(FloatKind::F8E4M3FN | FloatKind::F8E5M2 | FloatKind::F6E2M3FN | FloatKind::F6E3M2FN | FloatKind::F4E2M1FN))
        || dialect_type(itn, t) == Some("tosa.mxint8")
}

/// `Tosa_MXFPScale`：微缩放格式的缩放元素（`f8E8M0FNU`）
fn mxfp_scale(itn: &Interners, t: Ty) -> bool {
    matches!(itn.ty_data(t), TypeData::Float(FloatKind::F8E8M0FNU))
}

/// `Tosa_AnyNumber`：整数、量化整数、浮点、mxint8、块缩放格式
fn number(itn: &Interners, t: Ty) -> bool {
    int(itn, t) || matches!(itn.ty_data(t), TypeData::Float(_)) || dialect_type(itn, t).is_some_and(|n| n.starts_with("quant.") || n.starts_with("tosa."))
}

/// 有秩且没有 0 维
fn no_zero_dims(t: &Shaped<'_>) -> bool {
    t.shape.is_some_and(|d| d.iter().all(|x| *x != Dim::Static(0)))
}

/// `TosaTensorOf<[..]>`：有秩没有 0 维、或无秩，元素满足 `elem`
fn tosa_tensor(itn: &Interners, t: Ty, elem: fn(&Interners, Ty) -> bool) -> bool {
    Shaped::tensor(t, itn).is_some_and(|x| (x.rank().is_none() || no_zero_dims(&x)) && elem(itn, x.elem))
}

/// 无秩张量，元素满足 `elem`
fn unranked(itn: &Interners, t: Ty, elem: fn(&Interners, Ty) -> bool) -> bool {
    Shaped::tensor(t, itn).is_some_and(|x| x.rank().is_none() && elem(itn, x.elem))
}

/// 秩是 `ranks` 之一、没有 0 维的张量，元素满足 `elem`
fn ranked_of(itn: &Interners, t: Ty, elem: fn(&Interners, Ty) -> bool, ranks: &[usize]) -> bool {
    Shaped::tensor(t, itn).is_some_and(|x| x.rank().is_some_and(|r| ranks.contains(&r)) && no_zero_dims(&x) && elem(itn, x.elem))
}

/// 秩为 1、各维都是 1 的张量（`TosaScalarTensorOf<.., [1]>`）
fn scalar_of(itn: &Interners, t: Ty, elem: fn(&Interners, Ty) -> bool) -> bool {
    Shaped::tensor(t, itn).is_some_and(|x| x.rank() == Some(1) && x.shape.is_some_and(|d| d.iter().all(|v| *v == Dim::Static(1))) && elem(itn, x.elem))
}

/// 一维张量（`1DTensorOf`，可有 0 维）
fn one_d(itn: &Interners, t: Ty, elem: fn(&Interners, Ty) -> bool) -> bool {
    Shaped::tensor(t, itn).is_some_and(|x| x.rank() == Some(1) && elem(itn, x.elem))
}

/// `!tosa.shape<N>` 的秩
fn shape_rank(itn: &Interners, t: Ty) -> Option<usize> {
    let TypeData::Extended { name, body, .. } = itn.ty_data(t) else { return None };
    if itn.sym_str(*name) != "tosa.shape" {
        return None;
    }
    itn.sym_str((*body)?).strip_prefix('<')?.strip_suffix('>')?.trim().parse().ok()
}

/// 整数 / 向量 / 张量（`Tosa_TypeLike`）里的元素
fn like(itn: &Interners, t: Ty, elem: fn(&Interners, Ty) -> bool) -> bool {
    match Shaped::of(t, itn) {
        Some(s) if s.kind != ShapedKind::MemRef => elem(itn, s.elem),
        _ => elem(itn, t),
    }
}

type_constraint!(Tosa_Tensor, "tosa-conformant tensor of number values", |itn, t| tosa_tensor(itn, t, number));
type_constraint!(Tosa_I1Tensor, "tosa-conformant tensor of 1-bit signless integer values", |itn, t| tosa_tensor(itn, t, |itn, e| int_w(itn, e, 1)));
type_constraint!(Tosa_FloatTensor, "tosa-conformant tensor of floating-point values", |itn, t| tosa_tensor(itn, t, |itn, e| matches!(itn.ty_data(e), TypeData::Float(_))));
type_constraint!(Tosa_Int32Or64Tensor, "tosa-conformant tensor of 32-bit signless integer or 64-bit signless integer values", |itn, t| tosa_tensor(itn, t, |itn, e| int_w(itn, e, 32) || int_w(itn, e, 64)));
type_constraint!(Tosa_TensorAtLeast1D, "tosa-conformant tensor of at least rank 1", |itn, t| unranked(itn, t, number)
    || Shaped::tensor(t, itn).is_some_and(|x| x.rank().is_some_and(|r| r >= 1) && no_zero_dims(&x) && number(itn, x.elem)));
type_constraint!(Tosa_Tensor1D, "1-d tosa-conformant tensor", |itn, t| unranked(itn, t, number) || ranked_of(itn, t, number, &[1]));
type_constraint!(Tosa_Tensor3D, "3-d tosa-conformant tensor", |itn, t| unranked(itn, t, number) || ranked_of(itn, t, number, &[3]));
type_constraint!(Tosa_Tensor4D, "4-d tosa-conformant tensor", |itn, t| unranked(itn, t, number) || ranked_of(itn, t, number, &[4]));
type_constraint!(Tosa_Tensor5D, "5-d tosa-conformant tensor", |itn, t| unranked(itn, t, number) || ranked_of(itn, t, number, &[5]));
type_constraint!(
    Tosa_ScalarIntOrFloatTensor,
    "tosa-conformant unranked tensor of unsigned integer or signless integer or floating-point values or tosa-conformant scalar tensor of unsigned integer or signless integer or floating-point values",
    |itn, t| {
        let e: fn(&Interners, Ty) -> bool = |itn, e| int(itn, e) || matches!(itn.ty_data(e), TypeData::Float(_));
        unranked(itn, t, e) || scalar_of(itn, t, e)
    }
);
type_constraint!(
    Tosa_ScalarTensor,
    "tosa-conformant unranked tensor of unsigned integer or signless integer or floating-point values or tosa-conformant scalar tensor of number values",
    |itn, t| unranked(itn, t, |itn, e| int(itn, e) || matches!(itn.ty_data(e), TypeData::Float(_))) || scalar_of(itn, t, number)
);
type_constraint!(
    Tosa_ScalarInt32Tensor,
    "tosa-conformant unranked tensor of 32-bit signless integer values or tosa-conformant scalar tensor of 32-bit signless integer values",
    |itn, t| unranked(itn, t, |itn, e| int_w(itn, e, 32)) || scalar_of(itn, t, |itn, e| int_w(itn, e, 32))
);
type_constraint!(
    Tosa_ScalarInt8Tensor,
    "tosa-conformant unranked tensor of 8-bit signless integer values or tosa-conformant scalar tensor of 8-bit signless integer values",
    |itn, t| unranked(itn, t, |itn, e| int_w(itn, e, 8)) || scalar_of(itn, t, |itn, e| int_w(itn, e, 8))
);
type_constraint!(
    Tosa_IndexTensor2D,
    "tosa-conformant unranked tensor of number values or 2D tensor of 32-bit signless integer or 64-bit signless integer values",
    |itn, t| unranked(itn, t, number) || ranked_of(itn, t, |itn, e| int_w(itn, e, 32) || int_w(itn, e, 64), &[2])
);
type_constraint!(Tosa_1DInt8Tensor, "1D tensor of 8-bit signless integer values", |itn, t| one_d(itn, t, |itn, e| int_w(itn, e, 8)));
type_constraint!(Tosa_1DInt16Or32Tensor, "1D tensor of 16-bit signless integer or 32-bit signless integer values", |itn, t| one_d(itn, t, |itn, e| int_w(itn, e, 16) || int_w(itn, e, 32)));
type_constraint!(Tosa_Shape, "Shape with static rank and Index element type", |itn, t| shape_rank(itn, t).is_some());
type_constraint!(Rank2TosaShape, "Tosa shape type of rank 2", |itn, t| shape_rank(itn, t) == Some(2));
type_constraint!(Rank4TosaShape, "Tosa shape type of rank 4", |itn, t| shape_rank(itn, t) == Some(4));
type_constraint!(Tosa_IntLike, "signless-integer-like", |itn, t| like(itn, t, int));
type_constraint!(Tosa_Int8Like, "signless-integer-8-bit-like", |itn, t| like(itn, t, |itn, e| int_w(itn, e, 8)));
type_constraint!(Tosa_MXFPDataTensorAtLeast1D, "tosa-conformant tensor of at least rank 1", |itn, t| unranked(itn, t, mxfp_value)
    || Shaped::tensor(t, itn).is_some_and(|x| x.rank().is_some_and(|r| r >= 1) && no_zero_dims(&x) && mxfp_value(itn, x.elem)));
type_constraint!(Tosa_MXFPScaleTensorAtLeast1D, "tosa-conformant tensor of at least rank 1", |itn, t| unranked(itn, t, mxfp_scale)
    || Shaped::tensor(t, itn).is_some_and(|x| x.rank().is_some_and(|r| r >= 1) && no_zero_dims(&x) && mxfp_scale(itn, x.elem)));
type_constraint!(
    Tosa_MXFPDataTensor3D,
    "tosa-conformant unranked tensor of micro-scaling format number values or 3D tensor of micro-scaling format number values",
    |itn, t| unranked(itn, t, mxfp_value) || ranked_of(itn, t, mxfp_value, &[3])
);
type_constraint!(
    Tosa_MXFPScaleTensor3D,
    "tosa-conformant unranked tensor of micro-scaling format scale number values or 3D tensor of micro-scaling format scale number values",
    |itn, t| unranked(itn, t, mxfp_scale) || ranked_of(itn, t, mxfp_scale, &[3])
);
type_constraint!(
    Tosa_MXFPDataTensor4D,
    "tosa-conformant unranked tensor of micro-scaling format number values or 4D tensor of micro-scaling format number values",
    |itn, t| unranked(itn, t, mxfp_value) || ranked_of(itn, t, mxfp_value, &[4])
);
type_constraint!(
    Tosa_MXFPScaleTensor4D,
    "tosa-conformant unranked tensor of micro-scaling format scale number values or 4D tensor of micro-scaling format scale number values",
    |itn, t| unranked(itn, t, mxfp_scale) || ranked_of(itn, t, mxfp_scale, &[4])
);

/// `Tosa_IntOrFloatAttr`：整数属性或浮点属性
#[allow(non_camel_case_types)]
pub struct Tosa_IntOrFloatAttr;

impl crate::AttrConstraint for Tosa_IntOrFloatAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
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

use crate::{Constraint, ContextConstraint, Printer, SsaCfg};

/// 张量类型的（秩，各维；无秩为 `None`）
fn tensor_dims(itn: &Interners, t: Ty) -> Option<Option<Vec<Dim>>> {
    let x = Shaped::tensor(t, itn)?;
    Some(x.shape.map(<[Dim]>::to_vec))
}

/// 张量的元素类型
fn elem_of(itn: &Interners, t: Ty) -> Option<Ty> {
    Shaped::of(t, itn).map(|s| s.elem)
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
fn ranks_match(itn: &Interners, a: Ty, b: Ty, an: &str, bn: &str) -> Result<(), String> {
    if let (Some(Some(x)), Some(Some(y))) = (tensor_dims(itn, a), tensor_dims(itn, b))
        && x.len() != y.len()
    {
        return Err(format!("{an} rank ({}) does not match {bn} rank ({})", x.len(), y.len()));
    }
    Ok(())
}

/// 上游 `verifySameElementTypes`（缺省名字 input / output）
fn same_elem(itn: &Interners, a: Ty, b: Ty, an: &str, bn: &str) -> Result<(), String> {
    if Shaped::tensor(a, itn).is_none() {
        return Err(format!("expect shaped tensor for{an}, got {a}", a = Printer::type_text(itn, a)));
    }
    if Shaped::tensor(b, itn).is_none() {
        return Err(format!("expect shaped tensor for{bn}, got{b}", b = Printer::type_text(itn, b)));
    }
    let (Some(x), Some(y)) = (elem_of(itn, a), elem_of(itn, b)) else { return Ok(()) };
    let checkable = |t: Ty| matches!(itn.ty_data(t), TypeData::Integer { .. } | TypeData::Index | TypeData::Float(_)) || dialect_type(itn, t).is_some_and(|n| n.starts_with("quant.uniform"));
    if checkable(x) && checkable(y) && x != y {
        return Err(format!("expect {an} and {bn} to have same element type, got {x} and {y}", x = Printer::type_text(itn, x), y = Printer::type_text(itn, y)));
    }
    Ok(())
}

/// `ReduceAxis(input, axis, output)`：上游 `verifyReduceOp`（reduce_all / any / max / min / product / sum）
pub struct ReduceAxis;

impl Constraint<(Ty, &Attribute<'static>, Ty)> for ReduceAxis {
    fn check(itn: &Interners, (input, axis, output): (Ty, &Attribute<'static>, Ty)) -> Result<(), String> {
        let Some(axis) = axis.as_i64() else { return Ok(()) };
        if axis < 0 {
            return Err(String::from("reduce axis must not be negative"));
        }
        let in_rank = tensor_dims(itn, input).flatten().map(|d| d.len() as i64);
        if let Some(r) = in_rank
            && axis >= r
            && (axis != 0 || r != 0)
        {
            return Err(format!("expect input tensor rank ({r}) to be larger than reduce axis ({axis})"));
        }
        if let Some(Some(out)) = tensor_dims(itn, output) {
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

impl Constraint<(&Attribute<'static>, Ty)> for ConstShape {
    fn check(itn: &Interners, (values, output): (&Attribute<'static>, Ty)) -> Result<(), String> {
        let Attribute::Builtin { ty: Some(t), .. } = values else { return Ok(()) };
        let Some(Some(dims)) = tensor_dims(itn, itn.legacy_ty(t)) else { return Ok(()) };
        if dims.len() != 1 {
            return Err(String::from("expect elements in attribute values with rank 1"));
        }
        let count = dim_i64(&dims[0]);
        let Some(rank) = shape_rank(itn, output).map(|r| r as i64) else { return Ok(()) };
        if count != rank && (count != 1 || rank != 0) {
            return Err(format!("expect number of elements in attribute values ({count}) to be equal to the rank ({rank}) for the result shape type"));
        }
        Ok(())
    }
}

/// `DimAxis(input1, axis, output)`（`DimOp::verify`）
pub struct DimAxis;

impl Constraint<(Ty, &Attribute<'static>, Ty)> for DimAxis {
    fn check(itn: &Interners, (input, axis, output): (Ty, &Attribute<'static>, Ty)) -> Result<(), String> {
        if shape_rank(itn, output) != Some(1) {
            return Err(format!("expect output shape type to contain one element, got {output}", output = Printer::type_text(itn, output)));
        }
        if let Some(Some(d)) = tensor_dims(itn, input)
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

impl Constraint<(Ty, &Attribute<'static>)> for ReverseAxis {
    fn check(itn: &Interners, (input, axis): (Ty, &Attribute<'static>)) -> Result<(), String> {
        let Some(a) = axis.as_i64() else { return Ok(()) };
        if a < 0 {
            return Err(String::from("expected non-negative reverse axis"));
        }
        if let Some(Some(d)) = tensor_dims(itn, input) {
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
    fn check(itn: &Interners, (input, output): (Ty, Ty)) -> Result<(), String> {
        let it = input;
        let (Some(Some(i)), Some(Some(o))) = (tensor_dims(itn, it), tensor_dims(itn, output)) else { return Ok(()) };
        ranks_match(itn, it, output, "input", "result")?;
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

impl Constraint<(Ty, Ty, Ty, Ty)> for SelectTypes {
    fn check(itn: &Interners, (pred, on_true, on_false, output): (Ty, Ty, Ty, Ty)) -> Result<(), String> {
        same_elem(itn, on_true, output, "input", "output")?;
        same_elem(itn, on_false, output, "input", "output")?;
        let pt = pred;
        let Some(e) = elem_of(itn, pt) else { return Err(format!("expect shaped tensor for input1, got {pt}", pt = Printer::type_text(itn, pt))) };
        if !int_w(itn, e, 1) {
            return Err(format!("expect element type of bool for input1, got {e}", e = Printer::type_text(itn, e)));
        }
        Ok(())
    }
}

/// `ConcatShapeRanks(input, output)`（`ConcatShapeOp::verify`）
pub struct ConcatShapeRanks;

impl Constraint<(&[Ty], Ty)> for ConcatShapeRanks {
    fn check(itn: &Interners, (inputs, output): (&[Ty], Ty)) -> Result<(), String> {
        if inputs.is_empty() {
            return Err(String::from("requires at least one input shape"));
        }
        let ranks: Vec<usize> = inputs.iter().filter_map(|&v| shape_rank(itn, v)).collect();
        if ranks.contains(&0) {
            return Err(String::from("requires all inputs shapes have a rank greater than 0"));
        }
        let sum: usize = ranks.iter().sum();
        if let Some(r) = shape_rank(itn, output)
            && r != sum
        {
            return Err(format!("requires output shape rank to be equal to the sum of the input shape ranks ({sum}), got {r}"));
        }
        Ok(())
    }
}

/// `ArgMaxAxis(input, axis, output)`（`ArgMaxOp::verify`）
pub struct ArgMaxAxis;

impl Constraint<(Ty, &Attribute<'static>, Ty)> for ArgMaxAxis {
    fn check(itn: &Interners, (input, axis, output): (Ty, &Attribute<'static>, Ty)) -> Result<(), String> {
        if !elem_of(itn, output).is_some_and(|e| matches!(itn.ty_data(e), TypeData::Integer { .. } | TypeData::Index)) {
            return Err(String::from("result tensor is not of integer type"));
        }
        let Some(Some(i)) = tensor_dims(itn, input) else { return Ok(()) };
        let Some(a) = axis.as_i64() else { return Ok(()) };
        if a < 0 || a >= i.len() as i64 {
            return Err(String::from("specified axis is outside the rank of the tensor"));
        }
        let Some(Some(o)) = tensor_dims(itn, output) else { return Ok(()) };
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
    let n = Shaped::tensor(ssa.interners().legacy_ty(&k.ty), ssa.interners())?.shape?.iter().map(dim_i64).product::<i64>();
    (0..n as usize).map(|i| k.at(i).int().and_then(|x| x.as_i64())).collect()
}

/// `TileMultiples(input1, multiples, output)`（`TileOp::verify`）
pub struct TileMultiples;

impl ContextConstraint<(&ValueId, &ValueId, Ty)> for TileMultiples {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, multiples, output): (&ValueId, &ValueId, Ty)) -> Result<(), String> {
        let itn = ssa.interners();
        let it = ssa.value(*input).ty_id();
        same_elem(itn, it, output, "input", "output")?;
        let Some(m) = shape_rank(itn, ssa.value(*multiples).ty_id()) else { return Ok(()) };
        match (tensor_dims(itn, it), tensor_dims(itn, output)) {
            (Some(Some(i)), o) => {
                if i.len() != m {
                    return Err(format!("expect 'multiples' to have rank {} but got {m}.", i.len()));
                }
                if let Some(Some(_)) = o {
                    ranks_match(itn, it, output, "input", "output")?;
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
    let n = Shaped::tensor(ssa.interners().legacy_ty(&k.ty), ssa.interners())?.shape?.iter().map(dim_i64).product::<i64>();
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
    let itn = ssa.interners();
    let Some(z) = zero_point_value(ssa, zp) else { return Ok(()) };
    let et = Shaped::elem_of(ssa.value(zp).ty_id(), itn);
    if !int_w(itn, et, 8) && z != 0 {
        return Err(format!("{} zero point must be zero for non-int8 integer types", operand.to_ascii_lowercase()));
    }
    Ok(())
}

/// 两个形状相容（上游 `verifyCompatibleShapes`）：都有秩时秩相同、各维相同或有一边动态
fn compatible_shapes(itn: &Interners, a: Ty, b: Ty) -> bool {
    match (tensor_dims(itn, a).flatten(), tensor_dims(itn, b).flatten()) {
        (Some(x), Some(y)) => x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| *p == Dim::Dynamic || *q == Dim::Dynamic || p == q),
        _ => true,
    }
}

/// `NegateOperands(input1, input1_zp, output_zp, output)`（`NegateOp::verify`）
pub struct NegateOperands;

impl ContextConstraint<(&ValueId, &ValueId, &ValueId, Ty)> for NegateOperands {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, izp, ozp, output): (&ValueId, &ValueId, &ValueId, Ty)) -> Result<(), String> {
        let itn = ssa.interners();
        let it = ssa.value(*input).ty_id();
        same_elem(itn, it, output, "input", "output")?;
        if !compatible_shapes(itn, it, output) {
            return Err(String::from("requires the same shape for input1 and output"));
        }
        let e = |t: Ty| Shaped::elem_of(t, itn);
        let (ie, ize) = (e(it), e(ssa.value(*izp).ty_id()));
        if ie != ize {
            return Err(format!("expect both input1 and its zero point are the same element type, got {ie} and {ize}", ie = Printer::type_text(itn, ie), ize = Printer::type_text(itn, ize)));
        }
        let (oe, oze) = (e(output), e(ssa.value(*ozp).ty_id()));
        if oe != oze {
            return Err(format!("expect both output and its zero point are the same element type, got {oe} and {oze}", oe = Printer::type_text(itn, oe), oze = Printer::type_text(itn, oze)));
        }
        zero_point(ssa, *izp, "Input1")?;
        zero_point(ssa, *ozp, "Output")
    }
}

/// `TransposePerms(input1, perms, output)`（`TransposeOp::verify`）
pub struct TransposePerms;

impl Constraint<(Ty, &Attribute<'static>, Ty)> for TransposePerms {
    fn check(itn: &Interners, (input, perms, output): (Ty, &Attribute<'static>, Ty)) -> Result<(), String> {
        let it = input;
        same_elem(itn, it, output, "input", "output")?;
        let Some(p) = perms.ints() else { return Ok(()) };
        let (i, o) = (tensor_dims(itn, it).flatten(), tensor_dims(itn, output).flatten());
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

impl ContextConstraint<(&ValueId, &ValueId, &ValueId, Ty)> for PadShape {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, padding, pad_const, output): (&ValueId, &ValueId, &ValueId, Ty)) -> Result<(), String> {
        let itn = ssa.interners();
        let it = ssa.value(*input).ty_id();
        same_elem(itn, it, output, "input", "output")?;
        same_elem(itn, ssa.value(*pad_const).ty_id(), output, "input", "output")?;
        let (Some(Some(i)), Some(Some(o))) = (tensor_dims(itn, it), tensor_dims(itn, output)) else { return Ok(()) };
        ranks_match(itn, it, output, "input", "output")?;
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
