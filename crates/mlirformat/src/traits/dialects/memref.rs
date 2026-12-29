//! memref 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `MemRefOps.cpp`。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, AttrTrait, Dim, Context, ShapedKind, Ty, TypeData};

use crate::{AffineExpr, AffineMap, Const, Constraint, Printer, StridedLayout};
use crate::dialects::memref::AtomicRMWKind;
use crate::shaped::Shaped;
use crate::traits::{in_bounds_slice, rank_reduction_mask, reassociation};

/// 类型的查询，`traits` 与 `verifys` 里的约束共用
pub(crate) struct MemrefTy;

impl MemrefTy {
    pub(crate) fn memref(ctx: &Context, ty: Ty) -> Option<Shaped<'_>> {
        Shaped::memref(ty, ctx)
    }
}

/// 没有布局或恒等布局（上游 `getLayout().isIdentity()`）
fn identity(ctx: &Context, m: &Shaped<'_>) -> bool {
    m.layout(ctx).is_none_or(|l| AffineMap::is_identity_attr(ctx, l))
}

/// `AllocSymbols(symbol_operands, memref)`：符号操作数个数等于布局 `affine_map` 的符号数（`verifyAllocLikeOp`）
pub struct AllocSymbols;

impl Constraint<(&[Ty], Ty)> for AllocSymbols {
    fn check(ctx: &Context, (symbols, ty): (&[Ty], Ty)) -> Result<(), String> {
        let Some(m) = MemrefTy::memref(ctx, ty) else { return Err(String::from("result must be a memref")) };
        // 布局的符号数（上游 `getLayout().getAffineMap().getNumSymbols()`）：affine_map 取其符号数，strided 是动态的步长与偏移的个数
        let want = match m.layout(ctx) {
            Some(l) if Const::builtin(ctx, l, "strided").is_some() => m.strided(ctx).map_or(0, |l| l.strides.iter().chain([&l.offset]).filter(|x| **x == Shaped::DYNAMIC).count()),
            Some(l) if !AffineMap::is_identity_attr(ctx, l) => AffineMap::of(l, ctx).map_or(0, |map| map.syms as usize),
            _ => 0,
        };
        if symbols.len() != want {
            return Err(format!("symbol operand count does not equal memref symbol count: expected {want}, got {}", symbols.len()));
        }
        Ok(())
    }
}

/// `memref.realloc`：`ReallocOp::verify`
pub struct Realloc;

impl Constraint<(Ty, &[Ty], Ty)> for Realloc {
    fn check(ctx: &Context, (source, size, result): (Ty, &[Ty], Ty)) -> Result<(), String> {
        let src_ty = source;
        let (Some(src), Some(res)) = (MemrefTy::memref(ctx, src_ty), MemrefTy::memref(ctx, result)) else { return Ok(()) };
        if !identity(ctx, &src) {
            return Err(format!("unsupported layout for source memref type '{src_ty}'", src_ty = Printer::type_text(ctx, src_ty)));
        }
        if !identity(ctx, &res) {
            return Err(format!("unsupported layout for result memref type '{result}'", result = Printer::type_text(ctx, result)));
        }
        if src.memory_space(ctx) != res.memory_space(ctx) {
            return Err(format!("different memory spaces specified for source memref type '{src_ty}' and result memref type '{result}'", src_ty = Printer::type_text(ctx, src_ty), result = Printer::type_text(ctx, result)));
        }
        let (se, re) = (Shaped::elem_of(src_ty, ctx), Shaped::elem_of(result, ctx));
        if se != re {
            return Err(format!("source element type ('{se}') does not match result element type ('{re}')", se = Printer::type_text(ctx, se), re = Printer::type_text(ctx, re)));
        }
        let dynamic = res.shape.is_some_and(|s| s.iter().any(|d| matches!(d, Dim::Dynamic)));
        if dynamic && size.is_empty() {
            return Err(format!("missing dimension operand for result type '{result}'", result = Printer::type_text(ctx, result)));
        }
        if !dynamic && !size.is_empty() {
            return Err(format!("unnecessary dimension operand for result type '{result}'", result = Printer::type_text(ctx, result)));
        }
        Ok(())
    }
}

