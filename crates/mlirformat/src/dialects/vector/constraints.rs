//! vector 方言自己的结构约束（`VectorOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4）。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, Dim, MemRefType, OpId, ShapedKind, ShapedType as _, Type, ValueId};

use crate::constraint::type_constraint;
use crate::{Constraint, SsaCfg};

/// vector 类型的各维与 scalable 标记
fn vector(ty: &Type<'_>) -> Option<(Vec<i64>, Vec<bool>)> {
    let s = ty.shaped().filter(|s| s.kind == ShapedKind::Vector)?;
    let shape = s.shape.as_ref()?;
    Some((shape.iter().map(i64::from).collect(), shape.iter().map(|d| matches!(d, Dim::Scalable(_))).collect()))
}

fn rank(ty: &Type<'_>) -> Option<usize> {
    vector(ty).map(|(d, _)| d.len())
}

fn statics(a: &Attribute<'_>) -> Vec<i64> {
    a.ints().unwrap_or_default()
}

/// 上游 `isValidPositiveIndexOrPoison`（毒值下标为 -1）
fn valid_index(i: i64, size: i64) -> bool {
    i == -1 || (0..size).contains(&i)
}

/// 上游 `isSupportedCombiningKind`
fn supported_kind(kind: &str, elem: &Type<'_>) -> bool {
    let int = matches!(elem, Type::Integer { .. } | Type::Index);
    let float = matches!(elem, Type::Float(_));
    match kind {
        "add" | "mul" => int || float,
        "minui" | "minsi" | "maxui" | "maxsi" | "and" | "or" | "xor" => int,
        "minnumf" | "maxnumf" | "minimumf" | "maximumf" => float,
        _ => false,
    }
}

fn kind_name<'k>(a: &'k Attribute<'_>) -> &'k str {
    a.case_of("vector.kind").unwrap_or("")
}

fn scalable_dim(n: i64, s: bool) -> String {
    if s { format!("[{n}]") } else { format!("{n}") }
}

/// `vector.broadcast`：`BroadcastOp::verify`（`isBroadcastableTo`）
pub struct Broadcast;

impl Constraint<(&ValueId, &Type<'static>)> for Broadcast {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, result): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        let Some((dd, ds)) = vector(result) else { return Ok(()) };
        let Some((sd, ss)) = vector(src) else {
            if src == result.element_type() {
                return Ok(());
            }
            return Err(String::from("source type is not a vector"));
        };
        if sd.len() > dd.len() {
            return Err(String::from("source rank higher than destination rank"));
        }
        let lead = dd.len() - sd.len();
        for i in 0..sd.len() {
            let (s, d, sf, df) = (sd[i], dd[lead + i], ss[i], ds[lead + i]);
            let bad = (s != 1 && s != d) || (s == 1 && sf && d != 1) || (sf != df && (s != 1 || sf));
            if bad {
                return Err(format!("dimension mismatch ({} vs. {})", scalable_dim(s, sf), scalable_dim(d, df)));
            }
        }
        Ok(())
    }
}

/// 下标位置：动态标记数、个数、范围（`ExtractOp::verify` / `InsertOp::verify` 共用）
fn positions(dynamic: &[ValueId], statics_: &[i64], dims: &[i64], dest: bool) -> Result<(), String> {
    let marks = statics_.iter().filter(|p| **p == Dim::DYNAMIC).count();
    if !dest && marks != dynamic.len() {
        return Err(String::from("mismatch between dynamic and static positions (kDynamic marker but no corresponding dynamic position) -- this can only happen due to an incorrect fold/rewrite"));
    }
    if statics_.len() > dims.len() {
        return Err(if dest { String::from("expected position attribute of rank no greater than dest vector rank") } else { String::from("expected position attribute of rank no greater than vector rank") });
    }
    Ok(())
}

fn position_bounds(statics_: &[i64], dims: &[i64], dest: bool) -> Result<(), String> {
    for (i, (&p, &n)) in statics_.iter().zip(dims).enumerate() {
        if p != Dim::DYNAMIC && !valid_index(p, n) {
            let what = if dest { "dest vector dimension" } else { "vector dimension or poison (-1)" };
            return Err(format!("expected position attribute #{} to be a non-negative integer smaller than the corresponding {what}", i + 1));
        }
    }
    Ok(())
}

/// `vector.extract`：`ExtractOp::verify`
pub struct ExtractPosition;

