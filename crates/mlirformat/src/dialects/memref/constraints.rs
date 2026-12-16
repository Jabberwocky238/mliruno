//! memref 方言自己的结构约束（`MemRefOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4）。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, Dim, MemRefType, OpId, RegionId, ShapedType as _, Traits, Type, ValueId};

use super::AtomicRMWKind;
use crate::constraint::{in_bounds_slice, rank_reduction_mask, reassociation};
use crate::{Constraint, SsaCfg};

fn memref<'s, 'a>(ty: &'s Type<'a>) -> Option<MemRefType<'s, 'a>> {
    MemRefType::try_from(ty).ok()
}

/// 没有布局或恒等布局（上游 `getLayout().isIdentity()`）
fn identity(m: &MemRefType<'_, '_>) -> bool {
    m.layout().is_none_or(|l| l.is_identity_map())
}

/// `AllocSymbols(symbol_operands, memref)`：符号操作数个数等于布局 `affine_map` 的符号数（`verifyAllocLikeOp`）
pub struct AllocSymbols;

impl Constraint<(&Vec<ValueId>, &Type<'static>)> for AllocSymbols {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (symbols, ty): (&Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        let Some(m) = memref(ty) else { return Err(String::from("result must be a memref")) };
        // 布局的符号数（上游 `getLayout().getAffineMap().getNumSymbols()`）：affine_map 取其符号数，strided 是动态的步长与偏移的个数
        let want = match m.layout() {
            Some(Attribute::Builtin { name, .. }) if name == "strided" => m.strided().map_or(0, |l| l.strides.iter().chain([&l.offset]).filter(|x| **x == Dim::DYNAMIC).count()),
            Some(l) if !l.is_identity_map() => mlircontext::AffineMap::try_from(l).map_or(0, |map| map.syms as usize),
            _ => 0,
        };
        if symbols.len() != want {
            return Err(format!("symbol operand count does not equal memref symbol count: expected {want}, got {}", symbols.len()));
        }
        Ok(())
    }
}

/// `AllocaScope()`：有带 `AutomaticAllocationScope` 的祖先 op（`AllocaOp::verify`）
pub struct AllocaScope;

impl Constraint<()> for AllocaScope {
    fn check(ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, (): ()) -> Result<(), String> {
        let mut at = ssa.op(op).parent_op();
        while let Some(p) = at {
            if ctx.has_trait(ssa.op(p).data(), Traits::AUTOMATIC_ALLOCATION_SCOPE) {
                return Ok(());
            }
            at = ssa.op(p).parent_op();
        }
        Err(String::from("requires an ancestor op with AutomaticAllocationScope trait"))
    }
}

/// `memref.realloc`：`ReallocOp::verify`
pub struct Realloc;

impl Constraint<(&ValueId, &Vec<ValueId>, &Type<'static>)> for Realloc {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, size, result): (&ValueId, &Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        let src_ty = ssa.value(*source).ty();
        let (Some(src), Some(res)) = (memref(src_ty), memref(result)) else { return Ok(()) };
        if !identity(&src) {
            return Err(format!("unsupported layout for source memref type '{src_ty}'"));
        }
        if !identity(&res) {
            return Err(format!("unsupported layout for result memref type '{result}'"));
        }
        if src.memory_space() != res.memory_space() {
            return Err(format!("different memory spaces specified for source memref type '{src_ty}' and result memref type '{result}'"));
        }
        let (se, re) = (src_ty.element_type(), result.element_type());
        if se != re {
            return Err(format!("source element type ('{se}') does not match result element type ('{re}')"));
        }
        let dynamic = res.shape().is_some_and(|s| s.iter().any(|d| matches!(d, Dim::Dynamic)));
        if dynamic && size.is_empty() {
            return Err(format!("missing dimension operand for result type '{result}'"));
        }
        if !dynamic && !size.is_empty() {
            return Err(format!("unnecessary dimension operand for result type '{result}'"));
        }
        Ok(())
    }
}

/// `memref.reshape`：`ReshapeOp::verify`
pub struct Reshape;