/// `memref.reshape`：`ReshapeOp::verify`
pub struct MemrefReshape;

impl Constraint<(Ty, Ty, Ty)> for MemrefReshape {
    fn check(ctx: &Context, (source, shape, result): (Ty, Ty, Ty)) -> Result<(), String> {
        let src_ty = source;
        if Shaped::elem_of(src_ty, ctx) != Shaped::elem_of(result, ctx) {
            return Err(String::from("element types of source and destination memref types should be the same"));
        }
        if MemrefTy::memref(ctx, src_ty).is_some_and(|m| m.shape.is_some() && !identity(ctx, &m)) {
            return Err(String::from("source memref type should have identity affine map"));
        }
        let len = Shaped::dims_of(shape, ctx).and_then(|d| d.first().copied());
        if let Some(res) = MemrefTy::memref(ctx, result).filter(|m| m.shape.is_some()) {
            if !identity(ctx, &res) {
                return Err(String::from("result memref type should have identity affine map"));
            }
            match len {
                Some(n) if n == Shaped::DYNAMIC => return Err(String::from("cannot use shape operand with dynamic length to reshape to statically-ranked memref type")),
                Some(n) if Some(n as usize) != res.rank() => return Err(String::from("length of shape operand differs from the result's memref rank")),
                _ => {}
            }
        }
        Ok(())
    }
}

/// `memref.view`：`ViewOp::verify`
pub struct View;

impl Constraint<(Ty, &[Ty], Ty)> for View {
    fn check(ctx: &Context, (base_ty, sizes, result): (Ty, &[Ty], Ty)) -> Result<(), String> {
        let (Some(base), Some(view)) = (MemrefTy::memref(ctx, base_ty), MemrefTy::memref(ctx, result)) else { return Ok(()) };
        if !identity(ctx, &base) {
            return Err(format!("unsupported map for base memref type '{base_ty}'", base_ty = Printer::type_text(ctx, base_ty)));
        }
        if !identity(ctx, &view) {
            return Err(format!("unsupported map for result memref type '{result}'", result = Printer::type_text(ctx, result)));
        }
        if base.memory_space(ctx) != view.memory_space(ctx) {
            return Err(format!("different memory spaces specified for base memref type '{base_ty}' and view memref type '{result}'", base_ty = Printer::type_text(ctx, base_ty), result = Printer::type_text(ctx, result)));
        }
        <crate::DynamicSizes as Constraint<_>>::check(ctx, (sizes, result))
    }
}

/// 上游 `CastOp::areCastCompatible`
fn cast_compatible(ctx: &Context, a: Ty, b: Ty) -> bool {
    let (Some(x), Some(y)) = (MemrefTy::memref(ctx, a), MemrefTy::memref(ctx, b)) else { return false };
    if Shaped::elem_of(a, ctx) != Shaped::elem_of(b, ctx) || x.memory_space(ctx) != y.memory_space(ctx) {
        return false;
    }
    let (Some(xs), Some(ys)) = (x.shape, y.shape) else {
        // 有一边无秩：两边都无秩不行
        return x.shape.is_some() || y.shape.is_some();
    };
    if x.layout(ctx) != y.layout(ctx) {
        let (Some((sa, oa)), Some((sb, ob))) = (x.strides_and_offset(ctx), y.strides_and_offset(ctx)) else { return false };
        let differ = |p: i64, q: i64| p != q && p != Shaped::DYNAMIC && q != Shaped::DYNAMIC;
        if sa.len() != sb.len() || differ(oa, ob) || sa.iter().zip(&sb).any(|(&p, &q)| differ(p, q)) {
            return false;
        }
    }
    xs.len() == ys.len() && xs.iter().zip(ys).all(|(p, q)| !matches!((p, q), (Dim::Static(m), Dim::Static(n)) if m != n))
}

/// `memref.cast`：`CastOpInterface` 的相容检查
pub struct MemrefCastCompatible;

impl Constraint<(Ty, Ty)> for MemrefCastCompatible {
    fn check(ctx: &Context, (source, dest): (Ty, Ty)) -> Result<(), String> {
        let src = source;
        if cast_compatible(ctx, src, dest) {
            return Ok(());
        }
        Err(format!("operand type '{src}' and result type '{dest}' are cast incompatible", src = Printer::type_text(ctx, src), dest = Printer::type_text(ctx, dest)))
    }
}