impl Constraint<(&ValueId, &Vec<ValueId>, &Attribute<'static>, &Type<'static>)> for ExtractPosition {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, dynamic, position, result): (&ValueId, &Vec<ValueId>, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        if rank(result) == Some(0) {
            return Err(String::from("expected a scalar instead of a 0-d vector as the result type"));
        }
        let Some((dims, _)) = vector(ssa.value(*source).ty()) else { return Ok(()) };
        let pos = statics(position);
        positions(dynamic, &pos, &dims, false)?;
        position_bounds(&pos, &dims, false)
    }
}

/// `vector.insert`：`InsertOp::verify`
pub struct InsertPosition;

impl Constraint<(&ValueId, &ValueId, &Attribute<'static>)> for InsertPosition {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (value, dest, position): (&ValueId, &ValueId, &Attribute<'static>)) -> Result<(), String> {
        let src = ssa.value(*value).ty();
        let sr = rank(src);
        if sr == Some(0) {
            return Err(String::from("expected a scalar instead of a 0-d vector as the source operand"));
        }
        let Some((dims, _)) = vector(ssa.value(*dest).ty()) else { return Ok(()) };
        let pos = statics(position);
        positions(&[], &pos, &dims, true)?;
        match sr {
            Some(r) if r + pos.len() != dims.len() => return Err(String::from("expected position attribute rank + source rank to match dest vector rank")),
            None if pos.len() != dims.len() => return Err(String::from("expected position attribute rank to match the dest vector rank")),
            _ => {}
        }
        position_bounds(&pos, &dims, true)
    }
}

/// `vector.shuffle`：`ShuffleOp::verify`
pub struct ShuffleMask;

impl Constraint<(&ValueId, &ValueId, &Attribute<'static>, &Type<'static>)> for ShuffleMask {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (v1, v2, mask, result): (&ValueId, &ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let (Some((a, _)), Some((b, _)), Some((r, _))) = (vector(ssa.value(*v1).ty()), vector(ssa.value(*v2).ty()), vector(result)) else { return Ok(()) };
        let zero_d = a.is_empty() && b.is_empty() && r.len() == 1;
        if !zero_d && (a.len() != r.len() || b.len() != r.len()) {
            return Err(String::from("rank mismatch"));
        }
        if (1..a.len()).any(|i| r[i] != a[i] || a[i] != b[i]) {
            return Err(String::from("dimension mismatch"));
        }
        let mask = statics(mask);
        if mask.is_empty() {
            return Err(String::from("invalid mask length"));
        }
        if mask.len() as i64 != r[0] {
            return Err(String::from("mask length mismatch"));
        }
        let size = a.first().copied().unwrap_or(1) + b.first().copied().unwrap_or(1);
        if let Some(i) = mask.iter().position(|m| !valid_index(*m, size)) {
            return Err(format!("mask index #{} out of range", i + 1));
        }
        Ok(())
    }
}

/// 上游 `isIntegerArrayAttrConfinedToShape`
fn confined_to_shape(xs: &[i64], shape: &[i64], name: &str, half_open: bool, min: i64) -> Result<(), String> {
    for (i, (&v, &n)) in xs.iter().zip(shape).enumerate() {
        let max = if half_open { n } else { n + 1 };
        if v < min || v >= max {
            return Err(format!("expected {name} dimension {i} to be confined to [{min}, {max})"));
        }
    }
    Ok(())
}

/// 步长只能是 1（上游 `isIntegerArrayAttrConfinedToRange(strides, 1, 1, .., halfOpen = false)`）
fn unit_strides(xs: &[i64]) -> Result<(), String> {
    match xs.iter().any(|v| *v != 1) {
        true => Err(String::from("expected strides to be confined to [1, 2)")),
        false => Ok(()),
    }
}

/// 上游 `isSumOfIntegerArrayAttrConfinedToShape`
fn sum_confined(a: &[i64], b: &[i64], shape: &[i64], n1: &str, n2: &str, min: i64) -> Result<(), String> {
    for (i, ((&x, &y), &n)) in a.iter().zip(b).zip(shape).enumerate() {
        if x + y < 0 || x + y >= n + 1 {
            return Err(format!("expected sum({n1}, {n2}) dimension {i} to be confined to [{min}, {})", n + 1));
        }
    }
    Ok(())
}

/// `vector.extract_strided_slice`：`ExtractStridedSliceOp::verify`
pub struct ExtractStridedSlice;

