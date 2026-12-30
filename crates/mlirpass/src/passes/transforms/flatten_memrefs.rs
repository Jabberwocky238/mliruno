//! `FlattenMemRefs`：多维 memref 的访问改成对一维 memref 的访问（MLIR 的 `-flatten-memref`，`FlattenMemRefs.cpp`）：
//!
//! - `memref.load` / `memref.store` / `memref.prefetch`、`vector.load` / `store` / `maskedload` / `maskedstore`
//!   （一维向量，最内维步长为 1）、
//!   `vector.transfer_read` / `transfer_write`（至多一维、次恒等映射、不越界）：源经 `memref.extract_strided_metadata`
//!   取出偏移、各维长度与步长（静态的直接用常量），`memref.reinterpret_cast` 成一维 memref，下标线性化成
//!   `Σ 下标 × 步长`，长度取 `max(步长 × 维长)`（上游 `getLinearizedMemRefOffsetAndSize`，组合并折叠 affine.apply / max）；
//! - `memref.alloc` / `memref.alloca`（静态步长与偏移）：分配一维的，再 `reinterpret_cast` 回原类型。
//!
//! 只处理恒等或步长布局、元素为整数 / 浮点的多维 memref。同上游用贪心驱动（折叠、自底向上）。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, ShapedKind, Ty, TypeData, ValueId, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, StridedLayout, Shaped};
use mlirformat::dialects::{memref, vector};
use mlircontext::StaticSingleAssignment;

use super::Canonicalize;
use crate::behaviors::MemRefCast;
use crate::passes::affine_apply::{ComposedApply, Ofr};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

const DYNAMIC: i64 = i64::MIN;

/// 展平多维 memref
#[derive(Default)]
pub struct FlattenMemRefs;