/// `memref.global`：`GlobalOp::verify`
pub struct Global;

impl Constraint<(Ty, &Option<Attr>)> for Global {
    fn check(ctx: &Context, (ty, init): (Ty, &Option<Attr>)) -> Result<(), String> {
        let Some(m) = MemrefTy::memref(ctx, ty).filter(|m| m.is_static()) else {
            return Err(format!("type should be static shaped memref, but got '{ty}'", ty = Printer::type_text(ctx, ty)));
        };
        let Some(init) = *init else { return Ok(()) };
        if init == Attr::UNIT {
            return Ok(());
        }
        let elements = matches!(ctx.attr_data(init), AttrData::Builtin { name, .. } if matches!(ctx.sym_str(*name), "dense" | "dense_resource" | "sparse"));
        if !elements {
            return Err(format!("initial value should be a unit or elements attribute, but got {}", Printer::attr_text(ctx, init)));
        }
        let Some(init_ty) = ctx.attr_data(init).own_type() else { return Ok(()) };
        let (want, got) = (Shaped::elem_of(ty, ctx), Shaped::elem_of(init_ty, ctx));
        if want != got {
            return Err(format!("initial value element expected to be of type '{want}', but was of type '{got}'", want = Printer::type_text(ctx, want), got = Printer::type_text(ctx, got)));
        }
        let (Some(ms), Some(is)) = (m.dims(), Shaped::dims_of(init_ty, ctx)) else { return Ok(()) };
        if ms != is {
            let show = |v: &[i64]| v.iter().map(|n| format!("{n}")).collect::<Vec<_>>().join(", ");
            return Err(format!("initial value shape expected to be {} but was {}", show(&ms), show(&is)));
        }
        Ok(())
    }
}

/// `memref.atomic_rmw`：`AtomicRMWOp::verify`，按种类要浮点或整数
pub struct AtomicKind;

impl Constraint<(&AtomicRMWKind, Ty)> for AtomicKind {
    fn check(ctx: &Context, (kind, value): (&AtomicRMWKind, Ty)) -> Result<(), String> {
        use AtomicRMWKind as K;
        let ty = value;
        match kind {
            K::addf | K::maximumf | K::minimumf | K::mulf if !matches!(ctx.ty_data(ty), TypeData::Float(_)) => Err(format!("with kind '{kind:?}' expects a floating-point type")),
            K::addi | K::maxs | K::maxu | K::mins | K::minu | K::muli | K::ori | K::xori | K::andi if !matches!(ctx.ty_data(ty), TypeData::Integer { .. }) => {
                Err(format!("with kind '{kind:?}' expects an integer type"))
            }
            _ => Ok(()),
        }
    }
}

/// `memref.distinct_objects`：`DistinctObjectsOp::verify`
pub struct DistinctObjects;

impl Constraint<(&[Ty], &[Ty])> for DistinctObjects {
    fn check(_: &Context, (operands, results): (&[Ty], &[Ty])) -> Result<(), String> {
        if operands.len() != results.len() || operands.iter().zip(results).any(|(v, &t)| *v != t) {
            return Err(String::from("operand types and result types must match"));
        }
        if operands.is_empty() {
            return Err(String::from("expected at least one operand"));
        }
        Ok(())
    }
}

/// `memref.assume_alignment`：对齐是 2 的幂
pub struct PowerOfTwoAlignment;

impl Constraint<(&Attr,)> for PowerOfTwoAlignment {
    fn check(ctx: &Context, (alignment,): (&Attr,)) -> Result<(), String> {
        match ctx.attr_data(*alignment).as_i64().and_then(|v| u32::try_from(v).ok()) {
            Some(v) if !v.is_power_of_two() => Err(String::from("alignment must be power of 2")),
            _ => Ok(()),
        }
    }
}

/// `memref.dma_wait`：下标个数等于 tag memref 的秩
pub struct DmaWaitIndices;