impl Constraint<(&ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)> for ExtractStridedSlice {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, offsets, sizes, strides, result): (&ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        let Some((shape, scalable)) = vector(src) else { return Ok(()) };
        let (o, s, t) = (statics(offsets), statics(sizes), statics(strides));
        if o.len() != s.len() || o.len() != t.len() {
            return Err(String::from("expected offsets, sizes and strides attributes of same size"));
        }
        for (xs, name) in [(&o, "offsets"), (&s, "sizes"), (&t, "strides")] {
            if xs.len() > shape.len() {
                return Err(format!("expected {name} attribute of rank no greater than vector rank"));
            }
        }
        confined_to_shape(&o, &shape, "offsets", true, 0)?;
        confined_to_shape(&s, &shape, "sizes", false, 1)?;
        unit_strides(&t)?;
        sum_confined(&o, &s, &shape, "offsets", "sizes", 0)?;
        let dims: Vec<i64> = s.iter().copied().chain(shape[s.len()..].iter().copied()).collect();
        let expected = Type::vector(&dims, &scalable, src.element_type().clone());
        if *result != expected {
            return Err(format!("expected result type to be '{expected}'"));
        }
        for (i, &n) in s.iter().enumerate() {
            if scalable[i] && n != shape[i] {
                return Err(format!("expected size at idx={i} to match the corresponding base size from the input vector ({n} vs {})", shape[i]));
            }
        }
        Ok(())
    }
}

/// `vector.insert_strided_slice`：`InsertStridedSliceOp::verify`
pub struct InsertStridedSlice;

impl Constraint<(&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>)> for InsertStridedSlice {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (value, dest, offsets, strides): (&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        let (Some((sd, ss)), Some((dd, ds))) = (vector(ssa.value(*value).ty()), vector(ssa.value(*dest).ty())) else { return Ok(()) };
        let (o, t) = (statics(offsets), statics(strides));
        if o.len() != dd.len() {
            return Err(String::from("expected offsets of same size as destination vector rank"));
        }
        if t.len() != sd.len() {
            return Err(String::from("expected strides of same size as source vector rank"));
        }
        if sd.len() > dd.len() {
            return Err(String::from("expected source rank to be no greater than destination rank"));
        }
        let lead = dd.len() - sd.len();
        let as_dest: Vec<i64> = core::iter::repeat_n(0, lead).chain(sd.iter().copied()).collect();
        confined_to_shape(&o, &dd, "offsets", true, 0)?;
        unit_strides(&t)?;
        sum_confined(&o, &as_dest, &dd, "offsets", "source vector shape", 1)?;
        for i in 0..sd.len() {
            if ss[i] != ds[i + lead] {
                return Err(format!("mismatching scalable flags (at source vector idx={i})"));
            }
            if ss[i] && sd[i] != dd[i + lead] {
                return Err(format!("expected size at idx={i} to match the corresponding base size from the input vector ({} vs {})", sd[i], dd[i + lead]));
            }
        }
        Ok(())
    }
}

/// `vector.shape_cast`：`ShapeCastOp::verify`
pub struct ShapeCast;

impl Constraint<(&ValueId, &Type<'static>)> for ShapeCast {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, result): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        let (Some((sd, ss)), Some((rd, rs))) = (vector(src), vector(result)) else { return Ok(()) };
        if src.element_type() != result.element_type() {
            return Err(format!("source element type ('{}') does not match result element type ('{}')", src.element_type(), result.element_type()));
        }
        let (sn, rn) = (sd.iter().product::<i64>(), rd.iter().product::<i64>());
        if sn != rn {
            return Err(format!("has different number of elements at source ({sn}) and result ({rn})"));
        }
        let (a, b) = (ss.iter().filter(|s| **s).count(), rs.iter().filter(|s| **s).count());
        if a != b {
            return Err(format!("has different number of scalable dims at source ({a}) and result ({b})"));
        }
        Ok(())
    }
}

/// `vector.bitcast`：`BitCastOp::verify`
pub struct BitCast;

impl Constraint<(&ValueId, &Type<'static>)> for BitCast {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, result): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        let (Some((sd, _)), Some((rd, _))) = (vector(src), vector(result)) else { return Ok(()) };
        if let Some(i) = (0..sd.len().saturating_sub(1)).find(|&i| sd[i] != rd.get(i).copied().unwrap_or(-1)) {
            return Err(format!("dimension size mismatch at: {i}"));
        }
        let (Some(sb), Some(rb)) = (src.bit_width(), result.bit_width()) else { return Ok(()) };
        if sd.is_empty() {
            if sb != rb {
                return Err(String::from("source/result bitwidth of the 0-D vector element types must be equal"));
            }
        } else if i64::from(sb) * sd[sd.len() - 1] != i64::from(rb) * rd.last().copied().unwrap_or(0) {
            return Err(String::from("source/result bitwidth of the minor 1-D vectors must be equal"));
        }
        Ok(())
    }
}

