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

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, OpId, ShapedKind, StridedLayout, Type, ValueId};
use mlirformat::dialects::{memref, vector};
use mlirformat::{Exec, SsaCfg};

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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let mut d = Canonicalize::new().top_down(false);
        let mut t = RuleTable::new();
        t.add(LoadFlatten).add(StoreFlatten).add(VectorLoadFlatten).add(VectorStoreFlatten).add(TransferReadFlatten).add(TransferWriteFlatten).add(AllocFlatten).add(AllocaFlatten);
        t.add(MaskedLoadFlatten).add(MaskedStoreFlatten).add(PrefetchFlatten);
        *d.rules_mut() = t;
        d.run(cx, ssa, op, exec)
    }
}

/// 要展平：多维、恒等或步长布局、元素是整数 / 浮点（上游 `checkFlattenableMemref`）
fn flattenable(ty: &Type<'_>) -> bool {
    let Type::Shaped(s) = ty else { return false };
    if s.kind != ShapedKind::MemRef || ty.dims().is_none_or(|d| d.len() <= 1) {
        return false;
    }
    let layout_ok = s.layout().is_none_or(|l| l.is_identity_map() || StridedLayout::try_from(l).is_ok());
    layout_ok && matches!(ty.element_type(), Type::Integer { .. } | Type::Float(_))
}

/// 最内维步长为 1
fn unit_trailing_stride(ty: &Type<'_>) -> bool {
    MemRefCast::strides_offset(ty).is_some_and(|(s, _)| s.last() == Some(&1))
}

