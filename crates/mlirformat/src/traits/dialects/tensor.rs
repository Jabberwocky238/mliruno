//! tensor 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `TensorOps.cpp`。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Context, ShapedKind, Ty, TypeData};

use crate::{Const, Constraint, Printer};
use crate::shaped::Shaped;
use crate::traits::{in_bounds_slice, rank_reduction_mask, reassociation};

/// 类型的查询，`traits` 与 `verifys` 里的约束共用
pub(crate) struct TensorTy;

impl TensorTy {
    /// 有秩 tensor 的各维（动态为 `Shaped::DYNAMIC`）
    pub(crate) fn dims(ctx: &Context, ty: Ty) -> Option<Vec<i64>> {
        Shaped::tensor(ty, ctx)?;
        Shaped::dims_of(ty, ctx)
    }

    pub(crate) fn statics(ctx: &Context, a: Attr) -> Vec<i64> {
        Const::ints_of(ctx, a).unwrap_or_default()
    }

    /// 建有秩 tensor 类型：各维、元素、其它附加（编码）
    pub(crate) fn tensor(ctx: &Context, shape: &[i64], elem: Ty, extras: &[Attr]) -> Ty {
        let shape = shape.iter().map(|&n| Shaped::dim(n)).collect();
        ctx.ty(TypeData::Shaped { kind: ShapedKind::Tensor, shape: Some(shape), elem, extras: extras.into() })
    }

    pub(crate) fn encoding(ctx: &Context, ty: Ty) -> &[Attr] {
        Shaped::of(ty, ctx).map(|s| s.extras).unwrap_or_default()
    }

    /// 切片的公共部分：`whole` 按静态大小推出切片类型、与 `part` 比较，再查越界
    pub(crate) fn slice(ctx: &Context, whole: Ty, part: Ty, so: Attr, ss: Attr, st: Attr) -> Result<(), String> {
        let Some(wd) = TensorTy::dims(ctx, whole) else { return Ok(()) };
        let sizes = TensorTy::statics(ctx, ss);
        let expected = TensorTy::tensor(ctx, &sizes, Shaped::elem_of(whole, ctx), TensorTy::encoding(ctx, whole));
        TensorTy::slice_type(ctx, expected, part)?;
        in_bounds_slice(&wd, &TensorTy::statics(ctx, so), &sizes, &TensorTy::statics(ctx, st))
    }

    /// 上游 `produceSliceErrorMsg`：`candidate` 是 `expected` 本身或其降秩
    pub(crate) fn slice_type(ctx: &Context, expected: Ty, candidate: Ty) -> Result<(), String> {
        if expected == candidate {
            return Ok(());
        }
        let (Some(ed), Some(cd)) = (TensorTy::dims(ctx, expected), TensorTy::dims(ctx, candidate)) else { return Ok(()) };
        if cd.len() > ed.len() {
            return Err(String::from("expected rank to be smaller or equal to the other rank. "));
        }
        if rank_reduction_mask(&ed, &cd).is_none() {
            return Err(format!("expected type to be '{expected}' or a rank-reduced version. (size mismatch) ", expected = Printer::type_text(ctx, expected)));
        }
        if Shaped::elem_of(expected, ctx) != Shaped::elem_of(candidate, ctx) {
            return Err(format!("expected element type to be '{}'", Printer::type_text(ctx, Shaped::elem_of(expected, ctx))));
        }
        Ok(())
    }
}

/// `tensor.extract`：下标个数等于秩
pub struct ExtractIndices;

impl Constraint<(Ty, &[Ty])> for ExtractIndices {
    fn check(ctx: &Context, (t, indices): (Ty, &[Ty])) -> Result<(), String> {
        match TensorTy::dims(ctx, t) {
            Some(d) if d.len() != indices.len() => Err(String::from("incorrect number of indices for extract_element")),
            _ => Ok(()),
        }
    }
}

/// `tensor.insert`：下标个数等于秩
pub struct InsertIndices;