/// `vector.transpose`：`TransposeOp::verify`
pub struct Transpose;

impl Constraint<(&ValueId, &Attribute<'static>, &Type<'static>)> for Transpose {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, permutation, result): (&ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let (Some((sd, _)), Some((rd, _))) = (vector(ssa.value(*source).ty()), vector(result)) else { return Ok(()) };
        if sd.len() != rd.len() {
            return Err(format!("vector result rank mismatch: {}", rd.len()));
        }
        let perm = statics(permutation);
        if perm.len() != rd.len() {
            return Err(format!("transposition length mismatch: {}", perm.len()));
        }
        let mut seen = alloc::vec![false; rd.len()];
        for (i, &p) in perm.iter().enumerate() {
            if p < 0 || p as usize >= rd.len() {
                return Err(format!("transposition index out of range: {p}"));
            }
            if core::mem::replace(&mut seen[p as usize], true) {
                return Err(format!("duplicate position index: {p}"));
            }
            if rd[i] != sd[p as usize] {
                return Err(format!("dimension size mismatch at: {p}"));
            }
        }
        Ok(())
    }
}

/// `vector.constant_mask`：`ConstantMaskOp::verify`
pub struct ConstantMask;

impl Constraint<(&Attribute<'static>, &Type<'static>)> for ConstantMask {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (sizes, result): (&Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let Some((shape, scalable)) = vector(result) else { return Ok(()) };
        let sizes = statics(sizes);
        if shape.is_empty() {
            if sizes.len() != 1 {
                return Err(String::from("array attr must have length 1 for 0-D vectors"));
            }
            if sizes[0] != 0 && sizes[0] != 1 {
                return Err(String::from("mask dim size must be either 0 or 1 for 0-D vectors"));
            }
            return Ok(());
        }
        if sizes.len() != shape.len() {
            return Err(String::from("must specify array attr of size equal vector result rank"));
        }
        for (i, &n) in sizes.iter().enumerate() {
            if n < 0 || n > shape[i] {
                return Err(String::from("array attr of size out of bounds of vector result dimension size"));
            }
            if scalable[i] && n != 0 && n != shape[i] {
                return Err(String::from("only supports 'none set' or 'all set' scalable dimensions"));
            }
        }
        if sizes.contains(&0) && sizes.iter().any(|n| *n != 0) {
            return Err(String::from("expected all mask dim sizes to be zeros, as a result of conjunction with zero mask dim"));
        }
        Ok(())
    }
}

/// `vector.create_mask`：`CreateMaskOp::verify`
pub struct CreateMask;

impl Constraint<(&Vec<ValueId>, &Type<'static>)> for CreateMask {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (operands, result): (&Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        match rank(result) {
            Some(0) if operands.len() != 1 => Err(String::from("must specify exactly one operand for 0-D create_mask")),
            Some(r) if r != 0 && operands.len() != r => Err(String::from("must specify an operand for each result vector dimension")),
            _ => Ok(()),
        }
    }
}

/// `vector.reduction`：`ReductionOp::verify`
pub struct Reduction;

impl Constraint<(&ValueId, &Attribute<'static>, &Type<'static>)> for Reduction {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, kind, dest): (&ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        if let Some(r) = rank(ssa.value(*source).ty()).filter(|r| *r > 1) {
            return Err(format!("unsupported reduction rank: {r}"));
        }
        let k = kind_name(kind);
        if !supported_kind(k, dest) {
            return Err(format!("unsupported reduction type '{dest}' for kind '{k}'"));
        }
        Ok(())
    }
}

/// `vector.multi_reduction`：`MultiDimReductionOp::verify`
pub struct MultiReduction;