impl Constraint<(&ValueId, &ValueId, &Type<'static>)> for Reshape {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, shape, result): (&ValueId, &ValueId, &Type<'static>)) -> Result<(), String> {
        let src_ty = ssa.value(*source).ty();
        if src_ty.element_type() != result.element_type() {
            return Err(String::from("element types of source and destination memref types should be the same"));
        }
        if memref(src_ty).is_some_and(|m| m.has_rank() && !identity(&m)) {
            return Err(String::from("source memref type should have identity affine map"));
        }
        let len = ssa.value(*shape).ty().dims().and_then(|d| d.first().copied());
        if let Some(res) = memref(result).filter(|m| m.has_rank()) {
            if !identity(&res) {
                return Err(String::from("result memref type should have identity affine map"));
            }
            match len {
                Some(n) if n == Dim::DYNAMIC => return Err(String::from("cannot use shape operand with dynamic length to reshape to statically-ranked memref type")),
                Some(n) if Some(n as usize) != res.rank() => return Err(String::from("length of shape operand differs from the result's memref rank")),
                _ => {}
            }
        }
        Ok(())
    }
}

/// `memref.view`：`ViewOp::verify`
pub struct View;

impl Constraint<(&ValueId, &Vec<ValueId>, &Type<'static>)> for View {
    fn check(ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, (source, sizes, result): (&ValueId, &Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        let base_ty = ssa.value(*source).ty();
        let (Some(base), Some(view)) = (memref(base_ty), memref(result)) else { return Ok(()) };
        if !identity(&base) {
            return Err(format!("unsupported map for base memref type '{base_ty}'"));
        }
        if !identity(&view) {
            return Err(format!("unsupported map for result memref type '{result}'"));
        }
        if base.memory_space() != view.memory_space() {
            return Err(format!("different memory spaces specified for base memref type '{base_ty}' and view memref type '{result}'"));
        }
        <crate::DynamicSizes as Constraint<_>>::check(ctx, ssa, op, (sizes, result))
    }
}

/// 上游 `CastOp::areCastCompatible`
fn cast_compatible(a: &Type<'_>, b: &Type<'_>) -> bool {
    let (Some(x), Some(y)) = (memref(a), memref(b)) else { return false };
    if a.element_type() != b.element_type() || x.memory_space() != y.memory_space() {
        return false;
    }
    let (Some(xs), Some(ys)) = (x.shape(), y.shape()) else {
        // 有一边无秩：两边都无秩不行
        return x.has_rank() || y.has_rank();
    };
    if x.layout() != y.layout() {
        let (Some((sa, oa)), Some((sb, ob))) = (x.strides_and_offset(), y.strides_and_offset()) else { return false };
        let differ = |p: i64, q: i64| p != q && p != Dim::DYNAMIC && q != Dim::DYNAMIC;
        if sa.len() != sb.len() || differ(oa, ob) || sa.iter().zip(&sb).any(|(&p, &q)| differ(p, q)) {
            return false;
        }
    }
    xs.len() == ys.len() && xs.iter().zip(ys).all(|(p, q)| !matches!((p, q), (Dim::Static(m), Dim::Static(n)) if m != n))
}

/// `memref.cast`：`CastOpInterface` 的相容检查
pub struct CastCompatible;

impl Constraint<(&ValueId, &Type<'static>)> for CastCompatible {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, dest): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        if cast_compatible(src, dest) {
            return Ok(());
        }
        Err(format!("operand type '{src}' and result type '{dest}' are cast incompatible"))
    }
}

/// `memref.global`：`GlobalOp::verify`
pub struct Global;

impl Constraint<(&Type<'static>, &Option<Attribute<'static>>)> for Global {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (ty, init): (&Type<'static>, &Option<Attribute<'static>>)) -> Result<(), String> {
        let Some(m) = memref(ty).filter(|m| m.has_static_shape()) else {
            return Err(format!("type should be static shaped memref, but got '{ty}'"));
        };
        let Some(init) = init else { return Ok(()) };
        if matches!(init, Attribute::Unit) {
            return Ok(());
        }
        let elements = matches!(init, Attribute::Builtin { name, .. } if name == "dense" || name == "dense_resource" || name == "sparse");
        if !elements {
            return Err(format!("initial value should be a unit or elements attribute, but got {init}"));
        }
        let Some(init_ty) = init.own_type() else { return Ok(()) };
        let (want, got) = (ty.element_type(), init_ty.element_type());
        if want != got {
            return Err(format!("initial value element expected to be of type '{want}', but was of type '{got}'"));
        }
        let (Some(ms), Some(is)) = (m.dims(), init_ty.dims()) else { return Ok(()) };
        if ms != is {
            let show = |v: &[i64]| v.iter().map(|n| format!("{n}")).collect::<Vec<_>>().join(", ");
            return Err(format!("initial value shape expected to be {} but was {}", show(&ms), show(&is)));
        }
        Ok(())
    }
}