/// 一维、`strided<[1], offset: off>` 的 memref 类型
fn flat_type(src: &Type<'_>, size: i64, offset: i64) -> Type<'static> {
    let mut t = Type::tensor(&[size], src.element_type().owned());
    if let (Type::Shaped(n), Type::Shaped(s)) = (&mut t, src) {
        n.kind = ShapedKind::MemRef;
        n.extras = vec![Attribute::from(StridedLayout { strides: vec![1], offset })];
        n.extras.extend(s.memory_space().map(Attribute::owned));
    }
    t
}

/// 源 memref 展平成一维、下标线性化（上游 `getFlattenMemrefAndOffset`）：给出（一维 memref，线性下标）
fn flatten(rw: &mut Rewriter<'_, '_>, op: OpId, src: ValueId, indices: &[ValueId]) -> Option<(ValueId, ValueId)> {
    let ty = rw.ssa().value(src).ty().owned();
    let (strides, offset) = MemRefCast::strides_offset(&ty)?;
    let shape = ty.dims()?;
    let rank = shape.len();
    let space = ty.shaped().and_then(|s| s.memory_space()).map(Attribute::owned);
    let base = crate::BufferAnalysis::memref_of(&Type::tensor(&[], ty.element_type().owned()), crate::LayoutMap::Identity, space);
    let md = memref::ExtractStridedMetadataOp { source: src, base_buffer: rw.ssa().interners().legacy_ty(&base), offset: rw.ssa().interners().legacy_ty(&Type::Index), sizes: vec![rw.ssa().interners().legacy_ty(&Type::Index); rank], strides: vec![rw.ssa().interners().legacy_ty(&Type::Index); rank], ..Default::default() };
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
    let linear = b.apply(&AffineMap { dims: 0, syms, results: vec![add_mul.floor_div(AffineExpr::Const(1))] }, &offs);
    let products = (0..rank).map(|i| AffineExpr::Sym(2 * i as u32).mul(AffineExpr::Sym(2 * i as u32 + 1)).floor_div(AffineExpr::Const(1))).collect();
    let vals: Vec<Ofr> = (0..rank).flat_map(|i| [strides[i], sizes[i]]).collect();
    let size = b.max(&AffineMap { dims: 0, syms, results: products }, &vals);
    let off = b.apply(&AffineMap { dims: 0, syms: 1, results: vec![AffineExpr::Sym(0).floor_div(AffineExpr::Const(1))] }, &[off]);
    let static_of = |x: Ofr| if let Ofr::C(k) = x { k } else { DYNAMIC };
    let flat_ty = flat_type(&ty, static_of(size), static_of(off));
    let (offsets, static_offsets) = Ofr::split(&[off]);
    let (sizes, static_sizes) = Ofr::split(&[size]);
    let h5 = b.rw().ssa().interners().legacy_ty(&flat_ty);
    let cast = memref::ReinterpretCastOp { source: src, offsets, sizes, strides: Vec::new(), static_offsets, static_sizes, static_strides: Attribute::dense_i64(&[1]), result: h5, ..Default::default() };
    let cast = b.rw().create(&cast, op);
    let flat = b.rw().ssa().op(cast).result(0);
    let index = b.value(linear);
    Some((flat, index))
}

struct LoadFlatten;

impl<'a> Rule<'a> for LoadFlatten {
    type Root = memref::LoadOp;

    fn rewrite(&self, x: &memref::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !flattenable(rw.ssa().value(x.memref).ty()) {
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
        if !flattenable(rw.ssa().value(x.memref).ty()) {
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
fn vector_ok(vec_ty: &Type<'_>, mem_ty: &Type<'_>) -> bool {
    match vec_ty.dims().map(|d| d.len()) {
        Some(0) | None => true,
        Some(1) => unit_trailing_stride(mem_ty),
        _ => false,
    }
}

struct VectorLoadFlatten;

impl<'a> Rule<'a> for VectorLoadFlatten {
    type Root = vector::LoadOp;

    fn rewrite(&self, x: &vector::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mt = rw.ssa().value(x.base).ty().owned();
        if !flattenable(&mt) || !vector_ok(rw.ssa().interners().legacy_type(x.result), &mt) {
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
        let mt = rw.ssa().value(x.base).ty().owned();
        let vt = rw.ssa().value(x.value_to_store).ty().owned();
        if !flattenable(&mt) || !vector_ok(&vt, &mt) {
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
fn transfer_ok(map: &Attribute<'_>, in_bounds: &Attribute<'_>, vec_ty: &Type<'_>, mem_ty: &Type<'_>) -> bool {
    let Ok(m) = AffineMap::try_from(map) else { return false };
    let minor_identity = m.results.iter().enumerate().all(|(i, e)| *e == AffineExpr::Dim(m.dims - m.results.len() as u32 + i as u32));
    let in_b = matches!(in_bounds, Attribute::Array(xs) if xs.iter().all(|x| matches!(x, Attribute::Bool(true))));
    minor_identity && in_b && vector_ok(vec_ty, mem_ty)
}

/// 新的置换映射：一维的次恒等（`(d0) -> (d0)`，零维时 `(d0) -> ()`）
fn flat_map(rank: usize) -> Attribute<'static> {
    let results = if rank == 0 { Vec::new() } else { vec![AffineExpr::Dim(0)] };
    Attribute::from(&AffineMap { dims: 1, syms: 0, results })
}

struct TransferReadFlatten;

impl<'a> Rule<'a> for TransferReadFlatten {
    type Root = vector::TransferReadOp;

    fn rewrite(&self, x: &vector::TransferReadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mt = rw.ssa().value(x.base).ty().owned();
        if !flattenable(&mt) || !transfer_ok(&x.permutation_map, &x.in_bounds, rw.ssa().interners().legacy_type(x.vector), &mt) {
            return false;
        }
        let rank = rw.ssa().interners().legacy_type(x.vector).dims().map_or(0, |d| d.len());
        let Some((flat, index)) = flatten(rw, op, x.base, &x.indices) else { return false };
        rw.replace_with(op, &vector::TransferReadOp { base: flat, indices: vec![index], permutation_map: flat_map(rank), ..x.clone() })
    }
}

struct TransferWriteFlatten;

impl<'a> Rule<'a> for TransferWriteFlatten {
    type Root = vector::TransferWriteOp;

    fn rewrite(&self, x: &vector::TransferWriteOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mt = rw.ssa().value(x.base).ty().owned();
        let vt = rw.ssa().value(x.value_to_store).ty().owned();
        if !flattenable(&mt) || !transfer_ok(&x.permutation_map, &x.in_bounds, &vt, &mt) {
            return false;
        }
        let rank = vt.dims().map_or(0, |d| d.len());
        let Some((flat, index)) = flatten(rw, op, x.base, &x.indices) else { return false };
        {
            // 没有结果：建新的、删旧的
            rw.create(&vector::TransferWriteOp { base: flat, indices: vec![index], permutation_map: flat_map(rank), ..x.clone() }, op);
            rw.erase(op);
            true
        }
    }
}

/// 分配一维的再 `reinterpret_cast` 回原类型（上游 `AllocLikeFlattenPattern`）；给出（新分配的类型, 动态长度, 原大小 / 步长 / 偏移）
fn flat_alloc(rw: &mut Rewriter<'_, '_>, op: OpId, ty: &Type<'static>, dynamic_sizes: &[ValueId]) -> Option<(Type<'static>, Vec<ValueId>, Vec<Ofr>, Vec<i64>, i64)> {
    if !flattenable(ty) {
        return None;
    }
    let (strides, offset) = MemRefCast::strides_offset(ty)?;
    if offset == DYNAMIC || strides.contains(&DYNAMIC) {
        return None;
    }
    let shape = ty.dims()?;
    let mut dyn_iter = dynamic_sizes.iter();
    let sizes: Vec<Ofr> = shape.iter().map(|&d| if d == DYNAMIC { dyn_iter.next().map_or(Ofr::C(0), |&v| Ofr::V(v)) } else { Ofr::C(d) }).collect();
    let rank = shape.len();
    let syms = 2 * rank as u32;
    let products = (0..rank).map(|i| AffineExpr::Sym(2 * i as u32).mul(AffineExpr::Sym(2 * i as u32 + 1)).floor_div(AffineExpr::Const(1))).collect();
    let vals: Vec<Ofr> = (0..rank).flat_map(|i| [Ofr::C(strides[i]), sizes[i]]).collect();
    let mut b = ComposedApply::new(rw, op);
    let mut size = b.max(&AffineMap { dims: 0, syms, results: products }, &vals);
    if offset != 0 {
        size = b.apply(&AffineMap { dims: 0, syms: 1, results: vec![AffineExpr::Sym(0).add(AffineExpr::Const(offset))] }, &[size]);
    }
    let (flat_size, dyn_sizes) = match size {
        Ofr::C(k) => (k, Vec::new()),
        Ofr::V(v) => (DYNAMIC, vec![v]),
    };
    Some((flat_type(ty, flat_size, 0), dyn_sizes, sizes, strides, offset))
}

fn cast_back(rw: &mut Rewriter<'_, '_>, op: OpId, flat: ValueId, ty: &Type<'static>, sizes: &[Ofr], strides: &[i64], offset: i64) -> bool {
    let (dyn_sizes, static_sizes) = Ofr::split(sizes);
    let cast = memref::ReinterpretCastOp { source: flat, offsets: Vec::new(), sizes: dyn_sizes, strides: Vec::new(), static_offsets: Attribute::dense_i64(&[offset]), static_sizes, static_strides: Attribute::dense_i64(strides), result: rw.ssa().interners().legacy_ty(&ty), ..Default::default() };
    rw.replace_with(op, &cast)
}

struct AllocFlatten;

impl<'a> Rule<'a> for AllocFlatten {
    type Root = memref::AllocOp;

    fn rewrite(&self, x: &memref::AllocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h4 = rw.ssa().interners().legacy_type(x.memref).clone();
        let Some((flat_ty, dyn_sizes, sizes, strides, offset)) = flat_alloc(rw, op, &h4, &x.dynamic_sizes) else { return false };
        let memref_ty = rw.ssa().interners().legacy_ty(&flat_ty);
        let n = rw.create(&memref::AllocOp { dynamic_sizes: dyn_sizes, symbol_operands: Vec::new(), alignment: x.alignment.clone(), memref: memref_ty, ..Default::default() }, op);
        let flat = rw.ssa().op(n).result(0);
        let h3 = rw.ssa().interners().legacy_type(x.memref).clone();
        cast_back(rw, op, flat, &h3, &sizes, &strides, offset)
    }
}

struct AllocaFlatten;

impl<'a> Rule<'a> for AllocaFlatten {
    type Root = memref::AllocaOp;

    fn rewrite(&self, x: &memref::AllocaOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h2 = rw.ssa().interners().legacy_type(x.memref).clone();
        let Some((flat_ty, dyn_sizes, sizes, strides, offset)) = flat_alloc(rw, op, &h2, &x.dynamic_sizes) else { return false };
        let memref_ty = rw.ssa().interners().legacy_ty(&flat_ty);
        let n = rw.create(&memref::AllocaOp { dynamic_sizes: dyn_sizes, symbol_operands: Vec::new(), alignment: x.alignment.clone(), memref: memref_ty, ..Default::default() }, op);
        let flat = rw.ssa().op(n).result(0);
        let h1 = rw.ssa().interners().legacy_type(x.memref).clone();
        cast_back(rw, op, flat, &h1, &sizes, &strides, offset)
    }
}

struct MaskedLoadFlatten;

impl<'a> Rule<'a> for MaskedLoadFlatten {
    type Root = vector::MaskedLoadOp;

    fn rewrite(&self, x: &vector::MaskedLoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mt = rw.ssa().value(x.base).ty().owned();
        if !flattenable(&mt) || !vector_ok(rw.ssa().interners().legacy_type(x.result), &mt) {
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
        let mt = rw.ssa().value(x.base).ty().owned();
        let vt = rw.ssa().value(x.value_to_store).ty().owned();
        if !flattenable(&mt) || !vector_ok(&vt, &mt) {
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
        if !flattenable(rw.ssa().value(x.memref).ty()) {
            return false;
        }
        let Some((flat, index)) = flatten(rw, op, x.memref, &x.indices) else { return false };
        rw.create(&memref::PrefetchOp { memref: flat, indices: vec![index], ..x.clone() }, op);
        rw.erase(op);
        true
    }
}
