//! tensor 方言自己的结构约束（`TensorOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4）。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, Dim, OpId, RegionId, Shaped, ShapedKind, Type, ValueId};

use super::YieldOp;
use crate::constraint::{in_bounds_slice, rank_reduction_mask, reassociation};
use crate::dialects::scf;
use crate::{Constraint, SsaCfg};

/// 有秩 tensor 的各维（动态为 `Dim::DYNAMIC`）
fn dims(ty: &Type<'_>) -> Option<Vec<i64>> {
    ty.shaped().filter(|s| s.kind == ShapedKind::Tensor)?;
    ty.dims()
}

/// 建有秩 tensor 类型：各维、元素、其它附加（编码）
fn tensor<'a>(shape: &[i64], elem: &Type<'a>, extras: Vec<Attribute<'a>>) -> Type<'a> {
    let shape = shape.iter().map(|&n| if n == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(n) }).collect();
    Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Tensor, shape: Some(shape), elem: alloc::boxed::Box::new(elem.clone()), extras }))
}

fn encoding<'a>(ty: &Type<'a>) -> Vec<Attribute<'a>> {
    ty.shaped().map(|s| s.extras.clone()).unwrap_or_default()
}

fn statics(a: &Attribute<'_>) -> Vec<i64> {
    a.ints().unwrap_or_default()
}

/// `tensor.extract`：下标个数等于秩
pub struct ExtractIndices;

impl Constraint<(&ValueId, &Vec<ValueId>)> for ExtractIndices {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (t, indices): (&ValueId, &Vec<ValueId>)) -> Result<(), String> {
        match dims(ssa.value(*t).ty()) {
            Some(d) if d.len() != indices.len() => Err(String::from("incorrect number of indices for extract_element")),
            _ => Ok(()),
        }
    }
}

/// `tensor.insert`：下标个数等于秩
pub struct InsertIndices;

impl Constraint<(&ValueId, &Vec<ValueId>)> for InsertIndices {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (t, indices): (&ValueId, &Vec<ValueId>)) -> Result<(), String> {
        match dims(ssa.value(*t).ty()) {
            Some(d) if d.len() != indices.len() => Err(String::from("incorrect number of indices")),
            _ => Ok(()),
        }
    }
}

/// `tensor.cast`：`CastOp::areCastCompatible`（元素相同、形状相容）
pub struct CastCompatible;

impl Constraint<(&ValueId, &Type<'static>)> for CastCompatible {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, dest): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        let compatible = match (dims(src), dims(dest)) {
            (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(&b).all(|(p, q)| p == q || *p == Dim::DYNAMIC || *q == Dim::DYNAMIC),
            _ => true,
        };
        if src.element_type() == dest.element_type() && compatible {
            return Ok(());
        }
        Err(format!("operand type '{src}' and result type '{dest}' are cast incompatible"))
    }
}

/// `tensor.bitcast`：元素位宽相同、形状相容（`BitcastOp::areCastCompatible`，经 `CastOpInterface` 校验）
pub struct BitcastCompatible;

impl Constraint<(&ValueId, &Type<'static>)> for BitcastCompatible {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, dest): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        let same_width = src.element_type().bit_width().is_some() && src.element_type().bit_width() == dest.element_type().bit_width();
        let compatible = match (dims(src), dims(dest)) {
            (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(&b).all(|(p, q)| p == q || *p == Dim::DYNAMIC || *q == Dim::DYNAMIC),
            _ => true,
        };
        if same_width && compatible {
            return Ok(());
        }
        Err(format!("operand type '{src}' and result type '{dest}' are cast incompatible"))
    }
}

/// `tensor.from_elements`：操作数个数是结果的元素个数、类型都是结果的元素类型（ODS 的 `TypesMatchWith`）
pub struct FromElementsTypes;

impl Constraint<(&Vec<ValueId>, &Type<'static>)> for FromElementsTypes {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (elements, result): (&Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        let Some(n) = dims(result).filter(|d| d.iter().all(|x| *x >= 0)).map(|d| d.iter().product::<i64>()) else { return Ok(()) };
        let elem = result.element_type();
        if usize::try_from(n).ok() == Some(elements.len()) && elements.iter().all(|v| ssa.value(*v).ty() == elem) {
            return Ok(());
        }
        Err(String::from("failed to verify that operand types match result element type"))
    }
}

/// `tensor.concat`：`ConcatOp::verify`
pub struct Concat;