impl Constraint<(&ValueId, &Attribute<'static>, &Type<'static>)> for MultiReduction {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, reduction_dims, dest): (&ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        let Some((sd, ss)) = vector(src) else { return Ok(()) };
        let red = statics(reduction_dims);
        let keep: Vec<usize> = (0..sd.len()).filter(|i| !red.contains(&(*i as i64))).collect();
        let inferred = if keep.is_empty() {
            src.element_type().clone()
        } else {
            let dims: Vec<i64> = keep.iter().map(|i| sd[*i]).collect();
            let sc: Vec<bool> = keep.iter().map(|i| ss[*i]).collect();
            Type::vector(&dims, &sc, src.element_type().clone())
        };
        if *dest != inferred {
            return Err(format!("destination type '{dest}' is incompatible with source type '{src}'"));
        }
        Ok(())
    }
}

/// `vector.outerproduct`：`OuterProductOp::verify`
pub struct OuterProduct;

impl Constraint<(&ValueId, &ValueId, &Vec<ValueId>, &Option<Attribute<'static>>, &Type<'static>)> for OuterProduct {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (lhs, rhs, acc, kind, result): (&ValueId, &ValueId, &Vec<ValueId>, &Option<Attribute<'static>>, &Type<'static>)) -> Result<(), String> {
        let (Some((l, ls)), Some((r, _))) = (vector(ssa.value(*lhs).ty()), vector(result)) else { return Ok(()) };
        if l.len() != 1 {
            return Err(String::from("expected 1-d vector for operand #1"));
        }
        match vector(ssa.value(*rhs).ty()) {
            Some((b, bs)) => {
                if b.len() != 1 {
                    return Err(String::from("expected 1-d vector for operand #2"));
                }
                if r.len() != 2 {
                    return Err(String::from("expected 2-d vector result"));
                }
                if l[0] != r[0] {
                    return Err(String::from("expected #1 operand dim to match result dim #1"));
                }
                if b[0] != r[1] {
                    return Err(String::from("expected #2 operand dim to match result dim #2"));
                }
                if ls[0] && !bs[0] {
                    return Err(String::from("expected either both or only #2 operand dim to be scalable"));
                }
            }
            None => {
                if r.len() != 1 {
                    return Err(String::from("expected 1-d vector result"));
                }
                if l[0] != r[0] {
                    return Err(String::from("expected #1 operand dim to match result dim #1"));
                }
            }
        }
        if acc.first().is_some_and(|a| ssa.value(*a).ty() != result) {
            return Err(String::from("expected operand #3 of same type as result type"));
        }
        let k = kind.as_ref().map_or("add", kind_name);
        if !supported_kind(k, result.element_type()) {
            return Err(String::from("unsupported outerproduct type"));
        }
        Ok(())
    }
}

/// `vector.load` / `vector.store` 共用（上游 `verifyLoadStoreMemRefLayout` 与其后的检查）；`what` 是 `result` 或 `valueToStore`
fn load_store(vec: &Type<'_>, base: &Type<'_>, indices: usize, what: &str) -> Result<(), String> {
    let (Some((vd, vs)), Ok(m)) = (vector(vec), MemRefType::try_from(base)) else { return Ok(()) };
    let strides = m.strides_and_offset().map(|(s, _)| s);
    let scalar = !vs.contains(&true) && (vd.is_empty() || vd.iter().product::<i64>() == 1);
    if !scalar && strides.as_ref().and_then(|s| s.last()).is_some_and(|s| *s != 1) {
        return Err(String::from("most minor memref dim must have unit stride"));
    }
    if strides.as_ref().is_some_and(|s| s.iter().any(|x| *x != Dim::DYNAMIC && *x < 0)) {
        return Err(String::from("memref strides must be non-negative"));
    }
    let mr = m.dims().map_or(0, |d| d.len());
    if mr < vd.len() {
        return Err(if what == "result" { String::from("destination memref has lower rank than the result vector") } else { String::from("source memref has lower rank than the vector to store") });
    }
    let mut elem = base.element_type();
    if elem.shaped().is_some_and(|s| s.kind == ShapedKind::Vector) {
        if elem != vec {
            return Err(format!("base memref and {what} vector types should match"));
        }
        elem = elem.element_type();
    }
    if vec.element_type() != elem {
        return Err(if what == "result" { String::from("base and result element types should match") } else { String::from("base and valueToStore element type should match") });
    }
    if indices != mr {
        return Err(format!("requires {mr} indices"));
    }
    Ok(())
}

/// `vector.load`：`LoadOp::verify`
pub struct Load;

impl Constraint<(&ValueId, &Vec<ValueId>, &Type<'static>)> for Load {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (base, indices, result): (&ValueId, &Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        load_store(result, ssa.value(*base).ty(), indices.len(), "result")
    }
}

