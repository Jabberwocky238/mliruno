//! 按下标访问 memref 的 op 折过别名 op（上游 `AccessOpOf{SubView,ExpandShape,CollapseShape}OpFolder`，
//! 各 op 的访问描述见上游 `IndexedAccessOpInterface` 的各方言实现）。

use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{Dim, Op, OpId, Ty, TypeData, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{amdgpu, gpu, memref, nvgpu, vector};

use super::alias::{AliasOf, Folded};
use crate::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t
        .add(AccessOfAlias::<memref::LoadOp>(PhantomData))
        .add(AccessOfAlias::<memref::StoreOp>(PhantomData))
        .add(AccessOfAlias::<memref::PrefetchOp>(PhantomData))
        .add(AccessOfAlias::<memref::AtomicRMWOp>(PhantomData))
        .add(AccessOfAlias::<memref::GenericAtomicRMWOp>(PhantomData))
        .add(AccessOfAlias::<gpu::SubgroupMmaLoadMatrixOp>(PhantomData))
        .add(AccessOfAlias::<gpu::SubgroupMmaStoreMatrixOp>(PhantomData))
        .add(AccessOfAlias::<nvgpu::LdMatrixOp>(PhantomData))
        .add(AccessOfAlias::<amdgpu::TransposeLoadOp>(PhantomData))
        .add(AccessOfAlias::<amdgpu::GlobalTransposeLoadOp>(PhantomData))
        .add(AccessOfAlias::<amdgpu::DsBarrierInitOp>(PhantomData))
        .add(AccessOfAlias::<amdgpu::DsBarrierPollStateOp>(PhantomData))
        .add(AccessOfAlias::<amdgpu::DsAsyncBarrierArriveOp>(PhantomData))
        .add(AccessOfAlias::<amdgpu::DsBarrierArriveOp>(PhantomData))
        .add(AccessOfAlias::<amdgpu::MakeDmaDescriptorOp>(PhantomData))
        .add(AccessOfAlias::<amdgpu::MakeGatherDmaDescriptorOp>(PhantomData))
        .add(AccessOfAlias::<vector::LoadOp>(PhantomData))
        .add(AccessOfAlias::<vector::StoreOp>(PhantomData))
        .add(AccessOfAlias::<vector::MaskedLoadOp>(PhantomData))
        .add(AccessOfAlias::<vector::MaskedStoreOp>(PhantomData))
        .add(AccessOfAlias::<vector::ExpandLoadOp>(PhantomData))
        .add(AccessOfAlias::<vector::CompressStoreOp>(PhantomData));
}

fn ty(rw: &Rewriter<'_, '_>, v: ValueId) -> Ty {
    rw.ssa().value(v).ty().clone().into_static()
}

/// 按下标访问 memref 的 op（上游 `IndexedAccessOpInterface`）
trait IndexedAccess<'a>: Op + Clone {
    /// 被访问的 memref（可选操作数没给时没有）
    fn memref(&self) -> Option<ValueId>;

    fn indices(&self) -> &[ValueId];

    /// 一次访问的形状的秩：末尾这么多维的步长不能被改写改变（标量访问为 0）
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        0
    }

    /// 下标已知在界内（上游 `hasInboundsIndices`）
    fn inbounds(&self) -> bool {
        true
    }

    /// 换成访问 `memref[indices]` 的同一个 op
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self;

    /// 改指向 `memref[indices]`；默认原地写回 [`IndexedAccess::moved`]
    fn retarget(&self, op: OpId, memref: ValueId, indices: Vec<ValueId>, rw: &mut Rewriter<'_, 'a>) {
        let new = self.moved(memref, indices);
        rw.update(op, &new);
    }
}

