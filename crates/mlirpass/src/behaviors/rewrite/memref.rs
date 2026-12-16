//! memref 方言的规范化规则（MLIR `MemRefOps.cpp` 的 `getCanonicalizationPatterns`）：
//!
//! - `alloc` / `alloca`：常量动态大小并进类型再 `memref.cast` 回原类型（`SimplifyAllocConst`）；只被 dealloc、或只作
//!   store 的目标的分配连同这些用处删掉（`SimplifyDeadAlloc`，`realloc` 也有）。
//! - `copy`：源与目的相同、或有大小为 0 的维时删掉（`FoldSelfCopy`、`FoldEmptyCopy`）。
//! - `dim`：取 `memref.reshape` 结果的维改成读形状操作数（`DimOfMemRefReshape`）。
//! - `subview`：常量偏移 / 大小 / 步长并进静态数组（`OpWithOffsetSizesAndStridesConstantArgumentFolder`）；
//!   源来自可吞的 `memref.cast` 时改用 cast 的源（`SubViewOpMemRefCastFolder`）；取整个源的子视图换成源
//!   （`TrivialSubViewOpFolder`）。结果类型变了时 `memref.cast` 回原类型。
//!
//! - `view`：常量动态大小并进类型；吞掉源上的 `memref.cast`。
//!
//! `alloca_scope`、`expand_shape` / `collapse_shape`、`reinterpret_cast` / `extract_strided_metadata` 的规则在旁边的文件。

use alloc::vec::Vec;

use mlircontext::{Dim, IntoStatic, MemRefType, OpId, Type, ValueId};
use mlirformat::dialects::{arith, memref};
use mlirformat::{At, SsaCfg};

use super::super::bufferize::ViewTypes;
use super::super::fold::cast_foldable_into_consumer;
use super::super::region_branch::Bound;
use super::bounds::{bound_int, fold_constants, mixed, split, DYNAMIC};
use super::{Rewriter, Rule, RuleTable};
use crate::passes::SubViewParts;

pub(super) fn register(t: &mut RuleTable) {
    t.add(AllocConst);
    t.add(AllocaConst);
    t.add(DeadAlloc);
    t.add(DeadAlloca);
    t.add(DeadRealloc);
    t.add(FoldEmptyCopy);
    t.add(FoldSelfCopy);
    t.add(DimOfMemRefReshape);
    t.add(SubViewConstantArgumentFolder);
    t.add(SubViewOpMemRefCastFolder);
    t.add(TrivialSubViewOpFolder);
    t.add(ViewOpShapeFolder);
    t.add(ViewOpMemrefCastFolder);
}

/// 分配的常量动态大小（非负）并进形状：新类型与剩下的动态大小；没有可并的为 `None`
struct ConstSizes {
    ty: Type<'static>,
    dynamic: Vec<ValueId>,
}

impl ConstSizes {
    fn of(rw: &Rewriter<'_, '_>, ty: &Type<'static>, sizes: &[ValueId]) -> Option<Self> {
        let konst = |v: ValueId| bound_int(rw, Bound::Value(v)).filter(|&n| n >= 0);
        if !sizes.iter().any(|&v| konst(v).is_some()) {
            return None;
        }
        let mut new = ty.clone();
        let Type::Shaped(s) = &mut new else { return None };
        let shape = s.shape.as_mut()?;
        let mut it = sizes.iter();
        let mut dynamic = Vec::new();
        for d in shape.iter_mut() {
            if !matches!(d, Dim::Dynamic) {
                continue;
            }
            let &v = it.next()?;
            match konst(v) {
                Some(n) => *d = Dim::Static(n),
                None => dynamic.push(v),
            }
        }
        Some(Self { ty: new, dynamic })
    }
}

/// 分配结果 `v` 只被 dealloc 用、或只作 store 的目标：删掉这些用处与分配本身
struct Dead;

impl Dead {
    fn erase(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId) -> bool {
        let ssa = rw.ssa();
        let users: Vec<OpId> = ssa.value(v).uses().iter().map(|u| u.op).collect();
        let live = users.iter().any(|&u| match ssa.op(u).get::<memref::StoreOp>() {
            Some(st) => st.value == v,
            None => !ssa.op(u).is::<memref::DeallocOp>(),
        });
        if live {
            return false;
        }
        let mut seen = Vec::new();
        for u in users {
            if !seen.contains(&u) {
                seen.push(u);
                rw.erase(u);
            }
        }
        rw.erase(op);
        true
    }
}

struct AllocConst;

impl<'a> Rule<'a> for AllocConst {
    type Root = memref::AllocOp;