impl Constraint<(&Vec<ValueId>, &Attribute<'static>, &Type<'static>)> for Concat {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (inputs, dim, result): (&Vec<ValueId>, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        if inputs.is_empty() {
            return Err(String::from("requires at least one input"));
        }
        let Some(rd) = dims(result) else { return Ok(()) };
        let ins: Vec<(&Type<'_>, Vec<i64>)> = inputs.iter().filter_map(|v| {
            let t = ssa.value(*v).ty();
            Some((t, dims(t)?))
        }).collect();
        if ins.iter().any(|(_, d)| d.len() != rd.len()) {
            return Err(String::from("rank of concatenated inputs must match result rank"));
        }
        if ins.iter().any(|(t, _)| t.element_type() != result.element_type()) {
            return Err(String::from("inputs and result element type must match"));
        }
        let dim = dim.as_i64().and_then(|v| usize::try_from(v).ok()).unwrap_or(usize::MAX);
        if dim >= rd.len() {
            return Err(String::from("concatenation dim must be less than the tensor rank"));
        }
        let mut sizes = alloc::vec![Dim::DYNAMIC; rd.len()];
        for (i, size) in sizes.iter_mut().enumerate() {
            if i == dim {
                continue;
            }
            for (_, d) in &ins {
                let n = d[i];
                if n == Dim::DYNAMIC {
                    continue;
                }
                if *size != Dim::DYNAMIC && *size != n {
                    return Err(format!("static concatenation size mismatch along non-concatenated dimension {i}"));
                }
                *size = n;
            }
        }
        sizes[dim] = ins.iter().try_fold(0i64, |acc, (_, d)| (d[dim] != Dim::DYNAMIC).then(|| acc + d[dim])).unwrap_or(Dim::DYNAMIC);
        if sizes.iter().zip(&rd).any(|(i, r)| *i != Dim::DYNAMIC && *r != Dim::DYNAMIC && i != r) {
            let inferred = tensor(&sizes, ins[0].0.element_type(), Vec::new());
            return Err(format!("result type '{result}'does not match inferred shape '{inferred}' static sizes"));
        }
        Ok(())
    }
}

/// `tensor.generate`：`GenerateOp::verifyRegions`
pub struct GenerateBody;

impl Constraint<(&RegionId, &Type<'static>)> for GenerateBody {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (body, result): (&RegionId, &Type<'static>)) -> Result<(), String> {
        let Some(&b) = ssa.region(*body).blocks().first() else { return Ok(()) };
        let args = ssa.block(b).args();
        if args.iter().any(|a| ssa.value(*a).ty_id() != mlircontext::Ty::INDEX) {
            return Err(String::from("all body arguments must be index"));
        }
        if Some(args.len()) != dims(result).map(|d| d.len()) {
            return Err(String::from("must have one body argument per input dimension"));
        }
        let yielded = ssa.block(b).last_op().and_then(|t| ssa.op(t).get::<YieldOp>()).map(|y| ssa.value(y.value).ty());
        if yielded.is_some_and(|t| t != result.element_type()) {
            return Err(String::from("body must be terminated with a `yield` operation of the tensor element type"));
        }
        Ok(())
    }
}

/// `tensor.reshape`：`ReshapeOp::verify`
pub struct Reshape;

impl Constraint<(&ValueId, &ValueId, &Type<'static>)> for Reshape {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, shape, result): (&ValueId, &ValueId, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        if src.element_type() != result.element_type() {
            return Err(String::from("element types of source and destination tensor types should be the same"));
        }
        let len = ssa.value(*shape).ty().dims().and_then(|d| d.first().copied());
        let Some(rd) = dims(result) else { return Ok(()) };
        let elements = |d: &[i64]| (!d.contains(&Dim::DYNAMIC)).then(|| d.iter().product::<i64>());
        if let (Some(sd), Some(re)) = (dims(src), elements(&rd)) {
            if elements(&sd).is_some_and(|se| se != re) {
                return Err(String::from("source and destination tensor should have the same number of elements"));
            }
        }
        match len {
            Some(Dim::DYNAMIC) => Err(String::from("cannot use shape operand with dynamic length to reshape to statically-ranked tensor type")),
            Some(n) if n as usize != rd.len() => Err(String::from("length of shape operand differs from the result's tensor rank")),
            _ => Ok(()),
        }
    }
}