impl<'a> IndexedAccess<'a> for memref::LoadOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.memref)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { memref: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for memref::StoreOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.memref)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { memref: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for memref::PrefetchOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.memref)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { memref: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for memref::AtomicRMWOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.memref)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { memref: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for memref::GenericAtomicRMWOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.memref)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { memref: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for gpu::SubgroupMmaLoadMatrixOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.src_memref)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        1
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { src_memref: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for gpu::SubgroupMmaStoreMatrixOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.dst_memref)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        1
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { dst_memref: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for nvgpu::LdMatrixOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.src_memref)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        1
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { src_memref: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for amdgpu::TransposeLoadOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.src)
    }
    fn indices(&self) -> &[ValueId] {
        &self.src_indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        1
    }
    fn moved(&self, memref: ValueId, src_indices: Vec<ValueId>) -> Self {
        Self { src: memref, src_indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for amdgpu::GlobalTransposeLoadOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.src)
    }
    fn indices(&self) -> &[ValueId] {
        &self.src_indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        1
    }
    fn moved(&self, memref: ValueId, src_indices: Vec<ValueId>) -> Self {
        Self { src: memref, src_indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for amdgpu::DsBarrierInitOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.base)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { base: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for amdgpu::DsBarrierPollStateOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.base)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { base: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for amdgpu::DsAsyncBarrierArriveOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.base)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { base: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for amdgpu::DsBarrierArriveOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.base)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn moved(&self, memref: ValueId, indices: Vec<ValueId>) -> Self {
        Self { base: memref, indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for amdgpu::MakeDmaDescriptorOp {
    fn memref(&self) -> Option<ValueId> {
        self.atomic_barrier_address
    }
    fn indices(&self) -> &[ValueId] {
        &self.atomic_barrier_indices
    }
    fn moved(&self, memref: ValueId, atomic_barrier_indices: Vec<ValueId>) -> Self {
        Self { atomic_barrier_address: Some(memref), atomic_barrier_indices, ..self.clone() }
    }
}

impl<'a> IndexedAccess<'a> for amdgpu::MakeGatherDmaDescriptorOp {
    fn memref(&self) -> Option<ValueId> {
        self.atomic_barrier_address
    }
    fn indices(&self) -> &[ValueId] {
        &self.atomic_barrier_indices
    }
    fn moved(&self, memref: ValueId, atomic_barrier_indices: Vec<ValueId>) -> Self {
        Self { atomic_barrier_address: Some(memref), atomic_barrier_indices, ..self.clone() }
    }
}

/// vector 读写：前导的静态单位维不算访问形状；不支持 0 维向量的 op 至少保留一维
/// （上游 `getAccessedVectorShape`）
fn vector_accessed_rank(t: Ty, rank_zero: bool) -> usize {
    let Ok(v) = Shaped::vector(t) else { return 0 };
    let shape = v.shape().unwrap_or(&[]);
    let mut lead = shape.iter().take_while(|d| matches!(d, Dim::Static(1))).count();
    if !rank_zero && lead == shape.len() && lead > 0 {
        lead -= 1;
    }
    shape.len() - lead
}

fn rank_of(t: Ty) -> usize {
    Shaped::vector(t).ok().and_then(|v| v.shape().map(<[Dim]>::len)).unwrap_or(0)
}

/// 去掉前 `n` 维的 vector 类型
fn drop_leading(t: Ty, n: usize) -> Option<Ty> {
    let v = Shaped::vector(t).ok()?;
    let (dims, scal): (Vec<i64>, Vec<bool>) = v.shape()?[n..]
        .iter()
        .map(|d| match d {
            Dim::Scalable(k) => (*k, true),
            Dim::Static(k) => (*k, false),
            _ => (0, false),
        })
        .unzip();
    Some(Type::vector(&dims, &scal, t.element_type().clone().into_static()))
}

/// 新下标比向量秩少时，把与向量同形的操作数 `shape_cast` 掉前 `n` 维
fn cast_down(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, n: usize) -> ValueId {
    let t = ty(rw, v);
    let Some(to) = drop_leading(&t, n) else { return v };
    rw.create_value(&vector::ShapeCastOp { source: v, result: rw.ssa().cfg().interners().legacy_ty(&to), ..Default::default() }, op)
}

/// 建降了秩的读，结果 `shape_cast` 回原类型并替换 `op`
fn cast_back<'a, T: Op>(rw: &mut Rewriter<'_, 'a>, op: OpId, new: &T, orig: Ty) {
    let v = rw.create_value(new, op);
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&orig);
    let back = rw.create_value(&vector::ShapeCastOp { source: v, result: result_ty, ..Default::default() }, op);
    rw.replace(op, &[back]);
}

impl<'a> IndexedAccess<'a> for vector::LoadOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.base)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, rw: &Rewriter<'_, '_>) -> usize {
        vector_accessed_rank(rw.ssa().cfg().interners().legacy_type(self.result), true)
    }
    fn inbounds(&self) -> bool {
        false
    }
    fn moved(&self, base: ValueId, indices: Vec<ValueId>) -> Self {
        Self { base, indices, ..self.clone() }
    }
    fn retarget(&self, op: OpId, memref: ValueId, indices: Vec<ValueId>, rw: &mut Rewriter<'_, 'a>) {
        let n = rank_of(rw.ssa().cfg().interners().legacy_type(self.result)).saturating_sub(indices.len());
        let Some(result) = drop_leading(rw.ssa().cfg().interners().legacy_type(self.result), n).filter(|_| n > 0) else {
            let new = self.moved(memref, indices);
            rw.update(op, &new);
            return;
        };
        let new = Self { result: rw.ssa().cfg().interners().legacy_ty(&result), ..self.moved(memref, indices) };
        let old = rw.ssa().cfg().interners().legacy_type(self.result).clone();
        cast_back(rw, op, &new, &old);
    }
}