impl Constraint<(Ty, &[Ty])> for DmaWaitIndices {
    fn check(ctx: &Context, (tag, indices): (Ty, &[Ty])) -> Result<(), String> {
        match MemrefTy::memref(ctx, tag).and_then(|m| m.rank()) {
            Some(r) if r != indices.len() => Err(format!("expected tagIndices to have the same number of elements as the tagMemRef rank, expected {r}, but got {}", indices.len())),
            _ => Ok(()),
        }
    }
}

/// 动态（`Shaped::DYNAMIC`）参与即动态的加、乘（上游 `SaturatedInteger`）
fn sat_add(a: i64, b: i64) -> i64 {
    if a == Shaped::DYNAMIC || b == Shaped::DYNAMIC { Shaped::DYNAMIC } else { a.saturating_add(b) }
}

/// 同上游 `SaturatedInteger::operator*`：乘 0 总得 0（动态也一样），否则有动态就是动态
fn sat_mul(a: i64, b: i64) -> i64 {
    if a == 0 || b == 0 {
        0
    } else if a == Shaped::DYNAMIC || b == Shaped::DYNAMIC {
        Shaped::DYNAMIC
    } else {
        a.saturating_mul(b)
    }
}

/// 上游 `computeMemRefRankReductionMask`：静态大小为 1 的维先记为去掉；多了再按步长出现次数、否则按位置消歧
fn memref_rank_reduction_mask(ctx: &Context, original: &Shaped<'_>, reduced: &Shaped<'_>, sizes: &[i64]) -> Option<Vec<bool>> {
    let (orank, rrank) = (original.rank()?, reduced.rank()?);
    let mut unused: Vec<bool> = sizes.iter().map(|n| *n == 1).collect();
    unused.resize(orank, false);
    if orank == rrank {
        return Some(alloc::vec![false; orank]);
    }
    let count = |u: &[bool]| u.iter().filter(|b| **b).count();
    if count(&unused) + rrank == orank {
        return Some(unused);
    }
    let ((os, _), (cs, _)) = (original.strides_and_offset(ctx)?, reduced.strides_and_offset(ctx)?);
    let nontrivial = |s: &[i64]| s.len() > 1 && s[..s.len() - 1].iter().any(|n| *n != Shaped::DYNAMIC);
    if nontrivial(&os) || nontrivial(&cs) {
        let occurrences = |s: &[i64], v: i64| s.iter().filter(|n| **n == v).count();
        let mut left: Vec<(i64, usize)> = Vec::new();
        let mut by_stride = unused.clone();
        let mut ok = true;
        for d in 0..orank {
            if !by_stride[d] {
                continue;
            }
            let st = os[d];
            let slot = match left.iter().position(|(v, _)| *v == st) {
                Some(p) => p,
                None => {
                    left.push((st, occurrences(&os, st)));
                    left.len() - 1
                }
            };
            let cand = occurrences(&cs, st);
            if left[slot].1 > cand {
                left[slot].1 -= 1;
            } else if left[slot].1 == cand {
                by_stride[d] = false;
            } else {
                ok = false;
                break;
            }
        }
        if ok && count(&by_stride) + rrank == orank {
            return Some(by_stride);
        }
    }
    // 按位置：每个结果维匹配最左边还没用过的同大小源维
    let res = reduced.dims()?;
    let mut used = alloc::vec![false; orank];
    let mut start = 0;
    for r in res {
        let j = (start..orank).find(|&j| sizes.get(j).copied().unwrap_or(Shaped::DYNAMIC) == r)?;
        used[j] = true;
        start = j + 1;
    }
    Some(used.into_iter().map(|u| !u).collect())
}

/// `memref.subview`：`SubViewOp::verify`
pub struct SubView;