/// tensor 的 `verifyTensorReshapeOp`：`expanded` / `collapsed` 两边的类型与 reassociation
fn reshape_like(expanded: &Type<'_>, collapsed: &Type<'_>, groups: &[Vec<i64>]) -> Result<(), String> {
    let (Some(ed), Some(cd)) = (dims(expanded), dims(collapsed)) else { return Ok(()) };
    if ed.len() < cd.len() {
        return Err(format!("expected the expanded type, '{expanded}' to have a higher (or same) rank than the collapsed type, '{collapsed}'."));
    }
    if cd.len() != groups.len() {
        return Err(format!("expected collapsed rank ({}) to equal the number of reassociation maps ({}).", cd.len(), groups.len()));
    }
    let mut next = 0i64;
    for (k, g) in groups.iter().enumerate() {
        if g.iter().any(|&e| e < 0 || e as usize >= ed.len()) {
            return Err(format!("expected reassociation map #{k} to have size equal to the expanded rank ({}), but it is  {}.", ed.len(), ed.len()));
        }
        for &e in g {
            if e != next {
                return Err(format!("expected reassociation map #{k} to be valid and contiguous."));
            }
            next += 1;
        }
    }
    let mut start = 0;
    for (k, g) in groups.iter().enumerate() {
        let band = &ed[start..start + g.len()];
        if band.contains(&Dim::DYNAMIC) {
            if cd[k] != Dim::DYNAMIC {
                return Err(format!("expected dimension {k} of collapsed type to be dynamic since one or more of the corresponding dimensions in the expanded type is dynamic"));
            }
        } else {
            let size: i64 = band.iter().product();
            if cd[k] != size {
                return Err(format!("expected dimension {k} of collapsed type to be static value of {size}"));
            }
        }
        start += g.len();
    }
    if !ed.contains(&Dim::DYNAMIC) && !cd.contains(&Dim::DYNAMIC) {
        let (en, cn) = (ed.iter().product::<i64>(), cd.iter().product::<i64>());
        if en != cn {
            return Err(format!("number of elements must be preserved: {en} != {cn}"));
        }
    }
    let mut start = 0;
    let shape: Vec<i64> = groups.iter().map(|g| {
        let band = &ed[start..start + g.len()];
        start += g.len();
        if band.contains(&Dim::DYNAMIC) { Dim::DYNAMIC } else { band.iter().product() }
    }).collect();
    let expected = tensor(&shape, expanded.element_type(), encoding(expanded));
    if dims(&expected) != dims(collapsed) || expected.element_type() != collapsed.element_type() {
        return Err(format!("expected collapsed type to be '{expected}', but got '{collapsed}'"));
    }
    Ok(())
}

/// `tensor.expand_shape`：`ExpandShapeOp::verify`
pub struct ExpandShape;

impl Constraint<(&ValueId, &Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)> for ExpandShape {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, output_shape, reassoc, static_shape, result): (&ValueId, &Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let Some(rd) = dims(result) else { return Ok(()) };
        let st = statics(static_shape);
        if st.len() != rd.len() {
            return Err(format!("expected number of static shape dims to be equal to the output rank ({}) but found {} inputs instead", rd.len(), st.len()));
        }
        let dynamic = st.iter().filter(|n| **n == Dim::DYNAMIC).count();
        if output_shape.len() != dynamic {
            return Err(format!("mismatch in dynamic dims in output_shape and static_output_shape: static_output_shape has {dynamic} dynamic dims while output_shape has {} values", output_shape.len()));
        }
        let want = rd.iter().filter(|n| **n == Dim::DYNAMIC).count();
        if output_shape.len() != want {
            return Err(format!("incorrect number of dynamic sizes, has {}, expected {want}", output_shape.len()));
        }
        if let Some(pos) = rd.iter().zip(&st).position(|(r, s)| *r != Dim::DYNAMIC && r != s) {
            return Err(format!("invalid output shape provided at pos {pos}"));
        }
        reshape_like(result, ssa.value(*src).ty(), &reassociation(reassoc))
    }
}

/// `tensor.collapse_shape`：`CollapseShapeOp::verify`
pub struct CollapseShape;

impl Constraint<(&ValueId, &Attribute<'static>, &Type<'static>)> for CollapseShape {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, reassoc, result): (&ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let groups = reassociation(reassoc);
        if groups.iter().any(Vec::is_empty) {
            return Err(String::from("reassociation indices must not be empty"));
        }
        reshape_like(ssa.value(*src).ty(), result, &groups)
    }
}