/// `vector.store`：`StoreOp::verify`
pub struct Store;

impl Constraint<(&ValueId, &ValueId, &Vec<ValueId>)> for Store {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (value, base, indices): (&ValueId, &ValueId, &Vec<ValueId>)) -> Result<(), String> {
        load_store(ssa.value(*value).ty(), ssa.value(*base).ty(), indices.len(), "valueToStore")
    }
}

// ---- 带掩码 / 收集散布 / 压缩展开的读写（上游 MaskedLoadOp / MaskedStoreOp / GatherOp / ScatterOp / ExpandLoadOp / CompressStoreOp::verify） ----

/// memref 有负的静态步长（上游 `memref::hasNegativeStaticStride`）
fn negative_stride(ty: &Type<'_>) -> bool {
    MemRefType::try_from(ty).ok().and_then(|m| m.strides_and_offset()).is_some_and(|(s, _)| s.iter().any(|&x| x != Dim::DYNAMIC && x < 0))
}

/// 上游 `verifyElementTypesMatch`
fn elems_match(lhs: &Type<'_>, rhs: &Type<'_>, ln: &str, rn: &str) -> Result<(), String> {
    let (a, b) = (lhs.element_type(), rhs.element_type());
    if a != b {
        return Err(format!("{ln} element type ({a}) does not match {rn} element type ({b})"));
    }
    Ok(())
}

fn shape_of(ty: &Type<'_>) -> Option<Vec<Dim>> {
    ty.shape().map(<[Dim]>::to_vec)
}

/// 基址、下标个数、元素类型、掩码形状（`what` 为 "result" / "valueToStore"）；`pass` 为读的 pass_thru
fn masked(ssa: &SsaCfg<'_>, base: &ValueId, indices: usize, mask: &ValueId, vec: &Type<'_>, pass: Option<&ValueId>, what: &str, strides: bool) -> Result<(), String> {
    let mem = ssa.value(*base).ty();
    if strides && negative_stride(mem) {
        return Err(String::from("memref strides must be non-negative"));
    }
    elems_match(mem, vec, "base", what)?;
    let r = mem.shape().map_or(0, <[Dim]>::len);
    if indices != r {
        return Err(format!("requires {r} indices"));
    }
    if shape_of(vec) != shape_of(ssa.value(*mask).ty()) {
        return Err(format!("expected {what} shape to match mask shape"));
    }
    if let Some(p) = pass {
        if ssa.value(*p).ty() != vec {
            return Err(String::from("expected pass_thru of same type as result type"));
        }
    }
    Ok(())
}

/// `vector.maskedload`
pub struct MaskedLoad;

impl Constraint<(&ValueId, &Vec<ValueId>, &ValueId, &ValueId, &Type<'static>)> for MaskedLoad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (base, indices, mask, pass, result): (&ValueId, &Vec<ValueId>, &ValueId, &ValueId, &Type<'static>)) -> Result<(), String> {
        masked(ssa, base, indices.len(), mask, result, Some(pass), "result", true)
    }
}

/// `vector.maskedstore`
pub struct MaskedStore;

impl Constraint<(&ValueId, &Vec<ValueId>, &ValueId, &ValueId)> for MaskedStore {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (base, indices, mask, value): (&ValueId, &Vec<ValueId>, &ValueId, &ValueId)) -> Result<(), String> {
        masked(ssa, base, indices.len(), mask, ssa.value(*value).ty(), None, "valueToStore", true)
    }
}

/// `vector.expandload`
pub struct ExpandLoad;

impl Constraint<(&ValueId, &Vec<ValueId>, &ValueId, &ValueId, &Type<'static>)> for ExpandLoad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (base, indices, mask, pass, result): (&ValueId, &Vec<ValueId>, &ValueId, &ValueId, &Type<'static>)) -> Result<(), String> {
        masked(ssa, base, indices.len(), mask, result, Some(pass), "result", false)
    }
}

/// `vector.compressstore`
pub struct CompressStore;

impl Constraint<(&ValueId, &Vec<ValueId>, &ValueId, &ValueId)> for CompressStore {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (base, indices, mask, value): (&ValueId, &Vec<ValueId>, &ValueId, &ValueId)) -> Result<(), String> {
        masked(ssa, base, indices.len(), mask, ssa.value(*value).ty(), None, "valueToStore", false)
    }
}

