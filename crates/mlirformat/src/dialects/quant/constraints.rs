//! quant 方言的约束（`QuantBase.td` 的类型约束与两个 PredOpTrait、`QuantOps.cpp` 的 verify），写在各 op 的 `traits(..)` 里。
//! 报错同上游（不带 op 名，由宏加）。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, OpId, ShapedKind, Signedness, Type, ValueId};

use crate::{Constraint, SsaCfg, TypeConstraint, VerifyMsg};

use super::uniform::{QuantParams, UniformQuantized};

/// 量化类型（`!quant.uniform` / `!quant.any` / `!quant.quantile`）
fn quantized(ty: &Type<'_>) -> bool {
    ty.extended().is_some_and(|e| matches!(&*e.name, "quant.uniform" | "quant.any" | "quant.quantile"))
}

fn signless_int(ty: &Type<'_>) -> bool {
    matches!(ty, Type::Integer { signedness: Signedness::Signless, .. })
}

/// `x` 或元素为 `x` 的张量（上游 `quant_ScalarOrTensorOf`）
fn scalar_or_tensor(ty: &Type<'_>, elem: fn(&Type<'_>) -> bool) -> bool {
    match ty.shaped() {
        Some(s) if s.kind == ShapedKind::Tensor => elem(&s.elem),
        Some(_) => false,
        None => elem(ty),
    }
}

pub struct quant_QuantizedScalarOrTensor;

impl TypeConstraint for quant_QuantizedScalarOrTensor {
    fn holds(ty: &Type<'_>) -> bool {
        scalar_or_tensor(ty, quantized)
    }

    fn summary() -> String {
        String::from("scalar or tensor of quantized type")
    }
}

pub struct quant_FloatScalarOrTensor;

impl TypeConstraint for quant_FloatScalarOrTensor {
    fn holds(ty: &Type<'_>) -> bool {
        scalar_or_tensor(ty, |t| matches!(t, Type::Float(_)))
    }

    fn summary() -> String {
        String::from("scalar or tensor of floating-point")
    }
}

pub struct quant_IntegerOrQuantizedScalarOrTensor;

impl TypeConstraint for quant_IntegerOrQuantizedScalarOrTensor {
    fn holds(ty: &Type<'_>) -> bool {
        scalar_or_tensor(ty, |t| signless_int(t) || quantized(t))
    }

    fn summary() -> String {
        String::from("scalar or tensor of signless integer or quantized type")
    }
}

/// `quant_SameScalarOrTensorShape`：都是标量，或都是无秩张量，或都是有秩张量且形状相同
pub struct SameScalarOrTensorShape;

impl Constraint<(&ValueId, &Type<'static>)> for SameScalarOrTensorShape {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, result): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let i = ssa.value(*input).ty();
        let scalar = |t: &Type<'_>| signless_int(t) || matches!(t, Type::Float(_)) || quantized(t);
        let tensor = |t: &Type<'_>| t.shaped().filter(|s| s.kind == ShapedKind::Tensor).map(|s| s.shape.clone());
        let ok = match (tensor(i), tensor(result)) {
            (None, None) => scalar(i) && scalar(result),
            (Some(None), Some(None)) => true,
            (Some(Some(a)), Some(Some(b))) => a == b,
            _ => false,
        };
        if ok { Ok(()) } else { Err(String::from("failed to verify that input and result are both scalars or both tensors with matching shape").into()) }
    }
}

/// `quant_IntegerAndQuantizedCombination`
pub struct IntegerAndQuantizedCombination;

impl Constraint<(&ValueId, &Type<'static>)> for IntegerAndQuantizedCombination {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, result): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let i = ssa.value(*input).ty();
        let (iq, ii) = (scalar_or_tensor(i, quantized), scalar_or_tensor(i, signless_int));
        let (rq, ri) = (scalar_or_tensor(result, quantized), scalar_or_tensor(result, signless_int));
        if (iq && ri) || (ii && rq) { Ok(()) } else { Err(String::from("failed to verify that input must be integer and result must be quantized, or vice versa").into()) }
    }
}

/// `!quant.uniform` 读成结构；别的量化类型（`!quant.any` / `!quant.quantile`）为 `None`。名字是 `quant.uniform` 却读不出时报错
/// （上游在读类型时就报：存储类型、表达类型、轴、块、参数表形状不合法）
fn uniform(ty: &Type<'_>) -> Result<Option<UniformQuantized>, crate::VerifyMsg> {
    if !ty.extended().is_some_and(|e| &*e.name == "quant.uniform") {
        return Ok(None);
    }
    UniformQuantized::of(ty).map(Some).ok_or_else(|| format!("invalid quantized type '{ty}'").into())
}

fn elem_of<'t>(ty: &'t Type<'t>) -> &'t Type<'t> {
    ty.element_type()
}