/// `memref.generic_atomic_rmw`：`GenericAtomicRMWOp::verify`（无副作用的检查只认 `NoMemoryEffect` / `AlwaysSpeculatable` 一类的 trait 位）
pub struct GenericAtomicBody;

impl Constraint<(&RegionId, &Type<'static>)> for GenericAtomicBody {
    fn check(ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, (body, result): (&RegionId, &Type<'static>)) -> Result<(), String> {
        let Some(b) = ssa.region(*body).blocks().first() else { return Ok(()) };
        let args = ssa.block(*b).args();
        if args.len() != 1 {
            return Err(String::from("expected single number of entry block arguments"));
        }
        if ssa.value(args[0]).ty() != result {
            return Err(String::from("expected block argument of the same type result type"));
        }
        let pure = |o: OpId| {
            let d = ssa.op(o).data();
            ctx.has_trait(d, Traits::NO_MEMORY_EFFECT) || ctx.has_trait(d, Traits::IS_TERMINATOR)
        };
        if ssa.op(op).preorder().skip(1).any(|o| !pure(o)) {
            return Err(String::from("body of 'memref.generic_atomic_rmw' should contain only operations with no side effects"));
        }
        Ok(())
    }
}

/// `memref.atomic_yield`：值的类型同父 op 的结果
pub struct AtomicYieldType;

impl Constraint<(&ValueId,)> for AtomicYieldType {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (result,): (&ValueId,)) -> Result<(), String> {
        let Some(parent) = ssa.op(op).parent_op() else { return Ok(()) };
        let Some(want) = ssa.op(parent).results().first() else { return Ok(()) };
        let (want, got) = (ssa.value(*want).ty(), ssa.value(*result).ty());
        if want != got {
            return Err(format!("types mismatch between yield op: '{got}' and its parent: '{want}'"));
        }
        Ok(())
    }
}

/// `memref.atomic_rmw`：`AtomicRMWOp::verify`，按种类要浮点或整数
pub struct AtomicKind;

impl Constraint<(&AtomicRMWKind, &ValueId)> for AtomicKind {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (kind, value): (&AtomicRMWKind, &ValueId)) -> Result<(), String> {
        use AtomicRMWKind as K;
        let ty = ssa.value(*value).ty();
        match kind {
            K::addf | K::maximumf | K::minimumf | K::mulf if !matches!(ty, Type::Float(_)) => Err(format!("with kind '{kind:?}' expects a floating-point type")),
            K::addi | K::maxs | K::maxu | K::mins | K::minu | K::muli | K::ori | K::xori | K::andi if !matches!(ty, Type::Integer { .. }) => {
                Err(format!("with kind '{kind:?}' expects an integer type"))
            }
            _ => Ok(()),
        }
    }
}

/// `memref.distinct_objects`：`DistinctObjectsOp::verify`
pub struct DistinctObjects;

impl Constraint<(&Vec<ValueId>, &Vec<Type<'static>>)> for DistinctObjects {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (operands, results): (&Vec<ValueId>, &Vec<Type<'static>>)) -> Result<(), String> {
        if operands.len() != results.len() || operands.iter().zip(results).any(|(v, t)| ssa.value(*v).ty() != t) {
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

impl Constraint<(&Attribute<'static>,)> for PowerOfTwoAlignment {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (alignment,): (&Attribute<'static>,)) -> Result<(), String> {
        match alignment.int_value().and_then(|v| u32::try_from(v).ok()) {
            Some(v) if !v.is_power_of_two() => Err(String::from("alignment must be power of 2")),
            _ => Ok(()),
        }
    }
}

/// `memref.dma_wait`：下标个数等于 tag memref 的秩
pub struct DmaWaitIndices;

impl Constraint<(&ValueId, &Vec<ValueId>)> for DmaWaitIndices {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tag, indices): (&ValueId, &Vec<ValueId>)) -> Result<(), String> {
        match memref(ssa.value(*tag).ty()).and_then(|m| m.rank()) {
            Some(r) if r != indices.len() => Err(format!("expected tagIndices to have the same number of elements as the tagMemRef rank, expected {r}, but got {}", indices.len())),
            _ => Ok(()),
        }
    }
}