    fn rewrite(&self, r: &memref::AllocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = ConstSizes::of(rw, rw.ssa().interners().legacy_type(r.memref), &r.dynamic_sizes) else { return false };
        let memref_ty = rw.ssa().interners().legacy_ty(&c.ty);
        let new = rw.create_value(&memref::AllocOp { dynamic_sizes: c.dynamic, memref: memref_ty, ..r.clone() }, op);
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.memref));
        let cast = rw.create_value(&memref::CastOp { source: new, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[cast]);
        true
    }
}

struct AllocaConst;

impl<'a> Rule<'a> for AllocaConst {
    type Root = memref::AllocaOp;

    fn rewrite(&self, r: &memref::AllocaOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = ConstSizes::of(rw, rw.ssa().interners().legacy_type(r.memref), &r.dynamic_sizes) else { return false };
        let memref_ty = rw.ssa().interners().legacy_ty(&c.ty);
        let new = rw.create_value(&memref::AllocaOp { dynamic_sizes: c.dynamic, memref: memref_ty, ..r.clone() }, op);
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.memref));
        let cast = rw.create_value(&memref::CastOp { source: new, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[cast]);
        true
    }
}

struct DeadAlloc;

impl<'a> Rule<'a> for DeadAlloc {
    type Root = memref::AllocOp;

    fn rewrite(&self, _: &memref::AllocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let v = rw.ssa().op(op).result(0);
        Dead::erase(rw, op, v)
    }
}

struct DeadAlloca;

impl<'a> Rule<'a> for DeadAlloca {
    type Root = memref::AllocaOp;

    fn rewrite(&self, _: &memref::AllocaOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let v = rw.ssa().op(op).result(0);
        Dead::erase(rw, op, v)
    }
}

struct DeadRealloc;

impl<'a> Rule<'a> for DeadRealloc {
    type Root = memref::ReallocOp;

    fn rewrite(&self, _: &memref::ReallocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let v = rw.ssa().op(op).result(0);
        Dead::erase(rw, op, v)
    }
}

struct FoldSelfCopy;

impl<'a> Rule<'a> for FoldSelfCopy {
    type Root = memref::CopyOp;

    fn rewrite(&self, r: &memref::CopyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.source != r.target {
            return false;
        }
        rw.erase(op);
        true
    }
}

struct FoldEmptyCopy;

impl<'a> Rule<'a> for FoldEmptyCopy {
    type Root = memref::CopyOp;

    fn rewrite(&self, r: &memref::CopyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let empty = |v: ValueId| rw.ssa().value(v).ty().shape().is_some_and(|s| s.contains(&Dim::Static(0)));
        if !empty(r.source) && !empty(r.target) {
            return false;
        }
        rw.erase(op);
        true
    }
}

struct DimOfMemRefReshape;

impl<'a> Rule<'a> for DimOfMemRefReshape {
    type Root = memref::DimOp;

    fn rewrite(&self, r: &memref::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(reshape_op) = ssa.value(r.source).defining_op() else { return false };
        let Some(reshape) = ssa.op(reshape_op).get::<memref::ReshapeOp>() else { return false };
        // 下标要在 reshape 处可用：同块时定义在 reshape 之前；不同块时下标所在 region 严格包住 reshape
        let rblock = ssa.op(reshape_op).parent_block();
        match ssa.value(r.index).def() {
            mlirformat::Def::Result(d, _) if ssa.op(d).parent_block() == rblock => {
                if ssa.op(reshape_op).is_before(d) {
                    return false;
                }
            }
            mlirformat::Def::Arg(b, _) if Some(b) == rblock => {}
            _ => {
                let index_region = ssa.value(r.index).block().and_then(|b| ssa.block(b).parent());
                let reshape_region = rblock.and_then(|b| ssa.block(b).parent());
                let encloses = match (index_region, reshape_region) {
                    (Some(ir), Some(mut rr)) => loop {
                        let Some(p) = ssa.region(rr).parent() else { break false };
                        let Some(pr) = ssa.op(p).parent_block().and_then(|b| ssa.block(b).parent()) else { break false };
                        if pr == ir {
                            break true;
                        }
                        rr = pr;
                    },
                    _ => false,
                };
                if ssa.op(op).parent_block() != rblock && !encloses {
                    return false;
                }
            }
        }
        let elem = ssa.value(reshape.shape).ty().element_type().owned();
        let result_ty = rw.ssa().interners().legacy_ty(&elem);
        let load = rw.create_at(&memref::LoadOp { memref: reshape.shape, indices: alloc::vec![r.index], result: result_ty, ..Default::default() }, At::After(reshape_op));
        let mut v = rw.ssa().op(load).result(0);
        if &elem != rw.ssa().interners().legacy_type(r.result) {
            let h1 = rw.ssa().interners().legacy_type(r.result).clone();
            let c = rw.create_at(&arith::IndexCast { input: v, out: h1, ..Default::default() }, At::After(load));
            v = rw.ssa().op(c).result(0);
        }
        rw.replace(op, &[v]);
        true
    }
}