/// 上游 `verifyPerAxisQuantization`
fn per_axis(container: &Type<'_>, axis: i64, scales: usize) -> Result<(), crate::VerifyMsg> {
    let Some(s) = container.shaped().filter(|s| s.kind == ShapedKind::Tensor) else { return Err(String::from("scalar types may not use per-axis quantization").into()) };
    let Some(dims) = s.dims() else { return Ok(()) };
    let rank = i64::try_from(dims.len()).unwrap_or(i64::MAX);
    if axis >= rank {
        return Err(String::from("quantized dimension must be less than tensor rank").into());
    }
    let size = dims[usize::try_from(axis).unwrap_or(0)];
    if size != mlircontext::Dim::DYNAMIC && usize::try_from(size).ok() != Some(scales) {
        return Err(String::from("quantized dimension size does not match number of scales").into());
    }
    Ok(())
}

/// 上游 `verifyQuantizationOp`：表达类型同浮点类型，按轴量化时轴与尺度个数对得上
fn quantization(q: &Type<'_>, float: &Type<'_>, container: &Type<'_>) -> Result<(), crate::VerifyMsg> {
    let Some(q) = uniform(q)? else { return Ok(()) };
    if q.expressed != *float {
        return Err(String::from("expressed type in quantized type expected to match float type").into());
    }
    granularity(container, &q)
}

fn granularity(container: &Type<'_>, q: &UniformQuantized) -> Result<(), crate::VerifyMsg> {
    match &q.params {
        QuantParams::Layer(..) => Ok(()),
        QuantParams::Axis(axis, scales) => per_axis(container, i64::try_from(*axis).unwrap_or(i64::MAX), scales.len()),
        QuantParams::Sub(blocks, shape, _) => {
            let blocks: Vec<(i64, i64)> = blocks.iter().map(|&(d, k)| (i64::try_from(d).unwrap_or(i64::MAX), k)).collect();
            let shape: Vec<usize> = shape.iter().map(|&n| usize::try_from(n).unwrap_or(0)).collect();
            sub_channel(container, &blocks, &shape)
        }
    }
}

/// 上游 `verifySubChannelQuantization`
fn sub_channel(container: &Type<'_>, blocks: &[(i64, i64)], scales: &[usize]) -> Result<(), crate::VerifyMsg> {
    let Some(s) = container.shaped().filter(|s| s.kind == ShapedKind::Tensor) else { return Err(String::from("scalar types may not use sub-channel quantization").into()) };
    let Some(dims) = s.dims() else { return Err(String::from("tensor containing the sub-channel quantized type must be ranked").into()) };
    let rank = i64::try_from(dims.len()).unwrap_or(i64::MAX);
    let mut expected: Vec<i64> = alloc::vec![1; dims.len()];
    for &(axis, block) in blocks {
        if axis >= rank {
            return Err(format!("quantized dimension {axis} must be less than tensor rank {rank}").into());
        }
        let d = dims[usize::try_from(axis).unwrap_or(0)];
        if d != mlircontext::Dim::DYNAMIC && block != 0 && d % block != 0 {
            return Err(format!("tensor dimension size {d} at axis {axis} must be divisible by the corresponding block size {block}").into());
        }
        expected[usize::try_from(axis).unwrap_or(0)] = if d == mlircontext::Dim::DYNAMIC || block == 0 { mlircontext::Dim::DYNAMIC } else { d / block };
    }
    if dims.contains(&0) {
        return Err(String::from("tensor dimension size of zero is not allowed with sub-channel quantization").into());
    }
    if scales.len() != dims.len() {
        return Err(format!("Rank of scales {} must match the rank of the tensor {}", scales.len(), dims.len()).into());
    }
    for (i, (&e, &sd)) in expected.iter().zip(scales).enumerate() {
        if e != mlircontext::Dim::DYNAMIC && usize::try_from(e).ok() != Some(sd) {
            // 同上游：前一个数取的也是期望值（enumerate(expectedScaleShape) 的 scaleDim）
            return Err(format!("dimension size {e} of scales tensor at axis {i} should match (tensor dimension at axis / block sizes at axis) = {e}").into());
        }
    }
    Ok(())
}

/// `quant.dcast`：输入量化、结果浮点
pub struct Dcast;

impl Constraint<(&ValueId, &Type<'static>)> for Dcast {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, result): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let i = ssa.value(*input).ty();
        quantization(elem_of(i), elem_of(result), i).map_err(|m| crate::VerifyMsg::plain(m.text()))
    }
}

/// `quant.qcast`：输入浮点、结果量化
pub struct Qcast;

impl Constraint<(&ValueId, &Type<'static>)> for Qcast {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, result): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let i = ssa.value(*input).ty();
        quantization(elem_of(result), elem_of(i), i).map_err(|m| crate::VerifyMsg::plain(m.text()))
    }
}

/// `quant.scast`：量化类型的存储类型同整数类型
pub struct Scast;

impl Constraint<(&ValueId, &Type<'static>)> for Scast {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, result): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let i = ssa.value(*input).ty();
        let (ie, re) = (elem_of(i), elem_of(result));
        let (q, int) = if quantized(ie) { (ie, re) } else { (re, ie) };
        let Some(q) = uniform(q).map_err(|m| crate::VerifyMsg::plain(m.text()))? else { return Ok(()) };
        if !matches!(int, Type::Integer { width, .. } if *width == q.width) {
            return Err(VerifyMsg::plain("storage type in quantized type expected to match integer type"));
        }
        granularity(i, &q).map_err(|m| crate::VerifyMsg::plain(m.text()))
    }
}