/// 动态（`Dim::DYNAMIC`）参与即动态的加、乘（上游 `SaturatedInteger`）
fn sat_add(a: i64, b: i64) -> i64 {
    if a == Dim::DYNAMIC || b == Dim::DYNAMIC { Dim::DYNAMIC } else { a.saturating_add(b) }
}

/// 同上游 `SaturatedInteger::operator*`：乘 0 总得 0（动态也一样），否则有动态就是动态
fn sat_mul(a: i64, b: i64) -> i64 {
    if a == 0 || b == 0 {
        0
    } else if a == Dim::DYNAMIC || b == Dim::DYNAMIC {
        Dim::DYNAMIC
    } else {
        a.saturating_mul(b)
    }
}

fn dim(n: i64) -> Dim {
    if n == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(n) }
}

/// 上游 `computeMemRefRankReductionMask`：静态大小为 1 的维先记为去掉；多了再按步长出现次数、否则按位置消歧
fn memref_rank_reduction_mask(original: &MemRefType<'_, '_>, reduced: &MemRefType<'_, '_>, sizes: &[i64]) -> Option<Vec<bool>> {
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
    let ((os, _), (cs, _)) = (original.strides_and_offset()?, reduced.strides_and_offset()?);
    let nontrivial = |s: &[i64]| s.len() > 1 && s[..s.len() - 1].iter().any(|n| *n != Dim::DYNAMIC);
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
        let j = (start..orank).find(|&j| sizes.get(j).copied().unwrap_or(Dim::DYNAMIC) == r)?;
        used[j] = true;
        start = j + 1;
    }
    Some(used.into_iter().map(|u| !u).collect())
}

/// `memref.subview`：`SubViewOp::verify`
pub struct SubView;

impl Constraint<(&ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)> for SubView {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, so, ss, st, result): (&ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let base_ty = ssa.value(*source).ty();
        let (Some(base), Some(sub)) = (memref(base_ty), memref(result)) else { return Ok(()) };
        if base.memory_space() != sub.memory_space() {
            return Err(format!("different memory spaces specified for base memref type '{base_ty}' and subview memref type '{result}'"));
        }
        let Some((src_strides, src_offset)) = base.strides_and_offset() else {
            return Err(format!("base type '{base_ty}' is not strided"));
        };
        let (offsets, sizes, strides) = (so.dense_values().unwrap_or_default(), ss.dense_values().unwrap_or_default(), st.dense_values().unwrap_or_default());
        // 期望的结果类型（不降秩）
        let offset = offsets.iter().zip(&src_strides).fold(src_offset, |acc, (o, s)| sat_add(acc, sat_mul(*o, *s)));
        let target_strides: Vec<i64> = src_strides.iter().zip(&strides).map(|(a, b)| sat_mul(*a, *b)).collect();
        let layout = Attribute::from(mlircontext::StridedLayout { strides: target_strides.clone(), offset });
        let expected = memref_type(&sizes, base_ty.element_type(), Some(layout), base.memory_space());
        let layout_mismatch = || format!("expected result type to be '{expected}' or a rank-reduced version. (mismatch of result layout), but got '{result}'");
        if expected != *result {
            let (Some(ed), Some(rd)) = (expected.dims(), result.dims()) else { return Ok(()) };
            if rd.len() > ed.len() {
                return Err(format!("expected result rank to be smaller or equal to the source rank, but got '{result}'"));
            }
            if rank_reduction_mask(&ed, &rd).is_none() {
                return Err(format!("expected result type to be '{expected}' or a rank-reduced version. (mismatch of result sizes), but got '{result}'"));
            }
            if expected.element_type() != result.element_type() {
                return Err(format!("expected result element type to be '{}', but got '{result}'", expected.element_type()));
            }
        }
        let exp = memref(&expected).expect("memref");
        let (Some((_, eo)), Some((rs, ro))) = (exp.strides_and_offset(), sub.strides_and_offset()) else { return Err(layout_mismatch()) };
        if eo != ro {
            return Err(layout_mismatch());
        }
        let Some(unused) = memref_rank_reduction_mask(&exp, &sub, &sizes) else { return Err(layout_mismatch()) };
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

impl Constraint<(&ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)> for ReinterpretCast {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, so, ss, st, result): (&ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let src_ty = ssa.value(*source).ty();
        let (Some(src), Some(res)) = (memref(src_ty), memref(result)) else { return Ok(()) };
        if src.memory_space() != res.memory_space() {
            return Err(format!("different memory spaces specified for source type '{src_ty}' and result memref type '{result}'"));
        }
        let (se, re) = (src_ty.element_type(), result.element_type());
        if se != re {
            return Err(format!("source element type ('{se}') does not match result element type ('{re}')"));
        }
        let show = |n: i64| if n == Dim::DYNAMIC { String::from("dynamic") } else { format!("{n}") };
        let (offsets, sizes, strides) = (so.dense_values().unwrap_or_default(), ss.dense_values().unwrap_or_default(), st.dense_values().unwrap_or_default());
        for (i, (&r, &e)) in res.dims().unwrap_or_default().iter().zip(&sizes).enumerate() {
            if r != Dim::DYNAMIC && r != e {
                return Err(format!("expected result type with size = {} instead of {r} in dim = {i}", show(e)));
            }
        }
        let Some((rs, ro)) = res.strides_and_offset() else {
            return Err(format!("expected result type to have strided layout but found '{result}'"));
        };
        let e = offsets.first().copied().unwrap_or(0);
        if ro != Dim::DYNAMIC && ro != e {
            return Err(format!("expected result type with offset = {} instead of {ro}", show(e)));
        }
        for (i, (&r, &e)) in rs.iter().zip(&strides).enumerate() {
            if r != Dim::DYNAMIC && r != e {
                return Err(format!("expected result type with stride = {} instead of {r} in dim = {i}", show(e)));
            }
        }
        Ok(())
    }
}