impl Constraint<(Ty, &Attr, &Attr, &Attr, Ty)> for SubView {
    fn check(ctx: &Context, (source, so, ss, st, result): (Ty, &Attr, &Attr, &Attr, Ty)) -> Result<(), String> {
        let base_ty = source;
        let (Some(base), Some(sub)) = (MemrefTy::memref(ctx, base_ty), MemrefTy::memref(ctx, result)) else { return Ok(()) };
        if base.memory_space(ctx) != sub.memory_space(ctx) {
            return Err(format!("different memory spaces specified for base memref type '{base_ty}' and subview memref type '{result}'", base_ty = Printer::type_text(ctx, base_ty), result = Printer::type_text(ctx, result)));
        }
        let Some((src_strides, src_offset)) = base.strides_and_offset(ctx) else {
            return Err(format!("base type '{base_ty}' is not strided", base_ty = Printer::type_text(ctx, base_ty)));
        };
        let (offsets, sizes, strides) = (Const::ints_of(ctx, *so).unwrap_or_default(), Const::ints_of(ctx, *ss).unwrap_or_default(), Const::ints_of(ctx, *st).unwrap_or_default());
        // 期望的结果类型（不降秩）
        let offset = offsets.iter().zip(&src_strides).fold(src_offset, |acc, (o, s)| sat_add(acc, sat_mul(*o, *s)));
        let target_strides: Vec<i64> = src_strides.iter().zip(&strides).map(|(a, b)| sat_mul(*a, *b)).collect();
        let layout = StridedLayout { strides: target_strides.clone(), offset }.attr(ctx);
        let expected = memref_type(ctx, &sizes, Shaped::elem_of(base_ty, ctx), Some(layout), base.memory_space(ctx));
        let layout_mismatch = || format!("expected result type to be '{expected}' or a rank-reduced version. (mismatch of result layout), but got '{result}'", result = Printer::type_text(ctx, result), expected = Printer::type_text(ctx, expected));
        if expected != result {
            let (Some(ed), Some(rd)) = (Shaped::dims_of(expected, ctx), Shaped::dims_of(result, ctx)) else { return Ok(()) };
            if rd.len() > ed.len() {
                return Err(format!("expected result rank to be smaller or equal to the source rank, but got '{result}'", result = Printer::type_text(ctx, result)));
            }
            if rank_reduction_mask(&ed, &rd).is_none() {
                return Err(format!("expected result type to be '{expected}' or a rank-reduced version. (mismatch of result sizes), but got '{result}'", result = Printer::type_text(ctx, result), expected = Printer::type_text(ctx, expected)));
            }
            if Shaped::elem_of(expected, ctx) != Shaped::elem_of(result, ctx) {
                return Err(format!("expected result element type to be '{}', but got '{result}'", Printer::type_text(ctx, Shaped::elem_of(expected, ctx)), result = Printer::type_text(ctx, result)));
            }
        }
        let exp = MemrefTy::memref(ctx, expected).expect("memref");
        let (Some((_, eo)), Some((rs, ro))) = (exp.strides_and_offset(ctx), sub.strides_and_offset(ctx)) else { return Err(layout_mismatch()) };
        if eo != ro {
            return Err(layout_mismatch());
        }
        let Some(unused) = memref_rank_reduction_mask(ctx, &exp, &sub, &sizes) else { return Err(layout_mismatch()) };
        let kept: Vec<i64> = target_strides.iter().zip(&unused).filter(|(_, u)| !**u).map(|(s, _)| *s).collect();
        if kept != rs {
            return Err(layout_mismatch());
        }
        let Some(shape) = base.dims() else { return Ok(()) };
        in_bounds_slice(&shape, &offsets, &sizes, &strides)
    }
}

/// `memref.reinterpret_cast`：`ReinterpretCastOp::verify`
pub struct ReinterpretCast;