/// 上游 `produceSliceErrorMsg`：`candidate` 是 `expected` 本身或其降秩
fn slice_type(expected: &Type<'_>, candidate: &Type<'_>) -> Result<(), String> {
    if expected == candidate {
        return Ok(());
    }
    let (Some(ed), Some(cd)) = (dims(expected), dims(candidate)) else { return Ok(()) };
    if cd.len() > ed.len() {
        return Err(String::from("expected rank to be smaller or equal to the other rank. "));
    }
    if rank_reduction_mask(&ed, &cd).is_none() {
        return Err(format!("expected type to be '{expected}' or a rank-reduced version. (size mismatch) "));
    }
    if expected.element_type() != candidate.element_type() {
        return Err(format!("expected element type to be '{}'", expected.element_type()));
    }
    Ok(())
}

/// 切片的公共部分：`whole` 按静态大小推出切片类型、与 `part` 比较，再查越界
fn slice(whole: &Type<'_>, part: &Type<'_>, so: &Attribute<'_>, ss: &Attribute<'_>, st: &Attribute<'_>) -> Result<(), String> {
    let Some(wd) = dims(whole) else { return Ok(()) };
    let sizes = statics(ss);
    let expected = tensor(&sizes, whole.element_type(), encoding(whole));
    slice_type(&expected, part)?;
    in_bounds_slice(&wd, &statics(so), &sizes, &statics(st))
}

/// `tensor.extract_slice`：`ExtractSliceOp::verify`
pub struct ExtractSlice;

impl Constraint<(&ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)> for ExtractSlice {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, so, ss, st, result): (&ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        slice(ssa.value(*source).ty(), result, so, ss, st)
    }
}

/// `tensor.insert_slice`：`InsertSliceOp::verify`
pub struct InsertSlice;

impl Constraint<(&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for InsertSlice {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, dest, so, ss, st): (&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        slice(ssa.value(*dest).ty(), ssa.value(*source).ty(), so, ss, st)
    }
}

/// `tensor.parallel_insert_slice`：父 op 是 `scf.forall.in_parallel`、目标是 forall 的输出块参数（上游 `InParallelOp::verify`
/// 对着本 op 报），再同 `insert_slice`
pub struct ParallelInsertSlice;

impl Constraint<(&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for ParallelInsertSlice {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (source, dest, so, ss, st): (&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        let Some(parent) = ssa.op(op).parent_op().filter(|p| ssa.op(*p).is::<scf::InParallelOp>()) else {
            return Err(String::from("expected InParallelOpInterface parent"));
        };
        if let Some(forall) = ssa.op(parent).parent_op().and_then(|f| ssa.op(f).get::<scf::ForallOp>()) {
            let rank = forall.static_step.ints().map_or(0, |v| v.len());
            let body = ssa.region(forall.region).blocks().first().map_or(&[][..], |b| ssa.block(*b).args());
            if !body.get(rank..).is_some_and(|outs| outs.contains(dest)) {
                return Err(String::from("may only insert into an output block argument"));
            }
        }
        slice(ssa.value(*dest).ty(), ssa.value(*source).ty(), so, ss, st)
    }
}

/// `tensor.pad`：`PadOp::verify`
pub struct Pad;

impl Constraint<(&ValueId, &Attribute<'static>, &Attribute<'static>, &Type<'static>)> for Pad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, low, high, result): (&ValueId, &Attribute<'static>, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        let (Some(sd), Some(rd)) = (dims(src), dims(result)) else { return Ok(()) };
        let (lo, hi) = (statics(low), statics(high));
        if lo.len() != sd.len() || hi.len() != sd.len() {
            return Err(format!("failed to infer expectedType from sourceType '{src}', specified resultType is '{result}'"));
        }
        let inferred: Vec<i64> = (0..sd.len()).map(|i| if sd[i] == Dim::DYNAMIC || lo[i] == Dim::DYNAMIC || hi[i] == Dim::DYNAMIC { Dim::DYNAMIC } else { sd[i] + lo[i] + hi[i] }).collect();
        let expected = tensor(&inferred, src.element_type(), Vec::new());
        if rd.len() != inferred.len() || rd.iter().zip(&inferred).any(|(r, e)| r != e && *e != Dim::DYNAMIC) {
            return Err(format!("specified type '{result}' does not match the inferred type '{expected}'"));
        }
        Ok(())
    }
}

/// `tensor.pad`：`PadOp::verifyRegions`
pub struct PadBody;