/// 子视图结果类型：按新的偏移 / 大小 / 步长推断不降秩的类型，再按原来降掉的维去掉
/// （上游 `SubViewReturnTypeCanonicalizer` / `getCanonicalSubViewResultType`）
struct SubViewType;

impl SubViewType {
    fn infer(ssa: &SsaCfg<'_>, src: &Type<'_>, old: &memref::SubViewOp, bounds: [&[Bound]; 3]) -> Option<Type<'static>> {
        let stat = |bs: &[Bound]| bs.iter().map(|b| if let Bound::Index(i) = b { *i } else { DYNAMIC }).collect::<Vec<i64>>();
        let (o, s, t) = (stat(bounds[0]), stat(bounds[1]), stat(bounds[2]));
        let full = ViewTypes::subview(src, &o, &s, &t, &s)?;
        // `strided<..>` 不允许步长为 0（上游推不出类型，规则不改）
        if MemRefType::try_from(&full).ok()?.strided()?.strides.contains(&0) {
            return None;
        }
        let dropped = SubViewParts::of(ssa, old)?.dropped_dims();
        if dropped.is_empty() {
            return Some(full);
        }
        let m = MemRefType::try_from(&full).ok()?;
        let layout = m.strided()?;
        let mut out = full.clone();
        let Type::Shaped(sh) = &mut out else { return None };
        let shape = sh.shape.as_mut()?;
        let keep = |i: &usize| !dropped.contains(i);
        *shape = shape.iter().enumerate().filter(|(i, _)| keep(i)).map(|(_, d)| d.clone()).collect();
        let strides = layout.strides.iter().enumerate().filter(|(i, _)| keep(i)).map(|(_, x)| *x).collect();
        let at = sh.extras.iter().position(|a| a.is_layout())?;
        sh.extras[at] = mlircontext::StridedLayout { strides, offset: layout.offset }.into();
        Some(out)
    }

    /// 在 `op` 前建子视图，类型与原结果不同时 `memref.cast` 回去，替换 `op`
    fn replace<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, old: &memref::SubViewOp, source: ValueId, bounds: [&[Bound]; 3], ty: Type<'static>) {
        let (offsets, static_offsets) = split(bounds[0]);
        let (sizes, static_sizes) = split(bounds[1]);
        let (strides, static_strides) = split(bounds[2]);
        let result_ty = rw.ssa().interners().legacy_ty(&ty);
        let n = rw.create_value(&memref::SubViewOp { source, offsets, sizes, strides, static_offsets, static_sizes, static_strides, result: result_ty, ..Default::default() }, op);
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(old.result));
        let v = if ty != rw.ssa().interners().legacy_type(old.result).clone() { rw.create_value(&memref::CastOp { source: n, dest: dest_ty, ..Default::default() }, op) } else { n };
        rw.replace(op, &[v]);
    }
}

struct SubViewConstantArgumentFolder;

impl<'a> Rule<'a> for SubViewConstantArgumentFolder {
    type Root = memref::SubViewOp;

    fn rewrite(&self, r: &memref::SubViewOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut offsets = mixed(&r.static_offsets, &r.offsets);
        let mut sizes = mixed(&r.static_sizes, &r.sizes);
        let mut strides = mixed(&r.static_strides, &r.strides);
        let a = fold_constants(rw, &mut offsets, true, false);
        let b = fold_constants(rw, &mut sizes, true, false);
        let c = fold_constants(rw, &mut strides, false, false);
        if !(a || b || c) {
            return false;
        }
        let src = rw.ssa().value(r.source).ty().clone().into_static();
        let Some(shape) = src.shape().map(<[Dim]>::to_vec) else { return false };
        // 上游 `verifyInBoundsSlice`：静态切片要落在源形状之内
        for (i, d) in shape.iter().enumerate() {
            let (Dim::Static(n), Some(Bound::Index(o))) = (d, offsets.get(i)) else { continue };
            if o >= n {
                return false;
            }
            if let (Some(Bound::Index(s)), Some(Bound::Index(t))) = (sizes.get(i), strides.get(i))
                && *s > 0
                && o + (s - 1) * t >= *n
            {
                return false;
            }
        }
        let Some(ty) = SubViewType::infer(rw.ssa(), &src, r, [&offsets, &sizes, &strides]) else { return false };
        SubViewType::replace(rw, op, r, r.source, [&offsets, &sizes, &strides], ty);
        true
    }
}