impl Constraint<(Ty, &Attr, &Attr, &Attr, Ty)> for ReinterpretCast {
    fn check(ctx: &Context, (source, so, ss, st, result): (Ty, &Attr, &Attr, &Attr, Ty)) -> Result<(), String> {
        let src_ty = source;
        let (Some(src), Some(res)) = (MemrefTy::memref(ctx, src_ty), MemrefTy::memref(ctx, result)) else { return Ok(()) };
        if src.memory_space(ctx) != res.memory_space(ctx) {
            return Err(format!("different memory spaces specified for source type '{src_ty}' and result memref type '{result}'", src_ty = Printer::type_text(ctx, src_ty), result = Printer::type_text(ctx, result)));
        }
        let (se, re) = (Shaped::elem_of(src_ty, ctx), Shaped::elem_of(result, ctx));
        if se != re {
            return Err(format!("source element type ('{se}') does not match result element type ('{re}')", se = Printer::type_text(ctx, se), re = Printer::type_text(ctx, re)));
        }
        let show = |n: i64| if n == Shaped::DYNAMIC { String::from("dynamic") } else { format!("{n}") };
        let (offsets, sizes, strides) = (Const::ints_of(ctx, *so).unwrap_or_default(), Const::ints_of(ctx, *ss).unwrap_or_default(), Const::ints_of(ctx, *st).unwrap_or_default());
        for (i, (&r, &e)) in res.dims().unwrap_or_default().iter().zip(&sizes).enumerate() {
            if r != Shaped::DYNAMIC && r != e {
                return Err(format!("expected result type with size = {} instead of {r} in dim = {i}", show(e)));
            }
        }
        let Some((rs, ro)) = res.strides_and_offset(ctx) else {
            return Err(format!("expected result type to have strided layout but found '{result}'", result = Printer::type_text(ctx, result)));
        };
        let e = offsets.first().copied().unwrap_or(0);
        if ro != Shaped::DYNAMIC && ro != e {
            return Err(format!("expected result type with offset = {} instead of {ro}", show(e)));
        }
        for (i, (&r, &e)) in rs.iter().zip(&strides).enumerate() {
            if r != Shaped::DYNAMIC && r != e {
                return Err(format!("expected result type with stride = {} instead of {r} in dim = {i}", show(e)));
            }
        }
        Ok(())
    }
}

/// 建 memref 类型：各维、元素、布局（`None` 为恒等）、内存空间
fn memref_type(ctx: &Context, dims: &[i64], elem: Ty, layout: Option<Attr>, space: Option<Attr>) -> Ty {
    let extras = layout.into_iter().chain(space).collect();
    ctx.ty(TypeData::Shaped { kind: ShapedKind::MemRef, shape: Some(dims.iter().map(|n| Shaped::dim(*n)).collect()), elem, extras })
}

/// 上游 `verifyCollapsedShape`（允许一组里有多个动态维）
fn collapsed_shape(collapsed: &[i64], expanded: &[i64], groups: &[Vec<i64>]) -> Result<(), String> {
    if collapsed.len() != groups.len() {
        return Err(format!("invalid number of reassociation groups: found {}, expected {}", groups.len(), collapsed.len()));
    }
    let mut next = 0i64;
    for (c, group) in groups.iter().enumerate() {
        let mut dynamic = false;
        for &e in group {
            if e != next {
                return Err(String::from("reassociation indices must be contiguous"));
            }
            next += 1;
            let Some(&size) = usize::try_from(e).ok().and_then(|e| expanded.get(e)) else {
                return Err(format!("reassociation index {e} is out of bounds"));
            };
            dynamic |= size == Shaped::DYNAMIC;
        }
        if (collapsed[c] == Shaped::DYNAMIC) != dynamic {
            return Err(format!("collapsed dim ({c}) must be dynamic if and only if reassociation group is dynamic"));
        }
        if !dynamic {
            let size: i64 = group.iter().map(|e| expanded[*e as usize]).product();
            if size != collapsed[c] {
                return Err(format!("collapsed dim size ({}) must equal reassociation group size ({size})", collapsed[c]));
            }
        }
    }
    if collapsed.is_empty() {
        if expanded.iter().any(|d| *d != 1) {
            return Err(String::from("rank 0 memrefs can only be extended/collapsed with/from ones"));
        }
    } else if next as usize != expanded.len() {
        return Err(format!("expanded rank ({}) inconsistent with number of reassociation indices ({next})", expanded.len()));
    }
    Ok(())
}

/// `memref.expand_shape`：`ExpandShapeOp::verify`
pub struct MemrefExpandShape;

