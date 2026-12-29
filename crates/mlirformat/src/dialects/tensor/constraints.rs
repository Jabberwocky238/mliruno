//! tensor 方言自己的结构约束（`TensorOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4）。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Attribute, Context, Dim, Interners, OpId, RegionId, ShapedKind, Ty, TypeData, ValueId};

use super::YieldOp;
use crate::shaped::Shaped;
use crate::constraint::{in_bounds_slice, rank_reduction_mask, reassociation};
use crate::dialects::scf;
use crate::{Constraint, ContextConstraint, Printer, SsaCfg};

/// 有秩 tensor 的各维（动态为 `Dim::DYNAMIC`）
fn dims(itn: &Interners, ty: Ty) -> Option<Vec<i64>> {
    Shaped::tensor(ty, itn)?;
    Shaped::dims_of(ty, itn)
}

/// 建有秩 tensor 类型：各维、元素、其它附加（编码）
fn tensor(itn: &Interners, shape: &[i64], elem: Ty, extras: &[Attr]) -> Ty {
    let shape = shape.iter().map(|&n| if n == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(n) }).collect();
    itn.ty(TypeData::Shaped { kind: ShapedKind::Tensor, shape: Some(shape), elem, extras: extras.into() })
}

fn encoding(itn: &Interners, ty: Ty) -> &[Attr] {
    Shaped::of(ty, itn).map(|s| s.extras).unwrap_or_default()
}

fn statics(a: &Attribute<'_>) -> Vec<i64> {
    a.ints().unwrap_or_default()
}

/// `tensor.extract`：下标个数等于秩
pub struct ExtractIndices;

impl Constraint<(Ty, &[Ty])> for ExtractIndices {
    fn check(itn: &Interners, (t, indices): (Ty, &[Ty])) -> Result<(), String> {
        match dims(itn, t) {
            Some(d) if d.len() != indices.len() => Err(String::from("incorrect number of indices for extract_element")),
            _ => Ok(()),
        }
    }
}

/// `tensor.insert`：下标个数等于秩
pub struct InsertIndices;

impl Constraint<(Ty, &[Ty])> for InsertIndices {
    fn check(itn: &Interners, (t, indices): (Ty, &[Ty])) -> Result<(), String> {
        match dims(itn, t) {
            Some(d) if d.len() != indices.len() => Err(String::from("incorrect number of indices")),
            _ => Ok(()),
        }
    }
}

/// `tensor.cast`：`CastOp::areCastCompatible`（元素相同、形状相容）
pub struct CastCompatible;