/// 收集 / 散布（`what` 为 "result" / "valueToStore"）
fn gather_scatter(ssa: &SsaCfg<'_>, base: &ValueId, offsets: usize, indices: &ValueId, mask: &ValueId, vec: &Type<'_>, pass: Option<&ValueId>, alignment: &Option<Attribute<'static>>, what: &str) -> Result<(), String> {
    let b = ssa.value(*base).ty();
    let kind = b.shaped().map(|s| (s.kind, s.shape.is_some()));
    if !matches!(kind, Some((ShapedKind::MemRef, _) | (ShapedKind::Tensor, true))) {
        return Err(String::from("requires base to be a memref or ranked tensor type"));
    }
    if negative_stride(b) {
        return Err(String::from("memref strides must be non-negative"));
    }
    elems_match(b, vec, "base", what)?;
    let r = b.shape().map_or(0, <[Dim]>::len);
    if offsets != r {
        return Err(format!("requires {r} indices"));
    }
    if shape_of(vec) != shape_of(ssa.value(*indices).ty()) {
        return Err(format!("expected {what} dim to match indices dim"));
    }
    if shape_of(vec) != shape_of(ssa.value(*mask).ty()) {
        return Err(format!("expected {what} dim to match mask dim"));
    }
    if let Some(p) = pass {
        if ssa.value(*p).ty() != vec {
            return Err(String::from("expected pass_thru of same type as result type"));
        }
    }
    if alignment.is_some() && kind.map(|k| k.0) != Some(ShapedKind::MemRef) {
        return Err(String::from("alignment is only supported for memref bases, not tensor bases"));
    }
    Ok(())
}

/// `vector.gather`
pub struct Gather;

impl Constraint<(&ValueId, &Vec<ValueId>, &ValueId, &ValueId, &ValueId, &Option<Attribute<'static>>, &Type<'static>)> for Gather {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (base, offsets, indices, mask, pass, align, result): (&ValueId, &Vec<ValueId>, &ValueId, &ValueId, &ValueId, &Option<Attribute<'static>>, &Type<'static>)) -> Result<(), String> {
        gather_scatter(ssa, base, offsets.len(), indices, mask, result, Some(pass), align, "result")
    }
}

/// `vector.scatter`
pub struct Scatter;

impl Constraint<(&ValueId, &Vec<ValueId>, &ValueId, &ValueId, &ValueId, &Option<Attribute<'static>>)> for Scatter {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (base, offsets, indices, mask, value, align): (&ValueId, &Vec<ValueId>, &ValueId, &ValueId, &ValueId, &Option<Attribute<'static>>)) -> Result<(), String> {
        gather_scatter(ssa, base, offsets.len(), indices, mask, ssa.value(*value).ty(), None, align, "valueToStore")
    }
}

/// `vector.type_cast`：恒等布局、同内存空间、底层标量相同、展开后的形状相同
pub struct TypeCast;

impl Constraint<(&ValueId, &Type<'static>)> for TypeCast {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (memref, result): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*memref).ty();
        let (Ok(s), Ok(r)) = (MemRefType::try_from(src), MemRefType::try_from(result)) else { return Ok(()) };
        if s.layout().is_some_and(|l| !l.is_identity_map()) {
            return Err(String::from("expects operand to be a memref with identity layout"));
        }
        if r.layout().is_some_and(|l| !l.is_identity_map()) {
            return Err(String::from("expects result to be a memref with identity layout"));
        }
        if s.memory_space() != r.memory_space() {
            return Err(String::from("expects result in same memory space"));
        }
        let scalar = |t: &Type<'_>| t.element_type().element_type().to_static();
        if scalar(src) != scalar(result) {
            return Err(format!("expects result and operand with same underlying scalar type: {result}"));
        }
        // 上游 extractShape：memref 的形状接上元素 vector 的形状
        let flat = |t: &Type<'_>| -> Vec<i64> {
            let mut d = t.dims().unwrap_or_default();
            d.extend(t.element_type().dims().unwrap_or_default());
            d
        };
        if flat(src) != flat(result) {
            return Err(format!("expects concatenated result and operand shapes to be equal: {result}"));
        }
        Ok(())
    }
}

// ---- vector.contract / print / scalable.extract / step（SPEC 12.13 补齐）----

type_constraint!(
    #[doc = "`VectorStepElementType`：`index` 或至少 8 位的无符号性整数（`vector.step` 的结果元素）"]
    VectorStepElementType,
    "index or signless integer of at least 8 bits",
    |ty| matches!(ty, Type::Index) || matches!(ty, Type::Integer { signedness: mlircontext::Signedness::Signless, width } if *width >= 8)
);