impl FlattenMemRefs {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for FlattenMemRefs {
    fn name(&self) -> &str {
        "flatten-memref"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let mut d = Canonicalize::new().top_down(false);
        let mut t = RuleTable::new();
        t.add(LoadFlatten).add(StoreFlatten).add(VectorLoadFlatten).add(VectorStoreFlatten).add(TransferReadFlatten).add(TransferWriteFlatten).add(AllocFlatten).add(AllocaFlatten);
        t.add(MaskedLoadFlatten).add(MaskedStoreFlatten).add(PrefetchFlatten);
        *d.rules_mut() = t;
        d.run(cx, ssa, op, exec)
    }
}

/// 要展平：多维、恒等或步长布局、元素是整数 / 浮点（上游 `checkFlattenableMemref`）
fn flattenable(ctx: &Context, ty: Ty) -> bool {
    let Some(s) = Shaped::of(ty, ctx) else { return false };
    if s.kind != ShapedKind::MemRef || Shaped::dims_of(ty, ctx).is_none_or(|d| d.len() <= 1) {
        return false;
    }
    let layout_ok = s.layout(ctx).is_none_or(|l| AffineMap::of(l, ctx).is_some_and(|m| m.is_identity()) || StridedLayout::of(l, ctx).is_some());
    layout_ok && matches!(ctx.ty_data(ctx.elem(ty)), TypeData::Integer { .. } | TypeData::Float(_))
}

/// 最内维步长为 1
fn unit_trailing_stride(ctx: &Context, ty: Ty) -> bool {
    MemRefCast::strides_offset(ctx, ty).is_some_and(|(s, _)| s.last() == Some(&1))
}

/// 一维、`strided<[1], offset: off>` 的 memref 类型
fn flat_type(ctx: &Context, src: Ty, size: i64, offset: i64) -> Ty {
    let layout = StridedLayout { strides: vec![1], offset }.attr(ctx);
    let space = Shaped::of(src, ctx).and_then(|s| s.memory_space(ctx));
    let extras: Vec<Attr> = core::iter::once(layout).chain(space).collect();
    ctx.shaped(Shaped { kind: ShapedKind::MemRef, shape: Some(&[Shaped::dim(size)]), elem: ctx.elem(src), extras: &extras })
}

/// 源 memref 展平成一维、下标线性化（上游 `getFlattenMemrefAndOffset`）：给出（一维 memref，线性下标）
fn flatten(rw: &mut Rewriter<'_, '_>, op: OpId, src: ValueId, indices: &[ValueId]) -> Option<(ValueId, ValueId)> {
    let ctx = rw.ctx();
    let ty = rw.ty_of(src);
    let (strides, offset) = MemRefCast::strides_offset(ctx, ty)?;
    let shape = Shaped::dims_of(ty, ctx)?;
    let rank = shape.len();
    let space = Shaped::of(ty, ctx).and_then(|s| s.memory_space(ctx));
    let base = crate::BufferAnalysis::memref_of(ctx, ctx.tensor(&[], ctx.elem(ty)), crate::LayoutMap::Identity, space);
    let md = memref::ExtractStridedMetadataOp { source: src, base_buffer: base, offset: mlircontext::Ty::INDEX, sizes: vec![mlircontext::Ty::INDEX; rank], strides: vec![mlircontext::Ty::INDEX; rank], ..Default::default() };
    let md = rw.create(&md, op);
    let res = rw.ssa().op(md).results().to_vec();
    // 静态的用常量（上游 `getConstifiedMixed*`）
    let pick = |s: i64, v: ValueId| if s == DYNAMIC { Ofr::V(v) } else { Ofr::C(s) };
    let off = pick(offset, res[1]);
    let sizes: Vec<Ofr> = (0..rank).map(|i| pick(shape[i], res[2 + i])).collect();
    let strides: Vec<Ofr> = (0..rank).map(|i| pick(strides[i], res[2 + rank + i])).collect();
    let syms = 2 * rank as u32;
    let mut add_mul = AffineExpr::Const(0);
    let mut offs = Vec::with_capacity(2 * rank);
    for (i, &idx) in indices.iter().enumerate().take(rank) {
        add_mul = add_mul.add(AffineExpr::Sym(2 * i as u32).mul(AffineExpr::Sym(2 * i as u32 + 1)));
        offs.push(Ofr::V(idx));
        offs.push(strides[i]);
    }
    let mut b = ComposedApply::new(rw, op);
    let linear = b.apply(ctx, &AffineMap { dims: 0, syms, results: vec![add_mul.floor_div(AffineExpr::Const(1))] }, &offs);
    let products = (0..rank).map(|i| AffineExpr::Sym(2 * i as u32).mul(AffineExpr::Sym(2 * i as u32 + 1)).floor_div(AffineExpr::Const(1))).collect();
    let vals: Vec<Ofr> = (0..rank).flat_map(|i| [strides[i], sizes[i]]).collect();
    let size = b.max(ctx, &AffineMap { dims: 0, syms, results: products }, &vals);
    let off = b.apply(ctx, &AffineMap { dims: 0, syms: 1, results: vec![AffineExpr::Sym(0).floor_div(AffineExpr::Const(1))] }, &[off]);
    let static_of = |x: Ofr| if let Ofr::C(k) = x { k } else { DYNAMIC };
    let flat_ty = flat_type(ctx, ty, static_of(size), static_of(off));
    let (offsets, static_offsets) = Ofr::split(ctx, &[off]);
    let (sizes, static_sizes) = Ofr::split(ctx, &[size]);
    let h5 = flat_ty;
    let cast = memref::ReinterpretCastOp { source: src, offsets, sizes, strides: Vec::new(), static_offsets, static_sizes, static_strides: ctx.dense_i64(&[1]), result: h5, ..Default::default() };
    let cast = b.rw().create(&cast, op);
    let flat = b.rw().ssa().op(cast).results()[0];
    let index = b.value(ctx, linear);
    Some((flat, index))
}

struct LoadFlatten;

impl<'a> Rule<'a> for LoadFlatten {
    type Root = memref::LoadOp;