/// 建 memref 类型：各维、元素、布局（`None` 为恒等）、内存空间
fn memref_type<'a>(dims: &[i64], elem: &Type<'a>, layout: Option<Attribute<'a>>, space: Option<&Attribute<'a>>) -> Type<'a> {
    let extras = layout.into_iter().chain(space.cloned()).collect();
    Type::Shaped(alloc::boxed::Box::new(mlircontext::Shaped { kind: mlircontext::ShapedKind::MemRef, shape: Some(dims.iter().map(|n| dim(*n)).collect()), elem: alloc::boxed::Box::new(elem.clone()), extras }))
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
            dynamic |= size == Dim::DYNAMIC;
        }
        if (collapsed[c] == Dim::DYNAMIC) != dynamic {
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
pub struct ExpandShape;

impl Constraint<(&ValueId, &Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)> for ExpandShape {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, output_shape, reassoc, static_shape, result): (&ValueId, &Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let src_ty = ssa.value(*src).ty();
        let (Some(s), Some(r)) = (memref(src_ty), memref(result)) else { return Ok(()) };
        let (Some(sd), Some(rd)) = (s.dims(), r.dims()) else { return Ok(()) };
        if sd.len() > rd.len() {
            return Err(format!("has source rank {} and result rank {}. This is not an expansion ({} > {}).", sd.len(), rd.len(), sd.len(), rd.len()));
        }
        let groups = reassociation(reassoc);
        collapsed_shape(&sd, &rd, &groups)?;
        let layout = if identity(&s) {
            None
        } else {
            let (src_strides, offset) = s.strides_and_offset().ok_or_else(|| String::from("invalid source layout map"))?;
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
            Some(Attribute::from(mlircontext::StridedLayout { strides, offset }))
        };
        let expected = memref_type(&rd, src_ty.element_type(), layout, s.memory_space());
        if expected != *result {
            return Err(format!("expected expanded type to be '{expected}' but found '{result}'"));
        }
        let statics = static_shape.dense_values().unwrap_or_default();
        if statics.len() != rd.len() {
            return Err(format!("expected number of static shape bounds to be equal to the output rank ({}) but found {} inputs instead", rd.len(), statics.len()));
        }
        let dynamic = statics.iter().filter(|n| **n == Dim::DYNAMIC).count();
        if output_shape.len() != dynamic {
            return Err(format!("mismatch in dynamic dims in output_shape and static_output_shape: static_output_shape has {dynamic} dynamic dims while output_shape has {} values", output_shape.len()));
        }
        let want = rd.iter().filter(|n| **n == Dim::DYNAMIC).count();
        if output_shape.len() != want {
            return Err(format!("incorrect number of dynamic sizes, has {}, expected {want}", output_shape.len()));
        }
        if let Some(pos) = rd.iter().zip(&statics).position(|(r, s)| *r != Dim::DYNAMIC && r != s) {
            return Err(format!("invalid output shape provided at pos {pos}"));
        }
        Ok(())
    }
}