impl<'a> IndexedAccess<'a> for vector::MaskedLoadOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.base)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, rw: &Rewriter<'_, '_>) -> usize {
        vector_accessed_rank(rw.ssa().cfg().interners().legacy_type(self.result), false)
    }
    fn inbounds(&self) -> bool {
        false
    }
    fn moved(&self, base: ValueId, indices: Vec<ValueId>) -> Self {
        Self { base, indices, ..self.clone() }
    }
    fn retarget(&self, op: OpId, memref: ValueId, indices: Vec<ValueId>, rw: &mut Rewriter<'_, 'a>) {
        let n = rank_of(rw.ssa().cfg().interners().legacy_type(self.result)).saturating_sub(indices.len());
        let Some(result) = drop_leading(rw.ssa().cfg().interners().legacy_type(self.result), n).filter(|_| n > 0) else {
            let new = self.moved(memref, indices);
            rw.update(op, &new);
            return;
        };
        let mask = cast_down(rw, op, self.mask, n);
        let pass_thru = cast_down(rw, op, self.pass_thru, n);
        let new = Self { mask, pass_thru, result: rw.ssa().cfg().interners().legacy_ty(&result), ..self.moved(memref, indices) };
        let old = rw.ssa().cfg().interners().legacy_type(self.result).clone();
        cast_back(rw, op, &new, &old);
    }
}

impl<'a> IndexedAccess<'a> for vector::ExpandLoadOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.base)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, rw: &Rewriter<'_, '_>) -> usize {
        vector_accessed_rank(rw.ssa().cfg().interners().legacy_type(self.result), false)
    }
    fn inbounds(&self) -> bool {
        false
    }
    fn moved(&self, base: ValueId, indices: Vec<ValueId>) -> Self {
        Self { base, indices, ..self.clone() }
    }
    fn retarget(&self, op: OpId, memref: ValueId, indices: Vec<ValueId>, rw: &mut Rewriter<'_, 'a>) {
        let n = rank_of(rw.ssa().cfg().interners().legacy_type(self.result)).saturating_sub(indices.len());
        let Some(result) = drop_leading(rw.ssa().cfg().interners().legacy_type(self.result), n).filter(|_| n > 0) else {
            let new = self.moved(memref, indices);
            rw.update(op, &new);
            return;
        };
        let mask = cast_down(rw, op, self.mask, n);
        let pass_thru = cast_down(rw, op, self.pass_thru, n);
        let new = Self { mask, pass_thru, result: rw.ssa().cfg().interners().legacy_ty(&result), ..self.moved(memref, indices) };
        let old = rw.ssa().cfg().interners().legacy_type(self.result).clone();
        cast_back(rw, op, &new, &old);
    }
}