impl Constraint<(&RegionId, &Type<'static>)> for PadBody {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (region, result): (&RegionId, &Type<'static>)) -> Result<(), String> {
        let Some(&b) = ssa.region(*region).blocks().first() else { return Ok(()) };
        let rank = dims(result).map_or(0, |d| d.len());
        let args = ssa.block(b).args();
        if args.len() != rank {
            return Err(format!("expected the block to have {rank} arguments"));
        }
        if let Some(i) = args.iter().position(|a| ssa.value(*a).ty_id() != mlircontext::Ty::INDEX) {
            return Err(format!("expected block argument {} to be an index", i + 1));
        }
        let yielded = ssa.block(b).last_op().and_then(|t| ssa.op(t).get::<YieldOp>()).map(|y| ssa.value(y.value).ty());
        if yielded.is_some_and(|t| t != result.element_type()) {
            return Err(String::from("expected yield type to match shape element type"));
        }
        Ok(())
    }
}

/// 上游 `verifyGatherOrScatterDims`
fn gather_dims(dims_: &[i64], indices: &[i64], rank: usize, what: &str, of: &str) -> Result<(), String> {
    if dims_.is_empty() {
        return Err(format!("{what}_dims must be non-empty"));
    }
    if dims_.len() > rank {
        return Err(format!("{what}_dims overflow {of} rank"));
    }
    if indices.last() != Some(&(dims_.len() as i64)) {
        return Err(format!("{what}_dims length must match the size of last dimension of indices"));
    }
    for &v in dims_ {
        if v < 0 {
            return Err(format!("{what}_dims value must be non-negative"));
        }
        if v as usize >= rank {
            return Err(format!("{what}_dims value must be smaller than {of} rank"));
        }
    }
    if dims_.windows(2).any(|w| w[0] >= w[1]) {
        return Err(format!("{what}_dims values must be strictly increasing"));
    }
    Ok(())
}

/// 上游 `GatherOp::inferResultType`：indices 去掉末维，再接 `source` 各维（被收集的维为 1，或降秩时去掉）
fn gather_type<'a>(source: &Type<'a>, indices: &[i64], dims_: &[i64], reduced: bool) -> Type<'a> {
    let sd = dims(source).unwrap_or_default();
    let mut shape: Vec<i64> = indices[..indices.len().saturating_sub(1)].to_vec();
    for (i, &n) in sd.iter().enumerate() {
        if dims_.contains(&(i as i64)) {
            if !reduced {
                shape.push(1);
            }
        } else {
            shape.push(n);
        }
    }
    tensor(&shape, source.element_type(), encoding(source))
}

/// `tensor.gather`：`GatherOp::verify`
pub struct Gather;

impl Constraint<(&ValueId, &ValueId, &Attribute<'static>, &Type<'static>)> for Gather {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, indices, gd, result): (&ValueId, &ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        let (Some(sd), Some(id)) = (dims(src), dims(ssa.value(*indices).ty())) else { return Ok(()) };
        let gd = statics(gd);
        gather_dims(&gd, &id, sd.len(), "gather", "source")?;
        let (full, reduced) = (gather_type(src, &id, &gd, false), gather_type(src, &id, &gd, true));
        if *result != full && *result != reduced {
            return Err(format!("result type mismatch: expected '{full}' or its rank-reduced variant '{reduced}' (got: '{result}')"));
        }
        Ok(())
    }
}

/// `tensor.scatter`：`ScatterOp::verify`
pub struct Scatter;

impl Constraint<(&ValueId, &ValueId, &ValueId, &Attribute<'static>, &bool)> for Scatter {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, dest, indices, sd_attr, unique): (&ValueId, &ValueId, &ValueId, &Attribute<'static>, &bool)) -> Result<(), String> {
        let dst = ssa.value(*dest).ty();
        let (Some(dd), Some(id)) = (dims(dst), dims(ssa.value(*indices).ty())) else { return Ok(()) };
        let sdims = statics(sd_attr);
        gather_dims(&sdims, &id, dd.len(), "scatter", "dest")?;
        if !*unique {
            return Err(String::from("requires 'unique' attribute to be set"));
        }
        let src = ssa.value(*source).ty();
        let (full, reduced) = (gather_type(dst, &id, &sdims, false), gather_type(dst, &id, &sdims, true));
        if *src != full && *src != reduced {
            return Err(format!("source type mismatch: expected '{full}' or its rank-reduced variant '{reduced}' (got: '{src}')"));
        }
        Ok(())
    }
}