    fn rewrite(&self, x: &memref::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !flattenable(ctx, rw.ssa().value(x.memref).ty()) {
            return false;
        }
        let Some((flat, index)) = flatten(rw, op, x.memref, &x.indices) else { return false };
        rw.replace_with(op, &memref::LoadOp { memref: flat, indices: vec![index], ..x.clone() })
    }
}

struct StoreFlatten;

impl<'a> Rule<'a> for StoreFlatten {
    type Root = memref::StoreOp;

    fn rewrite(&self, x: &memref::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !flattenable(ctx, rw.ssa().value(x.memref).ty()) {
            return false;
        }
        let Some((flat, index)) = flatten(rw, op, x.memref, &x.indices) else { return false };
        {
            // 没有结果：建新的、删旧的
            rw.create(&memref::StoreOp { memref: flat, indices: vec![index], ..x.clone() }, op);
            rw.erase(op);
            true
        }
    }
}

/// 向量访问的形状至多一维，一维时最内维步长为 1（上游 `canLinearizeAccessedShape`）
fn vector_ok(ctx: &Context, vec_ty: Ty, mem_ty: Ty) -> bool {
    match Shaped::dims_of(vec_ty, ctx).map(|d| d.len()) {
        Some(0) | None => true,
        Some(1) => unit_trailing_stride(ctx, mem_ty),
        _ => false,
    }
}

struct VectorLoadFlatten;

impl<'a> Rule<'a> for VectorLoadFlatten {
    type Root = vector::LoadOp;

    fn rewrite(&self, x: &vector::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mt = rw.ssa().value(x.base).ty();
        if !flattenable(ctx, mt) || !vector_ok(ctx, x.result, mt) {
            return false;
        }
        let Some((flat, index)) = flatten(rw, op, x.base, &x.indices) else { return false };
        rw.replace_with(op, &vector::LoadOp { base: flat, indices: vec![index], ..x.clone() })
    }
}

struct VectorStoreFlatten;

impl<'a> Rule<'a> for VectorStoreFlatten {
    type Root = vector::StoreOp;

    fn rewrite(&self, x: &vector::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mt = rw.ssa().value(x.base).ty();
        let vt = rw.ssa().value(x.value_to_store).ty();
        if !flattenable(ctx, mt) || !vector_ok(ctx, vt, mt) {
            return false;
        }
        let Some((flat, index)) = flatten(rw, op, x.base, &x.indices) else { return false };
        {
            // 没有结果：建新的、删旧的
            rw.create(&vector::StoreOp { base: flat, indices: vec![index], ..x.clone() }, op);
            rw.erase(op);
            true
        }
    }
}

/// 读写可以展平：次恒等映射、不越界、至多一维（一维时最内维步长为 1）（上游 `canFlattenTransferOp`）
fn transfer_ok(ctx: &Context, map: Attr, in_bounds: Attr, vec_ty: Ty, mem_ty: Ty) -> bool {
    let Some(m) = AffineMap::of(map, ctx) else { return false };
    let minor_identity = m.results.iter().enumerate().all(|(i, e)| *e == AffineExpr::Dim(m.dims - m.results.len() as u32 + i as u32));
    let in_b = matches!(ctx.attr_data(in_bounds), AttrData::Array(xs) if xs.iter().all(|x| matches!(ctx.attr_data(*x), AttrData::Bool(true))));
    minor_identity && in_b && vector_ok(ctx, vec_ty, mem_ty)
}

/// 新的置换映射：一维的次恒等（`(d0) -> (d0)`，零维时 `(d0) -> ()`）
fn flat_map(ctx: &Context, rank: usize) -> Attr {
    let results = if rank == 0 { Vec::new() } else { vec![AffineExpr::Dim(0)] };
    (AffineMap { dims: 1, syms: 0, results }).attr(ctx)
}

struct TransferReadFlatten;

impl<'a> Rule<'a> for TransferReadFlatten {
    type Root = vector::TransferReadOp;