struct SubViewOpMemRefCastFolder;

impl<'a> Rule<'a> for SubViewOpMemRefCastFolder {
    type Root = memref::SubViewOp;

    fn rewrite(&self, r: &memref::SubViewOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // 有常量操作数时先让常量折叠来
        if rw.ssa().op(op).operands().iter().any(|&v| rw.ssa().value(v).defining::<arith::Constant>().is_some_and(|c| c.result == Type::Index)) {
            return false;
        }
        let Some(source) = cast_foldable_into_consumer(rw.ssa(), r.source) else { return false };
        let src = rw.ssa().value(source).ty().clone().into_static();
        let (offsets, sizes, strides) = (mixed(&r.static_offsets, &r.offsets), mixed(&r.static_sizes, &r.sizes), mixed(&r.static_strides, &r.strides));
        let Some(ty) = SubViewType::infer(rw.ssa(), &src, r, [&offsets, &sizes, &strides]) else { return false };
        let result_ty = rw.ssa().interners().legacy_ty(&ty);
        let n = rw.create_value(&memref::SubViewOp { source, result: result_ty, ..r.clone() }, op);
        // 同类型的 cast 会被折掉，不建
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let v = if ty == rw.ssa().interners().legacy_type(r.result).clone() { n } else { rw.create_value(&memref::CastOp { source: n, dest: dest_ty, ..Default::default() }, op) };
        rw.replace(op, &[v]);
        true
    }
}

struct TrivialSubViewOpFolder;

impl<'a> Rule<'a> for TrivialSubViewOpFolder {
    type Root = memref::SubViewOp;

    /// 秩不变、偏移全 0、步长全 1、大小等于源的静态形状
    fn rewrite(&self, r: &memref::SubViewOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src = rw.ssa().value(r.source).ty().clone().into_static();
        let (Some(ss), Some(rs)) = (src.shape(), rw.ssa().interners().legacy_type(r.result).shape()) else { return false };
        if ss.len() != rs.len() {
            return false;
        }
        let k = |b: Bound| bound_int(rw, b);
        let all = |bs: Vec<Bound>, want: &dyn Fn(usize, Option<i64>) -> bool| bs.into_iter().enumerate().all(|(i, b)| want(i, k(b)));
        if !all(mixed(&r.static_offsets, &r.offsets), &|_, x| x == Some(0)) || !all(mixed(&r.static_strides, &r.strides), &|_, x| x == Some(1)) {
            return false;
        }
        if !all(mixed(&r.static_sizes, &r.sizes), &|i, x| matches!((x, ss.get(i)), (Some(n), Some(Dim::Static(m))) if n == *m)) {
            return false;
        }
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let v = if src == rw.ssa().interners().legacy_type(r.result).clone() { r.source } else { rw.create_value(&memref::CastOp { source: r.source, dest: dest_ty, ..Default::default() }, op) };
        rw.replace(op, &[v]);
        true
    }
}

/// `view` 的常量动态大小并进类型，再 `cast` 回原类型（上游 `ViewOpShapeFolder`）
struct ViewOpShapeFolder;

impl<'a> Rule<'a> for ViewOpShapeFolder {
    type Root = memref::ViewOp;

    fn rewrite(&self, r: &memref::ViewOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = ConstSizes::of(rw, rw.ssa().interners().legacy_type(r.result), &r.sizes) else { return false };
        let result_ty = rw.ssa().interners().legacy_ty(&c.ty);
        let n = rw.create_value(&memref::ViewOp { sizes: c.dynamic, result: result_ty, ..r.clone() }, op);
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let v = rw.create_value(&memref::CastOp { source: n, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// `view(cast(x))` → `view(x)`（上游 `ViewOpMemrefCastFolder`）
struct ViewOpMemrefCastFolder;

impl<'a> Rule<'a> for ViewOpMemrefCastFolder {
    type Root = memref::ViewOp;

    fn rewrite(&self, r: &memref::ViewOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = rw.ssa().value(r.source).defining::<memref::CastOp>() else { return false };
        let v = rw.create_value(&memref::ViewOp { source: c.source, ..r.clone() }, op);
        rw.replace(op, &[v]);
        true
    }
}