/// `vector.contract`（`ContractionOp` 的两条 PredOpTrait 与 `verify` 的前半）：lhs / rhs 元素类型相同、acc / 结果元素类型相同、
/// 整数元素须无符号性；三个索引映射各自没有符号、输入个数是迭代器个数、输出个数是对应操作数的秩、是投影置换；至少一对收缩维。
/// 收缩 / 批维映射的配对、acc 与结果的形状、组合方式与元素类型的搭配（`verifyDimMap` / `verifyOutputShape` /
/// `isSupportedCombiningKind`）还没搬
pub struct Contract;

impl Constraint<(&ValueId, &ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Type<'static>)> for Contract {
    fn check(
        _: &Context,
        ssa: &SsaCfg<'_>,
        _: OpId,
        (lhs, rhs, acc, maps, iters, result): (&ValueId, &ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Type<'static>),
    ) -> Result<(), String> {
        let (lt, rt, at) = (ssa.value(*lhs).ty(), ssa.value(*rhs).ty(), ssa.value(*acc).ty());
        if lt.element_type() != rt.element_type() {
            return Err(String::from("failed to verify that lhs and rhs have same element type"));
        }
        if result.element_type() != at.element_type() {
            return Err(String::from("failed to verify that third operand acc and result have same element type"));
        }
        if matches!(lt.element_type(), Type::Integer { signedness, .. } if *signedness != mlircontext::Signedness::Signless) {
            return Err(String::from("only supports signless integer types"));
        }
        let Attribute::Array(ms) = maps else { return Ok(()) };
        if ms.len() != 3 {
            return Err(String::from("expected an indexing map for each vector operand"));
        }
        let Attribute::Array(its) = iters else { return Ok(()) };
        let n = its.len();
        let mut am = Vec::new();
        for (i, (m, t)) in ms.iter().zip([lt, rt, at]).enumerate() {
            let Ok(m) = mlircontext::AffineMap::try_from(m) else { return Ok(()) };
            if m.syms != 0 {
                return Err(format!("expected indexing map {i} to have no symbols"));
            }
            let r = rank(t).unwrap_or(0);
            if m.dims as usize != n {
                return Err(format!("expected indexing map {i} to have {n} number of inputs"));
            }
            if m.results.len() != r {
                return Err(format!("expected indexing map {i} to have {r} number of outputs"));
            }
            if !m.is_projected_permutation() {
                return Err(format!("expected indexing map {i} to be a projected permutation of its inputs"));
            }
            am.push(m);
        }
        // 收缩维：迭代器是 reduction、lhs 与 rhs 的映射都用到它（上游 getContractingDimMap）
        let reduction = |d: usize| its.get(d).and_then(|x| x.case_of("vector.iterator_type")) == Some("reduction");
        let uses = |m: &mlircontext::AffineMap, d: usize| m.results.iter().any(|e| matches!(e, mlircontext::AffineExpr::Dim(x) if *x as usize == d));
        if !(0..n).any(|d| reduction(d) && uses(&am[0], d) && uses(&am[1], d)) {
            return Err(String::from("expected at least one contracting dimension pair"));
        }
        Ok(())
    }
}

/// `vector.scalable.extract`：位置是结果长度的倍数（ODS 的 PredOpTrait）
pub struct ScalableExtract;

impl Constraint<(&Attribute<'static>, &Type<'static>)> for ScalableExtract {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (pos, result): (&Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let (Some(p), Some((dims, _))) = (pos.as_i64(), vector(result)) else { return Ok(()) };
        let len: i64 = dims.iter().product();
        if len != 0 && p % len != 0 {
            return Err(String::from("failed to verify that position is a multiple of the result length."));
        }
        Ok(())
    }
}

/// `vector.print`：打印字符串时不能给 source、标点只能是缺省的换行（ODS 的 PredOpTrait）
pub struct PrintString;

impl Constraint<(&Vec<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for PrintString {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (source, punct, lit): (&Vec<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), String> {
        let newline = punct.as_ref().is_none_or(|p| p.case_of("vector.punctuation") == Some("newline"));
        if lit.is_some() && (!source.is_empty() || !newline) {
            return Err(String::from("failed to verify that `source` or `punctuation` are not set when printing strings"));
        }
        Ok(())
    }
}