    fn rewrite(&self, x: &vector::TransferReadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mt = rw.ssa().value(x.base).ty();
        if !flattenable(ctx, mt) || !transfer_ok(ctx, x.permutation_map, x.in_bounds, x.vector, mt) {
            return false;
        }
        let rank = Shaped::dims_of(x.vector, ctx).map_or(0, |d| d.len());
        let Some((flat, index)) = flatten(rw, op, x.base, &x.indices) else { return false };
        rw.replace_with(op, &vector::TransferReadOp { base: flat, indices: vec![index], permutation_map: flat_map(ctx, rank), ..x.clone() })
    }
}

struct TransferWriteFlatten;

impl<'a> Rule<'a> for TransferWriteFlatten {
    type Root = vector::TransferWriteOp;

    fn rewrite(&self, x: &vector::TransferWriteOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mt = rw.ssa().value(x.base).ty();
        let vt = rw.ssa().value(x.value_to_store).ty();
        if !flattenable(ctx, mt) || !transfer_ok(ctx, x.permutation_map, x.in_bounds, vt, mt) {
            return false;
        }
        let rank = Shaped::dims_of(vt, ctx).map_or(0, |d| d.len());
        let Some((flat, index)) = flatten(rw, op, x.base, &x.indices) else { return false };
        {
            // 没有结果：建新的、删旧的
            rw.create(&vector::TransferWriteOp { base: flat, indices: vec![index], permutation_map: flat_map(ctx, rank), ..x.clone() }, op);
            rw.erase(op);
            true
        }
    }
}

/// 分配一维的再 `reinterpret_cast` 回原类型（上游 `AllocLikeFlattenPattern`）；给出（新分配的类型, 动态长度, 原大小 / 步长 / 偏移）
fn flat_alloc(rw: &mut Rewriter<'_, '_>, op: OpId, ty: Ty, dynamic_sizes: &[ValueId]) -> Option<(Ty, Vec<ValueId>, Vec<Ofr>, Vec<i64>, i64)> {
    let ctx = rw.ctx();
    if !flattenable(ctx, ty) {
        return None;
    }
    let (strides, offset) = MemRefCast::strides_offset(ctx, ty)?;
    if offset == DYNAMIC || strides.contains(&DYNAMIC) {
        return None;
    }
    let shape = Shaped::dims_of(ty, ctx)?;
    let mut dyn_iter = dynamic_sizes.iter();
    let sizes: Vec<Ofr> = shape.iter().map(|&d| if d == DYNAMIC { dyn_iter.next().map_or(Ofr::C(0), |&v| Ofr::V(v)) } else { Ofr::C(d) }).collect();
    let rank = shape.len();
    let syms = 2 * rank as u32;
    let products = (0..rank).map(|i| AffineExpr::Sym(2 * i as u32).mul(AffineExpr::Sym(2 * i as u32 + 1)).floor_div(AffineExpr::Const(1))).collect();
    let vals: Vec<Ofr> = (0..rank).flat_map(|i| [Ofr::C(strides[i]), sizes[i]]).collect();
    let mut b = ComposedApply::new(rw, op);
    let mut size = b.max(ctx, &AffineMap { dims: 0, syms, results: products }, &vals);
    if offset != 0 {
        size = b.apply(ctx, &AffineMap { dims: 0, syms: 1, results: vec![AffineExpr::Sym(0).add(AffineExpr::Const(offset))] }, &[size]);
    }
    let (flat_size, dyn_sizes) = match size {
        Ofr::C(k) => (k, Vec::new()),
        Ofr::V(v) => (DYNAMIC, vec![v]),
    };
    Some((flat_type(ctx, ty, flat_size, 0), dyn_sizes, sizes, strides, offset))
}

fn cast_back(rw: &mut Rewriter<'_, '_>, op: OpId, flat: ValueId, ty: Ty, sizes: &[Ofr], strides: &[i64], offset: i64) -> bool {
    let ctx = rw.ctx();
    let (dyn_sizes, static_sizes) = Ofr::split(ctx, sizes);
    let cast = memref::ReinterpretCastOp { source: flat, offsets: Vec::new(), sizes: dyn_sizes, strides: Vec::new(), static_offsets: ctx.dense_i64(&[offset]), static_sizes, static_strides: ctx.dense_i64(strides), result: ty, ..Default::default() };
    rw.replace_with(op, &cast)
}

struct AllocFlatten;

impl<'a> Rule<'a> for AllocFlatten {
    type Root = memref::AllocOp;