impl Constraint<(Ty, &[Ty], &Attr, &Attr, Ty)> for MemrefExpandShape {
    fn check(ctx: &Context, (src, output_shape, reassoc, static_shape, result): (Ty, &[Ty], &Attr, &Attr, Ty)) -> Result<(), String> {
        let src_ty = src;
        let (Some(s), Some(r)) = (MemrefTy::memref(ctx, src_ty), MemrefTy::memref(ctx, result)) else { return Ok(()) };
        let (Some(sd), Some(rd)) = (s.dims(), r.dims()) else { return Ok(()) };
        if sd.len() > rd.len() {
            return Err(format!("has source rank {} and result rank {}. This is not an expansion ({} > {}).", sd.len(), rd.len(), sd.len(), rd.len()));
        }
        let groups = reassociation(ctx, *reassoc);
        collapsed_shape(&sd, &rd, &groups)?;
        let layout = if identity(ctx, &s) {
            None
        } else {
            let (src_strides, offset) = s.strides_and_offset(ctx).ok_or_else(|| String::from("invalid source layout map"))?;
            let mut rev = Vec::new();
            let mut at = rd.len();
            for (group, stride) in groups.iter().zip(&src_strides).rev() {
                let mut cur = *stride;
                for _ in 0..group.len() {
                    rev.push(cur);
                    at -= 1;
                    cur = sat_mul(cur, rd[at]);
                }
            }
            let mut strides: Vec<i64> = rev.into_iter().rev().collect();
            strides.resize(rd.len(), 1);
            Some(StridedLayout { strides, offset }.attr(ctx))
        };
        let expected = memref_type(ctx, &rd, Shaped::elem_of(src_ty, ctx), layout, s.memory_space(ctx));
        if expected != result {
            return Err(format!("expected expanded type to be '{expected}' but found '{result}'", result = Printer::type_text(ctx, result), expected = Printer::type_text(ctx, expected)));
        }
        let statics = Const::ints_of(ctx, *static_shape).unwrap_or_default();
        if statics.len() != rd.len() {
            return Err(format!("expected number of static shape bounds to be equal to the output rank ({}) but found {} inputs instead", rd.len(), statics.len()));
        }
        let dynamic = statics.iter().filter(|n| **n == Shaped::DYNAMIC).count();
        if output_shape.len() != dynamic {
            return Err(format!("mismatch in dynamic dims in output_shape and static_output_shape: static_output_shape has {dynamic} dynamic dims while output_shape has {} values", output_shape.len()));
        }
        let want = rd.iter().filter(|n| **n == Shaped::DYNAMIC).count();
        if output_shape.len() != want {
            return Err(format!("incorrect number of dynamic sizes, has {}, expected {want}", output_shape.len()));
        }
        if let Some(pos) = rd.iter().zip(&statics).position(|(r, s)| *r != Shaped::DYNAMIC && r != s) {
            return Err(format!("invalid output shape provided at pos {pos}"));
        }
        Ok(())
    }
}

/// `memref.collapse_shape`：`CollapseShapeOp::verify`
pub struct MemrefCollapseShape;

impl Constraint<(Ty, &Attr, Ty)> for MemrefCollapseShape {
    fn check(ctx: &Context, (src, reassoc, result): (Ty, &Attr, Ty)) -> Result<(), String> {
        let src_ty = src;
        let (Some(s), Some(r)) = (MemrefTy::memref(ctx, src_ty), MemrefTy::memref(ctx, result)) else { return Ok(()) };
        let (Some(sd), Some(rd)) = (s.dims(), r.dims()) else { return Ok(()) };
        if sd.len() < rd.len() {
            return Err(format!("has source rank {} and result rank {}. This is not a collapse ({} < {}).", sd.len(), rd.len(), sd.len(), rd.len()));
        }
        let groups = reassociation(ctx, *reassoc);
        collapsed_shape(&rd, &sd, &groups)?;
        let layout = if identity(ctx, &s) {
            None
        } else {
            let bad = || String::from("invalid source layout map or collapsing non-contiguous dims");
            let (src_strides, offset) = s.strides_and_offset(ctx).ok_or_else(bad)?;
            let mut strides = Vec::new();
            for group in &groups {
                let mut end = group.len();
                while end > 1 && sd[group[end - 1] as usize] == 1 {
                    end -= 1;
                }
                let last = group[end - 1] as usize;
                strides.push(if sd[last] != Shaped::DYNAMIC || end == 1 { src_strides[last] } else { Shaped::DYNAMIC });
            }
            for (group, stride) in groups.iter().zip(&strides).rev() {
                let mut cur = *stride;
                for &idx in group[1..].iter().rev() {
                    let idx = idx as usize;
                    cur = sat_mul(cur, sd[idx]);
                    if sd[idx - 1] == 1 {
                        continue;
                    }
                    let src = src_strides[idx - 1];
                    if cur != Shaped::DYNAMIC && src != Shaped::DYNAMIC && cur != src {
                        return Err(bad());
                    }
                }
            }
            Some(StridedLayout { strides, offset }.attr(ctx))
        };
        let expected = memref_type(ctx, &rd, Shaped::elem_of(src_ty, ctx), layout, s.memory_space(ctx));
        if expected != result {
            return Err(format!("expected collapsed type to be '{expected}' but found '{result}'", result = Printer::type_text(ctx, result), expected = Printer::type_text(ctx, expected)));
        }
        Ok(())
    }
}