impl<'a> IndexedAccess<'a> for vector::StoreOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.base)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, rw: &Rewriter<'_, '_>) -> usize {
        vector_accessed_rank(&ty(rw, self.value_to_store), true)
    }
    fn inbounds(&self) -> bool {
        false
    }
    fn moved(&self, base: ValueId, indices: Vec<ValueId>) -> Self {
        Self { base, indices, ..self.clone() }
    }
    fn retarget(&self, op: OpId, memref: ValueId, indices: Vec<ValueId>, rw: &mut Rewriter<'_, 'a>) {
        let n = rank_of(&ty(rw, self.value_to_store)).saturating_sub(indices.len());
        let mut new = self.moved(memref, indices);
        if n > 0 {
            new.value_to_store = cast_down(rw, op, self.value_to_store, n);
        }
        rw.update(op, &new);
    }
}

impl<'a> IndexedAccess<'a> for vector::MaskedStoreOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.base)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, rw: &Rewriter<'_, '_>) -> usize {
        vector_accessed_rank(&ty(rw, self.value_to_store), false)
    }
    fn inbounds(&self) -> bool {
        false
    }
    fn moved(&self, base: ValueId, indices: Vec<ValueId>) -> Self {
        Self { base, indices, ..self.clone() }
    }
    fn retarget(&self, op: OpId, memref: ValueId, indices: Vec<ValueId>, rw: &mut Rewriter<'_, 'a>) {
        let n = rank_of(&ty(rw, self.value_to_store)).saturating_sub(indices.len());
        let mut new = self.moved(memref, indices);
        if n > 0 {
            // 同上游按操作数顺序先 mask 后值
            new.mask = cast_down(rw, op, self.mask, n);
            new.value_to_store = cast_down(rw, op, self.value_to_store, n);
        }
        rw.update(op, &new);
    }
}

impl<'a> IndexedAccess<'a> for vector::CompressStoreOp {
    fn memref(&self) -> Option<ValueId> {
        Some(self.base)
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, rw: &Rewriter<'_, '_>) -> usize {
        vector_accessed_rank(&ty(rw, self.value_to_store), false)
    }
    fn inbounds(&self) -> bool {
        false
    }
    fn moved(&self, base: ValueId, indices: Vec<ValueId>) -> Self {
        Self { base, indices, ..self.clone() }
    }
    fn retarget(&self, op: OpId, memref: ValueId, indices: Vec<ValueId>, rw: &mut Rewriter<'_, 'a>) {
        let n = rank_of(&ty(rw, self.value_to_store)).saturating_sub(indices.len());
        let mut new = self.moved(memref, indices);
        if n > 0 {
            // 同上游按操作数顺序先 mask 后值
            new.mask = cast_down(rw, op, self.mask, n);
            new.value_to_store = cast_down(rw, op, self.value_to_store, n);
        }
        rw.update(op, &new);
    }
}

/// 根是按下标访问的 op、memref 来自别名 op 时改访问源
struct AccessOfAlias<T>(PhantomData<fn() -> T>);

impl<'a, T> Rule<'a> for AccessOfAlias<T>
where
    T: IndexedAccess<'a> + 'static,
{
    type Root = T;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(m) = r.memref() else { return false };
        let Some(alias) = AliasOf::find(rw, m) else { return false };
        let accessed = r.accessed_rank(rw);
        if !alias.keeps_trailing(rw, accessed) {
            return false;
        }
        let Some(Folded { source, indices }) = alias.fold(rw, op, r.indices(), r.inbounds()) else { return false };
        r.retarget(op, source, indices, rw);
        true
    }
}