    fn rewrite(&self, x: &memref::AllocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h4 = x.memref.clone();
        let Some((flat_ty, dyn_sizes, sizes, strides, offset)) = flat_alloc(rw, op, h4, &x.dynamic_sizes) else { return false };
        let memref_ty = flat_ty;
        let n = rw.create(&memref::AllocOp { dynamic_sizes: dyn_sizes, symbol_operands: Vec::new(), alignment: x.alignment.clone(), memref: memref_ty, ..Default::default() }, op);
        let flat = rw.ssa().op(n).results()[0];
        let h3 = x.memref.clone();
        cast_back(rw, op, flat, h3, &sizes, &strides, offset)
    }
}

struct AllocaFlatten;

impl<'a> Rule<'a> for AllocaFlatten {
    type Root = memref::AllocaOp;

    fn rewrite(&self, x: &memref::AllocaOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h2 = x.memref.clone();
        let Some((flat_ty, dyn_sizes, sizes, strides, offset)) = flat_alloc(rw, op, h2, &x.dynamic_sizes) else { return false };
        let memref_ty = flat_ty;
        let n = rw.create(&memref::AllocaOp { dynamic_sizes: dyn_sizes, symbol_operands: Vec::new(), alignment: x.alignment.clone(), memref: memref_ty, ..Default::default() }, op);
        let flat = rw.ssa().op(n).results()[0];
        let h1 = x.memref.clone();
        cast_back(rw, op, flat, h1, &sizes, &strides, offset)
    }
}

struct MaskedLoadFlatten;

impl<'a> Rule<'a> for MaskedLoadFlatten {
    type Root = vector::MaskedLoadOp;

    fn rewrite(&self, x: &vector::MaskedLoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mt = rw.ssa().value(x.base).ty();
        if !flattenable(ctx, mt) || !vector_ok(ctx, x.result, mt) {
            return false;
        }
        let Some((flat, index)) = flatten(rw, op, x.base, &x.indices) else { return false };
        rw.replace_with(op, &vector::MaskedLoadOp { base: flat, indices: vec![index], ..x.clone() })
    }
}

struct MaskedStoreFlatten;

impl<'a> Rule<'a> for MaskedStoreFlatten {
    type Root = vector::MaskedStoreOp;

    fn rewrite(&self, x: &vector::MaskedStoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mt = rw.ssa().value(x.base).ty();
        let vt = rw.ssa().value(x.value_to_store).ty();
        if !flattenable(ctx, mt) || !vector_ok(ctx, vt, mt) {
            return false;
        }
        let Some((flat, index)) = flatten(rw, op, x.base, &x.indices) else { return false };
        // 没有结果：建新的、删旧的
        rw.create(&vector::MaskedStoreOp { base: flat, indices: vec![index], ..x.clone() }, op);
        rw.erase(op);
        true
    }
}

struct PrefetchFlatten;

impl<'a> Rule<'a> for PrefetchFlatten {
    type Root = memref::PrefetchOp;

    fn rewrite(&self, x: &memref::PrefetchOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !flattenable(ctx, rw.ssa().value(x.memref).ty()) {
            return false;
        }
        let Some((flat, index)) = flatten(rw, op, x.memref, &x.indices) else { return false };
        rw.create(&memref::PrefetchOp { memref: flat, indices: vec![index], ..x.clone() }, op);
        rw.erase(op);
        true
    }
}