impl Constraint<(Ty, &[Ty])> for InsertIndices {
    fn check(ctx: &Context, (t, indices): (Ty, &[Ty])) -> Result<(), String> {
        match TensorTy::dims(ctx, t) {
            Some(d) if d.len() != indices.len() => Err(String::from("incorrect number of indices")),
            _ => Ok(()),
        }
    }
}

/// `tensor.cast`：`CastOp::areCastCompatible`（元素相同、形状相容）
pub struct TensorCastCompatible;

impl Constraint<(Ty, Ty)> for TensorCastCompatible {
    fn check(ctx: &Context, (source, dest): (Ty, Ty)) -> Result<(), String> {
        let src = source;
        let compatible = match (TensorTy::dims(ctx, src), TensorTy::dims(ctx, dest)) {
            (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(&b).all(|(p, q)| p == q || *p == Shaped::DYNAMIC || *q == Shaped::DYNAMIC),
            _ => true,
        };
        if Shaped::elem_of(src, ctx) == Shaped::elem_of(dest, ctx) && compatible {
            return Ok(());
        }
        Err(format!("operand type '{src}' and result type '{dest}' are cast incompatible", src = Printer::type_text(ctx, src), dest = Printer::type_text(ctx, dest)))
    }
}

/// `tensor.bitcast`：元素位宽相同、形状相容（`BitcastOp::areCastCompatible`，经 `CastOpInterface` 校验）
pub struct TensorBitcastCompatible;

impl Constraint<(Ty, Ty)> for TensorBitcastCompatible {
    fn check(ctx: &Context, (source, dest): (Ty, Ty)) -> Result<(), String> {
        let src = source;
        let same_width = Shaped::bit_width_of(src, ctx).is_some() && Shaped::bit_width_of(src, ctx) == Shaped::bit_width_of(dest, ctx);
        let compatible = match (TensorTy::dims(ctx, src), TensorTy::dims(ctx, dest)) {
            (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(&b).all(|(p, q)| p == q || *p == Shaped::DYNAMIC || *q == Shaped::DYNAMIC),
            _ => true,
        };
        if same_width && compatible {
            return Ok(());
        }
        Err(format!("operand type '{src}' and result type '{dest}' are cast incompatible", src = Printer::type_text(ctx, src), dest = Printer::type_text(ctx, dest)))
    }
}

/// `tensor.from_elements`：操作数个数是结果的元素个数、类型都是结果的元素类型（ODS 的 `TypesMatchWith`）
pub struct FromElementsTypes;

impl Constraint<(&[Ty], Ty)> for FromElementsTypes {
    fn check(ctx: &Context, (elements, result): (&[Ty], Ty)) -> Result<(), String> {
        let Some(n) = TensorTy::dims(ctx, result).filter(|d| d.iter().all(|x| *x >= 0)).map(|d| d.iter().product::<i64>()) else { return Ok(()) };
        let elem = Shaped::elem_of(result, ctx);
        if usize::try_from(n).ok() == Some(elements.len()) && elements.iter().all(|v| *v == elem) {
            return Ok(());
        }
        Err(String::from("failed to verify that operand types match result element type"))
    }
}

/// `tensor.concat`：`ConcatOp::verify`
pub struct Concat;

impl Constraint<(&[Ty], &Attr, Ty)> for Concat {
    fn check(ctx: &Context, (inputs, dim, result): (&[Ty], &Attr, Ty)) -> Result<(), String> {
        if inputs.is_empty() {
            return Err(String::from("requires at least one input"));
        }
        let Some(rd) = TensorTy::dims(ctx, result) else { return Ok(()) };
        let ins: Vec<(Ty, Vec<i64>)> = inputs.iter().filter_map(|v| {
            let t = *v;
            Some((t, TensorTy::dims(ctx, t)?))
        }).collect();
        if ins.iter().any(|(_, d)| d.len() != rd.len()) {
            return Err(String::from("rank of concatenated inputs must match result rank"));
        }
        if ins.iter().any(|(t, _)| Shaped::elem_of(*t, ctx) != Shaped::elem_of(result, ctx)) {
            return Err(String::from("inputs and result element type must match"));
        }
        let dim = ctx.attr_data(*dim).as_i64().and_then(|v| usize::try_from(v).ok()).unwrap_or(usize::MAX);
        if dim >= rd.len() {
            return Err(String::from("concatenation dim must be less than the tensor rank"));
        }
        let mut sizes = alloc::vec![Shaped::DYNAMIC; rd.len()];
        for (i, size) in sizes.iter_mut().enumerate() {
            if i == dim {
                continue;
            }
            for (_, d) in &ins {
                let n = d[i];
                if n == Shaped::DYNAMIC {
                    continue;
                }
                if *size != Shaped::DYNAMIC && *size != n {
                    return Err(format!("static concatenation size mismatch along non-concatenated dimension {i}"));
                }
                *size = n;
            }
        }
        sizes[dim] = ins.iter().try_fold(0i64, |acc, (_, d)| (d[dim] != Shaped::DYNAMIC).then(|| acc + d[dim])).unwrap_or(Shaped::DYNAMIC);
        if sizes.iter().zip(&rd).any(|(i, r)| *i != Shaped::DYNAMIC && *r != Shaped::DYNAMIC && i != r) {
            let inferred = TensorTy::tensor(ctx, &sizes, Shaped::elem_of(ins[0].0, ctx), &[]);
            return Err(format!("result type '{result}'does not match inferred shape '{inferred}' static sizes", result = Printer::type_text(ctx, result), inferred = Printer::type_text(ctx, inferred)));
        }
        Ok(())
    }
}

/// `tensor.reshape`：`ReshapeOp::verify`
pub struct TensorReshape;

impl Constraint<(Ty, Ty, Ty)> for TensorReshape {
    fn check(ctx: &Context, (source, shape, result): (Ty, Ty, Ty)) -> Result<(), String> {
        let src = source;
        if Shaped::elem_of(src, ctx) != Shaped::elem_of(result, ctx) {
            return Err(String::from("element types of source and destination tensor types should be the same"));
        }
        let len = Shaped::dims_of(shape, ctx).and_then(|d| d.first().copied());
        let Some(rd) = TensorTy::dims(ctx, result) else { return Ok(()) };
        let elements = |d: &[i64]| (!d.contains(&Shaped::DYNAMIC)).then(|| d.iter().product::<i64>());
        if let (Some(sd), Some(re)) = (TensorTy::dims(ctx, src), elements(&rd)) {
            if elements(&sd).is_some_and(|se| se != re) {
                return Err(String::from("source and destination tensor should have the same number of elements"));
            }
        }
        match len {
            Some(Shaped::DYNAMIC) => Err(String::from("cannot use shape operand with dynamic length to reshape to statically-ranked tensor type")),
            Some(n) if n as usize != rd.len() => Err(String::from("length of shape operand differs from the result's tensor rank")),
            _ => Ok(()),
        }
    }
}

/// tensor 的 `verifyTensorReshapeOp`：`expanded` / `collapsed` 两边的类型与 reassociation
fn reshape_like(ctx: &Context, expanded: Ty, collapsed: Ty, groups: &[Vec<i64>]) -> Result<(), String> {
    let (Some(ed), Some(cd)) = (TensorTy::dims(ctx, expanded), TensorTy::dims(ctx, collapsed)) else { return Ok(()) };
    if ed.len() < cd.len() {
        return Err(format!("expected the expanded type, '{expanded}' to have a higher (or same) rank than the collapsed type, '{collapsed}'.", expanded = Printer::type_text(ctx, expanded), collapsed = Printer::type_text(ctx, collapsed)));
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
        if band.contains(&Shaped::DYNAMIC) {
            if cd[k] != Shaped::DYNAMIC {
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
    if !ed.contains(&Shaped::DYNAMIC) && !cd.contains(&Shaped::DYNAMIC) {
        let (en, cn) = (ed.iter().product::<i64>(), cd.iter().product::<i64>());
        if en != cn {
            return Err(format!("number of elements must be preserved: {en} != {cn}"));
        }
    }
    let mut start = 0;
    let shape: Vec<i64> = groups.iter().map(|g| {
        let band = &ed[start..start + g.len()];
        start += g.len();
        if band.contains(&Shaped::DYNAMIC) { Shaped::DYNAMIC } else { band.iter().product() }
    }).collect();
    let expected = TensorTy::tensor(ctx, &shape, Shaped::elem_of(expanded, ctx), TensorTy::encoding(ctx, expanded));
    if TensorTy::dims(ctx, expected) != TensorTy::dims(ctx, collapsed) || Shaped::elem_of(expected, ctx) != Shaped::elem_of(collapsed, ctx) {
        return Err(format!("expected collapsed type to be '{expected}', but got '{collapsed}'", expected = Printer::type_text(ctx, expected), collapsed = Printer::type_text(ctx, collapsed)));
    }
    Ok(())
}

/// `tensor.expand_shape`：`ExpandShapeOp::verify`
pub struct TensorExpandShape;

impl Constraint<(Ty, &[Ty], &Attr, &Attr, Ty)> for TensorExpandShape {
    fn check(ctx: &Context, (src, output_shape, reassoc, static_shape, result): (Ty, &[Ty], &Attr, &Attr, Ty)) -> Result<(), String> {
        let Some(rd) = TensorTy::dims(ctx, result) else { return Ok(()) };
        let st = TensorTy::statics(ctx, *static_shape);
        if st.len() != rd.len() {
            return Err(format!("expected number of static shape dims to be equal to the output rank ({}) but found {} inputs instead", rd.len(), st.len()));
        }
        let dynamic = st.iter().filter(|n| **n == Shaped::DYNAMIC).count();
        if output_shape.len() != dynamic {
            return Err(format!("mismatch in dynamic dims in output_shape and static_output_shape: static_output_shape has {dynamic} dynamic dims while output_shape has {} values", output_shape.len()));
        }
        let want = rd.iter().filter(|n| **n == Shaped::DYNAMIC).count();
        if output_shape.len() != want {
            return Err(format!("incorrect number of dynamic sizes, has {}, expected {want}", output_shape.len()));
        }
        if let Some(pos) = rd.iter().zip(&st).position(|(r, s)| *r != Shaped::DYNAMIC && r != s) {
            return Err(format!("invalid output shape provided at pos {pos}"));
        }
        reshape_like(ctx, result, src, &reassociation(ctx, *reassoc))
    }
}

/// `tensor.collapse_shape`：`CollapseShapeOp::verify`
pub struct TensorCollapseShape;

impl Constraint<(Ty, &Attr, Ty)> for TensorCollapseShape {
    fn check(ctx: &Context, (src, reassoc, result): (Ty, &Attr, Ty)) -> Result<(), String> {
        let groups = reassociation(ctx, *reassoc);
        if groups.iter().any(Vec::is_empty) {
            return Err(String::from("reassociation indices must not be empty"));
        }
        reshape_like(ctx, src, result, &groups)
    }
}

/// `tensor.extract_slice`：`ExtractSliceOp::verify`
pub struct TensorExtractSlice;

impl Constraint<(Ty, &Attr, &Attr, &Attr, Ty)> for TensorExtractSlice {
    fn check(ctx: &Context, (source, so, ss, st, result): (Ty, &Attr, &Attr, &Attr, Ty)) -> Result<(), String> {
        TensorTy::slice(ctx, source, result, *so, *ss, *st)
    }
}

/// `tensor.insert_slice`：`InsertSliceOp::verify`
pub struct TensorInsertSlice;

impl Constraint<(Ty, Ty, &Attr, &Attr, &Attr)> for TensorInsertSlice {
    fn check(ctx: &Context, (source, dest, so, ss, st): (Ty, Ty, &Attr, &Attr, &Attr)) -> Result<(), String> {
        TensorTy::slice(ctx, dest, source, *so, *ss, *st)
    }
}

/// `tensor.pad`：`PadOp::verify`
pub struct TensorPad;

impl Constraint<(Ty, &Attr, &Attr, Ty)> for TensorPad {
    fn check(ctx: &Context, (source, low, high, result): (Ty, &Attr, &Attr, Ty)) -> Result<(), String> {
        let src = source;
        let (Some(sd), Some(rd)) = (TensorTy::dims(ctx, src), TensorTy::dims(ctx, result)) else { return Ok(()) };
        let (lo, hi) = (TensorTy::statics(ctx, *low), TensorTy::statics(ctx, *high));
        if lo.len() != sd.len() || hi.len() != sd.len() {
            return Err(format!("failed to infer expectedType from sourceType '{src}', specified resultType is '{result}'", src = Printer::type_text(ctx, src), result = Printer::type_text(ctx, result)));
        }
        let inferred: Vec<i64> = (0..sd.len()).map(|i| if sd[i] == Shaped::DYNAMIC || lo[i] == Shaped::DYNAMIC || hi[i] == Shaped::DYNAMIC { Shaped::DYNAMIC } else { sd[i] + lo[i] + hi[i] }).collect();
        let expected = TensorTy::tensor(ctx, &inferred, Shaped::elem_of(src, ctx), &[]);
        if rd.len() != inferred.len() || rd.iter().zip(&inferred).any(|(r, e)| r != e && *e != Shaped::DYNAMIC) {
            return Err(format!("specified type '{result}' does not match the inferred type '{expected}'", result = Printer::type_text(ctx, result), expected = Printer::type_text(ctx, expected)));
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
fn gather_type(ctx: &Context, source: Ty, indices: &[i64], dims_: &[i64], reduced: bool) -> Ty {
    let sd = TensorTy::dims(ctx, source).unwrap_or_default();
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
    TensorTy::tensor(ctx, &shape, Shaped::elem_of(source, ctx), TensorTy::encoding(ctx, source))
}

/// `tensor.gather`：`GatherOp::verify`
pub struct TensorGather;

impl Constraint<(Ty, Ty, &Attr, Ty)> for TensorGather {
    fn check(ctx: &Context, (source, indices, gd, result): (Ty, Ty, &Attr, Ty)) -> Result<(), String> {
        let src = source;
        let (Some(sd), Some(id)) = (TensorTy::dims(ctx, src), TensorTy::dims(ctx, indices)) else { return Ok(()) };
        let gd = TensorTy::statics(ctx, *gd);
        gather_dims(&gd, &id, sd.len(), "gather", "source")?;
        let (full, reduced) = (gather_type(ctx, src, &id, &gd, false), gather_type(ctx, src, &id, &gd, true));
        if result != full && result != reduced {
            return Err(format!("result type mismatch: expected '{full}' or its rank-reduced variant '{reduced}' (got: '{result}')", result = Printer::type_text(ctx, result), full = Printer::type_text(ctx, full), reduced = Printer::type_text(ctx, reduced)));
        }
        Ok(())
    }
}

/// `tensor.scatter`：`ScatterOp::verify`
pub struct TensorScatter;

impl Constraint<(Ty, Ty, Ty, &Attr, &bool)> for TensorScatter {
    fn check(ctx: &Context, (source, dest, indices, sd_attr, unique): (Ty, Ty, Ty, &Attr, &bool)) -> Result<(), String> {
        let dst = dest;
        let (Some(dd), Some(id)) = (TensorTy::dims(ctx, dst), TensorTy::dims(ctx, indices)) else { return Ok(()) };
        let sdims = TensorTy::statics(ctx, *sd_attr);
        gather_dims(&sdims, &id, dd.len(), "scatter", "dest")?;
        if !*unique {
            return Err(String::from("requires 'unique' attribute to be set"));
        }
        let src = source;
        let (full, reduced) = (gather_type(ctx, dst, &id, &sdims, false), gather_type(ctx, dst, &id, &sdims, true));
        if src != full && src != reduced {
            return Err(format!("source type mismatch: expected '{full}' or its rank-reduced variant '{reduced}' (got: '{src}')", src = Printer::type_text(ctx, src), full = Printer::type_text(ctx, full), reduced = Printer::type_text(ctx, reduced)));
        }
        Ok(())
    }
}