/// `memref.transpose`：`TransposeOp::verify` 的置换检查（结果类型与规范化布局的比较还没做）
pub struct TransposePermutation;

impl Constraint<(Ty, &Attr)> for TransposePermutation {
    fn check(ctx: &Context, (input, permutation): (Ty, &Attr)) -> Result<(), String> {
        let map = AffineMap::of(*permutation, ctx);
        let permutes = map.as_ref().is_some_and(|m| {
            let mut seen = alloc::vec![false; m.dims as usize];
            m.results.len() == m.dims as usize
                && m.results.iter().all(|e| match e {
                    AffineExpr::Dim(d) => seen.get_mut(*d as usize).is_some_and(|s| !core::mem::replace(s, true)),
                    _ => false,
                })
        });
        let Some(map) = map.filter(|_| permutes) else { return Err(String::from("expected a permutation map")) };
        if Some(map.dims as usize) != Shaped::dims_of(input, ctx).map(|d| d.len()) {
            return Err(String::from("expected a permutation map of same rank as the input"));
        }
        Ok(())
    }
}

/// `memref.dma_start`：操作数按 源、源下标、目标、目标下标、元素数、标记、标记下标、[步长、每段元素数] 排（`DmaStartOp::verify`）
pub struct DmaStartLayout;

impl Constraint<(&[Ty],)> for DmaStartLayout {
    fn check(ctx: &Context, (ops,): (&[Ty],)) -> Result<(), String> {
        let n = ops.len();
        if n < 4 {
            return Err(String::from("expected at least 4 operands"));
        }
        let ty = |i: usize| ops[i];
        let rank_of = |i: usize| MemrefTy::memref(ctx, ty(i)).and_then(|m| m.rank());
        let all_index = |from: usize, len: usize| (from..from + len).all(|i| ty(i) == Ty::INDEX);
        // 1. 源
        let Some(src_rank) = rank_of(0) else { return Err(String::from("expected source to be of memref type")) };
        if n < src_rank + 4 {
            return Err(format!("expected at least {} operands", src_rank + 4));
        }
        if !all_index(1, src_rank) {
            return Err(String::from("expected source indices to be of index type"));
        }
        // 2. 目标
        let dst = 1 + src_rank;
        let Some(dst_rank) = rank_of(dst) else { return Err(String::from("expected destination to be of memref type")) };
        let mut expected = src_rank + dst_rank + 4;
        if n < expected {
            return Err(format!("expected at least {expected} operands"));
        }
        if !all_index(dst + 1, dst_rank) {
            return Err(String::from("expected destination indices to be of index type"));
        }
        // 3. 元素数
        let num = dst + 1 + dst_rank;
        if ty(num) != Ty::INDEX {
            return Err(String::from("expected num elements to be of index type"));
        }
        // 4. 标记
        let tag = num + 1;
        let Some(tag_rank) = rank_of(tag) else { return Err(String::from("expected tag to be of memref type")) };
        expected += tag_rank;
        if n < expected {
            return Err(format!("expected at least {expected} operands"));
        }
        if !all_index(tag + 1, tag_rank) {
            return Err(String::from("expected tag indices to be of index type"));
        }
        if n != expected && n != expected + 2 {
            return Err(String::from("incorrect number of operands"));
        }
        // 5. 步长
        if n == expected + 2 && (ty(n - 2) != Ty::INDEX || ty(n - 1) != Ty::INDEX) {
            return Err(String::from("expected stride and num elements per stride to be of type index"));
        }
        Ok(())
    }
}