/// `memref.collapse_shape`：`CollapseShapeOp::verify`
pub struct CollapseShape;

impl Constraint<(&ValueId, &Attribute<'static>, &Type<'static>)> for CollapseShape {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, reassoc, result): (&ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let src_ty = ssa.value(*src).ty();
        let (Some(s), Some(r)) = (memref(src_ty), memref(result)) else { return Ok(()) };
        let (Some(sd), Some(rd)) = (s.dims(), r.dims()) else { return Ok(()) };
        if sd.len() < rd.len() {
            return Err(format!("has source rank {} and result rank {}. This is not a collapse ({} < {}).", sd.len(), rd.len(), sd.len(), rd.len()));
        }
        let groups = reassociation(reassoc);
        collapsed_shape(&rd, &sd, &groups)?;
        let layout = if identity(&s) {
            None
        } else {
            let bad = || String::from("invalid source layout map or collapsing non-contiguous dims");
            let (src_strides, offset) = s.strides_and_offset().ok_or_else(bad)?;
            let mut strides = Vec::new();
            for group in &groups {
                let mut end = group.len();
                while end > 1 && sd[group[end - 1] as usize] == 1 {
                    end -= 1;
                }
                let last = group[end - 1] as usize;
                strides.push(if sd[last] != Dim::DYNAMIC || end == 1 { src_strides[last] } else { Dim::DYNAMIC });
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
                    if cur != Dim::DYNAMIC && src != Dim::DYNAMIC && cur != src {
                        return Err(bad());
                    }
                }
            }
            Some(Attribute::from(mlircontext::StridedLayout { strides, offset }))
        };
        let expected = memref_type(&rd, src_ty.element_type(), layout, s.memory_space());
        if expected != *result {
            return Err(format!("expected collapsed type to be '{expected}' but found '{result}'"));
        }
        Ok(())
    }
}

/// `memref.transpose`：`TransposeOp::verify` 的置换检查（结果类型与规范化布局的比较还没做）
pub struct TransposePermutation;

impl Constraint<(&ValueId, &Attribute<'static>)> for TransposePermutation {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, permutation): (&ValueId, &Attribute<'static>)) -> Result<(), String> {
        let map = mlircontext::AffineMap::try_from(permutation).ok();
        let permutes = map.as_ref().is_some_and(|m| {
            let mut seen = alloc::vec![false; m.dims as usize];
            m.results.len() == m.dims as usize
                && m.results.iter().all(|e| match e {
                    mlircontext::AffineExpr::Dim(d) => seen.get_mut(*d as usize).is_some_and(|s| !core::mem::replace(s, true)),
                    _ => false,
                })
        });
        let Some(map) = map.filter(|_| permutes) else { return Err(String::from("expected a permutation map")) };
        if Some(map.dims as usize) != ssa.value(*input).ty().dims().map(|d| d.len()) {
            return Err(String::from("expected a permutation map of same rank as the input"));
        }
        Ok(())
    }
}

/// `memref.dma_start`：操作数按 源、源下标、目标、目标下标、元素数、标记、标记下标、[步长、每段元素数] 排（`DmaStartOp::verify`）
pub struct DmaStartLayout;

impl Constraint<(&Vec<ValueId>,)> for DmaStartLayout {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (ops,): (&Vec<ValueId>,)) -> Result<(), String> {
        let n = ops.len();
        if n < 4 {
            return Err(String::from("expected at least 4 operands"));
        }
        let ty = |i: usize| ssa.value(ops[i]).ty();
        let rank_of = |i: usize| memref(ty(i)).and_then(|m| m.rank());
        let all_index = |from: usize, len: usize| (from..from + len).all(|i| *ty(i) == Type::Index);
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
        if *ty(num) != Type::Index {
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
        if n == expected + 2 && (*ty(n - 2) != Type::Index || *ty(n - 1) != Type::Index) {
            return Err(String::from("expected stride and num elements per stride to be of type index"));
        }
        Ok(())
    }
}