impl Constraint<(Ty, Ty)> for CastCompatible {
    fn check(itn: &Interners, (source, dest): (Ty, Ty)) -> Result<(), String> {
        let src = source;
        let compatible = match (dims(itn, src), dims(itn, dest)) {
            (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(&b).all(|(p, q)| p == q || *p == Dim::DYNAMIC || *q == Dim::DYNAMIC),
            _ => true,
        };
        if Shaped::elem_of(src, itn) == Shaped::elem_of(dest, itn) && compatible {
            return Ok(());
        }
        Err(format!("operand type '{src}' and result type '{dest}' are cast incompatible", src = Printer::type_text(itn, src), dest = Printer::type_text(itn, dest)))
    }
}

/// `tensor.bitcast`：元素位宽相同、形状相容（`BitcastOp::areCastCompatible`，经 `CastOpInterface` 校验）
pub struct BitcastCompatible;

impl Constraint<(Ty, Ty)> for BitcastCompatible {
    fn check(itn: &Interners, (source, dest): (Ty, Ty)) -> Result<(), String> {
        let src = source;
        let same_width = Shaped::bit_width_of(src, itn).is_some() && Shaped::bit_width_of(src, itn) == Shaped::bit_width_of(dest, itn);
        let compatible = match (dims(itn, src), dims(itn, dest)) {
            (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(&b).all(|(p, q)| p == q || *p == Dim::DYNAMIC || *q == Dim::DYNAMIC),
            _ => true,
        };
        if same_width && compatible {
            return Ok(());
        }
        Err(format!("operand type '{src}' and result type '{dest}' are cast incompatible", src = Printer::type_text(itn, src), dest = Printer::type_text(itn, dest)))
    }
}

/// `tensor.from_elements`：操作数个数是结果的元素个数、类型都是结果的元素类型（ODS 的 `TypesMatchWith`）
pub struct FromElementsTypes;

impl Constraint<(&[Ty], Ty)> for FromElementsTypes {
    fn check(itn: &Interners, (elements, result): (&[Ty], Ty)) -> Result<(), String> {
        let Some(n) = dims(itn, result).filter(|d| d.iter().all(|x| *x >= 0)).map(|d| d.iter().product::<i64>()) else { return Ok(()) };
        let elem = Shaped::elem_of(result, itn);
        if usize::try_from(n).ok() == Some(elements.len()) && elements.iter().all(|v| *v == elem) {
            return Ok(());
        }
        Err(String::from("failed to verify that operand types match result element type"))
    }
}

/// `tensor.concat`：`ConcatOp::verify`
pub struct Concat;

impl Constraint<(&[Ty], &Attribute<'static>, Ty)> for Concat {
    fn check(itn: &Interners, (inputs, dim, result): (&[Ty], &Attribute<'static>, Ty)) -> Result<(), String> {
        if inputs.is_empty() {
            return Err(String::from("requires at least one input"));
        }
        let Some(rd) = dims(itn, result) else { return Ok(()) };
        let ins: Vec<(Ty, Vec<i64>)> = inputs.iter().filter_map(|v| {
            let t = *v;
            Some((t, dims(itn, t)?))
        }).collect();
        if ins.iter().any(|(_, d)| d.len() != rd.len()) {
            return Err(String::from("rank of concatenated inputs must match result rank"));
        }
        if ins.iter().any(|(t, _)| Shaped::elem_of(*t, itn) != Shaped::elem_of(result, itn)) {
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
            let inferred = tensor(itn, &sizes, Shaped::elem_of(ins[0].0, itn), &[]);
            return Err(format!("result type '{result}'does not match inferred shape '{inferred}' static sizes", result = Printer::type_text(itn, result), inferred = Printer::type_text(itn, inferred)));
        }
        Ok(())
    }
}

/// `tensor.generate`：`GenerateOp::verifyRegions`
pub struct GenerateBody;

impl ContextConstraint<(&RegionId, Ty)> for GenerateBody {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (body, result): (&RegionId, Ty)) -> Result<(), String> {
        let itn = ssa.interners();
        let Some(&b) = ssa.region(*body).blocks().first() else { return Ok(()) };
        let args = ssa.block(b).args();
        if args.iter().any(|a| ssa.value(*a).ty_id() != mlircontext::Ty::INDEX) {
            return Err(String::from("all body arguments must be index"));
        }
        if Some(args.len()) != dims(itn, result).map(|d| d.len()) {
            return Err(String::from("must have one body argument per input dimension"));
        }
        let yielded = ssa.block(b).last_op().and_then(|t| ssa.op(t).get::<YieldOp>()).map(|y| ssa.value(y.value).ty_id());
        if yielded.is_some_and(|t| t != Shaped::elem_of(result, itn)) {
            return Err(String::from("body must be terminated with a `yield` operation of the tensor element type"));
        }
        Ok(())
    }
}

/// `tensor.reshape`：`ReshapeOp::verify`
pub struct Reshape;

impl Constraint<(Ty, Ty, Ty)> for Reshape {
    fn check(itn: &Interners, (source, shape, result): (Ty, Ty, Ty)) -> Result<(), String> {
        let src = source;
        if Shaped::elem_of(src, itn) != Shaped::elem_of(result, itn) {
            return Err(String::from("element types of source and destination tensor types should be the same"));
        }
        let len = Shaped::dims_of(shape, itn).and_then(|d| d.first().copied());
        let Some(rd) = dims(itn, result) else { return Ok(()) };
        let elements = |d: &[i64]| (!d.contains(&Dim::DYNAMIC)).then(|| d.iter().product::<i64>());
        if let (Some(sd), Some(re)) = (dims(itn, src), elements(&rd)) {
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
fn reshape_like(itn: &Interners, expanded: Ty, collapsed: Ty, groups: &[Vec<i64>]) -> Result<(), String> {
    let (Some(ed), Some(cd)) = (dims(itn, expanded), dims(itn, collapsed)) else { return Ok(()) };
    if ed.len() < cd.len() {
        return Err(format!("expected the expanded type, '{expanded}' to have a higher (or same) rank than the collapsed type, '{collapsed}'.", expanded = Printer::type_text(itn, expanded), collapsed = Printer::type_text(itn, collapsed)));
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
    let expected = tensor(itn, &shape, Shaped::elem_of(expanded, itn), encoding(itn, expanded));
    if dims(itn, expected) != dims(itn, collapsed) || Shaped::elem_of(expected, itn) != Shaped::elem_of(collapsed, itn) {
        return Err(format!("expected collapsed type to be '{expected}', but got '{collapsed}'", expected = Printer::type_text(itn, expected), collapsed = Printer::type_text(itn, collapsed)));
    }
    Ok(())
}

/// `tensor.expand_shape`：`ExpandShapeOp::verify`
pub struct ExpandShape;

impl Constraint<(Ty, &[Ty], &Attribute<'static>, &Attribute<'static>, Ty)> for ExpandShape {
    fn check(itn: &Interners, (src, output_shape, reassoc, static_shape, result): (Ty, &[Ty], &Attribute<'static>, &Attribute<'static>, Ty)) -> Result<(), String> {
        let Some(rd) = dims(itn, result) else { return Ok(()) };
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
        reshape_like(itn, result, src, &reassociation(reassoc))
    }
}

/// `tensor.collapse_shape`：`CollapseShapeOp::verify`
pub struct CollapseShape;

impl Constraint<(Ty, &Attribute<'static>, Ty)> for CollapseShape {
    fn check(itn: &Interners, (src, reassoc, result): (Ty, &Attribute<'static>, Ty)) -> Result<(), String> {
        let groups = reassociation(reassoc);
        if groups.iter().any(Vec::is_empty) {
            return Err(String::from("reassociation indices must not be empty"));
        }
        reshape_like(itn, src, result, &groups)
    }
}

/// 上游 `produceSliceErrorMsg`：`candidate` 是 `expected` 本身或其降秩
fn slice_type(itn: &Interners, expected: Ty, candidate: Ty) -> Result<(), String> {
    if expected == candidate {
        return Ok(());
    }
    let (Some(ed), Some(cd)) = (dims(itn, expected), dims(itn, candidate)) else { return Ok(()) };
    if cd.len() > ed.len() {
        return Err(String::from("expected rank to be smaller or equal to the other rank. "));
    }
    if rank_reduction_mask(&ed, &cd).is_none() {
        return Err(format!("expected type to be '{expected}' or a rank-reduced version. (size mismatch) ", expected = Printer::type_text(itn, expected)));
    }
    if Shaped::elem_of(expected, itn) != Shaped::elem_of(candidate, itn) {
        return Err(format!("expected element type to be '{}'", Printer::type_text(itn, Shaped::elem_of(expected, itn))));
    }
    Ok(())
}

/// 切片的公共部分：`whole` 按静态大小推出切片类型、与 `part` 比较，再查越界
fn slice(itn: &Interners, whole: Ty, part: Ty, so: &Attribute<'_>, ss: &Attribute<'_>, st: &Attribute<'_>) -> Result<(), String> {
    let Some(wd) = dims(itn, whole) else { return Ok(()) };
    let sizes = statics(ss);
    let expected = tensor(itn, &sizes, Shaped::elem_of(whole, itn), encoding(itn, whole));
    slice_type(itn, expected, part)?;
    in_bounds_slice(&wd, &statics(so), &sizes, &statics(st))
}

/// `tensor.extract_slice`：`ExtractSliceOp::verify`
pub struct ExtractSlice;

impl Constraint<(Ty, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, Ty)> for ExtractSlice {
    fn check(itn: &Interners, (source, so, ss, st, result): (Ty, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, Ty)) -> Result<(), String> {
        slice(itn, source, result, so, ss, st)
    }
}

/// `tensor.insert_slice`：`InsertSliceOp::verify`
pub struct InsertSlice;

impl Constraint<(Ty, Ty, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for InsertSlice {
    fn check(itn: &Interners, (source, dest, so, ss, st): (Ty, Ty, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        slice(itn, dest, source, so, ss, st)
    }
}

/// `tensor.parallel_insert_slice`：父 op 是 `scf.forall.in_parallel`、目标是 forall 的输出块参数（上游 `InParallelOp::verify`
/// 对着本 op 报），再同 `insert_slice`
pub struct ParallelInsertSlice;

impl ContextConstraint<(&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for ParallelInsertSlice {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (source, dest, so, ss, st): (&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        let itn = ssa.interners();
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
        slice(itn, ssa.value(*dest).ty_id(), ssa.value(*source).ty_id(), so, ss, st)
    }
}

/// `tensor.pad`：`PadOp::verify`
pub struct Pad;

impl Constraint<(Ty, &Attribute<'static>, &Attribute<'static>, Ty)> for Pad {
    fn check(itn: &Interners, (source, low, high, result): (Ty, &Attribute<'static>, &Attribute<'static>, Ty)) -> Result<(), String> {
        let src = source;
        let (Some(sd), Some(rd)) = (dims(itn, src), dims(itn, result)) else { return Ok(()) };
        let (lo, hi) = (statics(low), statics(high));
        if lo.len() != sd.len() || hi.len() != sd.len() {
            return Err(format!("failed to infer expectedType from sourceType '{src}', specified resultType is '{result}'", src = Printer::type_text(itn, src), result = Printer::type_text(itn, result)));
        }
        let inferred: Vec<i64> = (0..sd.len()).map(|i| if sd[i] == Dim::DYNAMIC || lo[i] == Dim::DYNAMIC || hi[i] == Dim::DYNAMIC { Dim::DYNAMIC } else { sd[i] + lo[i] + hi[i] }).collect();
        let expected = tensor(itn, &inferred, Shaped::elem_of(src, itn), &[]);
        if rd.len() != inferred.len() || rd.iter().zip(&inferred).any(|(r, e)| r != e && *e != Dim::DYNAMIC) {
            return Err(format!("specified type '{result}' does not match the inferred type '{expected}'", result = Printer::type_text(itn, result), expected = Printer::type_text(itn, expected)));
        }
        Ok(())
    }
}

/// `tensor.pad`：`PadOp::verifyRegions`
pub struct PadBody;

impl ContextConstraint<(&RegionId, Ty)> for PadBody {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (region, result): (&RegionId, Ty)) -> Result<(), String> {
        let itn = ssa.interners();
        let Some(&b) = ssa.region(*region).blocks().first() else { return Ok(()) };
        let rank = dims(itn, result).map_or(0, |d| d.len());
        let args = ssa.block(b).args();
        if args.len() != rank {
            return Err(format!("expected the block to have {rank} arguments"));
        }
        if let Some(i) = args.iter().position(|a| ssa.value(*a).ty_id() != mlircontext::Ty::INDEX) {
            return Err(format!("expected block argument {} to be an index", i + 1));
        }
        let yielded = ssa.block(b).last_op().and_then(|t| ssa.op(t).get::<YieldOp>()).map(|y| ssa.value(y.value).ty_id());
        if yielded.is_some_and(|t| t != Shaped::elem_of(result, itn)) {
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
fn gather_type(itn: &Interners, source: Ty, indices: &[i64], dims_: &[i64], reduced: bool) -> Ty {
    let sd = dims(itn, source).unwrap_or_default();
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
    tensor(itn, &shape, Shaped::elem_of(source, itn), encoding(itn, source))
}

/// `tensor.gather`：`GatherOp::verify`
pub struct Gather;

impl Constraint<(Ty, Ty, &Attribute<'static>, Ty)> for Gather {
    fn check(itn: &Interners, (source, indices, gd, result): (Ty, Ty, &Attribute<'static>, Ty)) -> Result<(), String> {
        let src = source;
        let (Some(sd), Some(id)) = (dims(itn, src), dims(itn, indices)) else { return Ok(()) };
        let gd = statics(gd);
        gather_dims(&gd, &id, sd.len(), "gather", "source")?;
        let (full, reduced) = (gather_type(itn, src, &id, &gd, false), gather_type(itn, src, &id, &gd, true));
        if result != full && result != reduced {
            return Err(format!("result type mismatch: expected '{full}' or its rank-reduced variant '{reduced}' (got: '{result}')", result = Printer::type_text(itn, result), full = Printer::type_text(itn, full), reduced = Printer::type_text(itn, reduced)));
        }
        Ok(())
    }
}

/// `tensor.scatter`：`ScatterOp::verify`
pub struct Scatter;

impl Constraint<(Ty, Ty, Ty, &Attribute<'static>, &bool)> for Scatter {
    fn check(itn: &Interners, (source, dest, indices, sd_attr, unique): (Ty, Ty, Ty, &Attribute<'static>, &bool)) -> Result<(), String> {
        let dst = dest;
        let (Some(dd), Some(id)) = (dims(itn, dst), dims(itn, indices)) else { return Ok(()) };
        let sdims = statics(sd_attr);
        gather_dims(&sdims, &id, dd.len(), "scatter", "dest")?;
        if !*unique {
            return Err(String::from("requires 'unique' attribute to be set"));
        }
        let src = source;
        let (full, reduced) = (gather_type(itn, dst, &id, &sdims, false), gather_type(itn, dst, &id, &sdims, true));
        if src != full && src != reduced {
            return Err(format!("source type mismatch: expected '{full}' or its rank-reduced variant '{reduced}' (got: '{src}')", src = Printer::type_text(itn, src), full = Printer::type_text(itn, full), reduced = Printer::type_text(itn, reduced)));
        }
        Ok(())
    }
}
