//! 按下标访问 memref 的 op 折过别名 op（上游 `AccessOpOf{SubView,ExpandShape,CollapseShape}OpFolder`，
//! 各 op 的访问描述见上游 `IndexedAccessOpInterface` 的各方言实现）。

use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{Dim, MemRefType, Op, OpId, ShapedType, Type, ValueId, VectorType};
use mlirformat::dialects::{gpu, memref, nvgpu, vector};

use crate::passes::memref_view::{AliasFolder, Reassociation, SubViewParts};
use crate::passes::affine_apply::Ofr;
use crate::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(AccessOfAlias::<memref::LoadOp>::new())
        .add(AccessOfAlias::<memref::StoreOp>::new())
        .add(AccessOfAlias::<memref::PrefetchOp>::new())
        .add(AccessOfAlias::<memref::AtomicRMWOp>::new())
        .add(AccessOfAlias::<memref::GenericAtomicRMWOp>::new())
        .add(AccessOfAlias::<vector::LoadOp>::new())
        .add(AccessOfAlias::<vector::StoreOp>::new())
        .add(AccessOfAlias::<vector::MaskedLoadOp>::new())
        .add(AccessOfAlias::<vector::MaskedStoreOp>::new())
        .add(AccessOfAlias::<vector::ExpandLoadOp>::new())
        .add(AccessOfAlias::<vector::CompressStoreOp>::new())
        .add(AccessOfAlias::<gpu::SubgroupMmaLoadMatrixOp>::new())
        .add(AccessOfAlias::<gpu::SubgroupMmaStoreMatrixOp>::new())
        .add(AccessOfAlias::<nvgpu::LdMatrixOp>::new());
}

fn ty<'a>(rw: &Rewriter<'_, 'a>, v: ValueId) -> Type<'static> {
    use mlircontext::IntoStatic;
    rw.ssa().value(v).ty().clone().into_static()
}

/// 按下标访问 memref 的 op（上游 `IndexedAccessOpInterface`）
trait IndexedAccess {
    /// 被访问的 memref 与下标所在的操作数组
    const GROUPS: (usize, usize);

    fn memref(&self) -> ValueId;

    fn indices(&self) -> &[ValueId];

    /// 一次访问的形状的秩：末尾这么多维的步长不能被改写改变（标量访问为 0）
    fn accessed_rank(&self, rw: &Rewriter<'_, '_>) -> usize;

    /// 下标已知在界内（上游 `hasInboundsIndices`）
    fn inbounds(&self) -> bool {
        true
    }

    /// 改指向 `memref[indices]`；默认原地换掉两组操作数
    fn retarget(&self, op: OpId, memref: ValueId, indices: &[ValueId], rw: &mut Rewriter<'_, '_>) {
        rw.set_operand_group(op, Self::GROUPS.0, &[memref]);
        rw.set_operand_group(op, Self::GROUPS.1, indices);
    }
}

impl IndexedAccess for memref::LoadOp {
    const GROUPS: (usize, usize) = (0, 1);
    fn memref(&self) -> ValueId {
        self.memref
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        0
    }
}

impl IndexedAccess for memref::StoreOp {
    const GROUPS: (usize, usize) = (1, 2);
    fn memref(&self) -> ValueId {
        self.memref
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        0
    }
}

impl IndexedAccess for memref::PrefetchOp {
    const GROUPS: (usize, usize) = (0, 1);
    fn memref(&self) -> ValueId {
        self.memref
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        0
    }
}

impl IndexedAccess for memref::AtomicRMWOp {
    const GROUPS: (usize, usize) = (1, 2);
    fn memref(&self) -> ValueId {
        self.memref
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        0
    }
}

impl IndexedAccess for memref::GenericAtomicRMWOp {
    const GROUPS: (usize, usize) = (0, 1);
    fn memref(&self) -> ValueId {
        self.memref
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        0
    }
}

impl IndexedAccess for gpu::SubgroupMmaLoadMatrixOp {
    const GROUPS: (usize, usize) = (0, 1);
    fn memref(&self) -> ValueId {
        self.src_memref
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        1
    }
}

impl IndexedAccess for gpu::SubgroupMmaStoreMatrixOp {
    const GROUPS: (usize, usize) = (1, 2);
    fn memref(&self) -> ValueId {
        self.dst_memref
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        1
    }
}

impl IndexedAccess for nvgpu::LdMatrixOp {
    const GROUPS: (usize, usize) = (0, 1);
    fn memref(&self) -> ValueId {
        self.src_memref
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        1
    }
}

/// vector 读写：前导的静态单位维不算访问形状；不支持 0 维向量的 op 至少保留一维
/// （上游 `getAccessedVectorShape`）
fn vector_accessed_rank(t: &Type<'_>, rank_zero: bool) -> usize {
    let Ok(v) = VectorType::try_from(t) else { return 0 };
    let shape = v.shape().unwrap_or(&[]);
    let mut lead = shape.iter().take_while(|d| matches!(d, Dim::Static(1))).count();
    if !rank_zero && lead == shape.len() && lead > 0 {
        lead -= 1;
    }
    shape.len() - lead
}

/// 去掉前 `n` 维的 vector 类型
fn drop_leading(t: &Type<'_>, n: usize) -> Option<Type<'static>> {
    let v = VectorType::try_from(t).ok()?;
    let shape = v.shape()?;
    let (dims, scal): (Vec<i64>, Vec<bool>) = shape[n..].iter().map(|d| match d {
        Dim::Scalable(k) => (*k, true),
        Dim::Static(k) => (*k, false),
        _ => (0, false),
    }).unzip();
    use mlircontext::IntoStatic;
    Some(Type::vector(&dims, &scal, t.element_type().clone().into_static()))
}

/// 新下标比向量秩少时，先把与向量同形的操作数 `shape_cast` 掉前导单位维
fn cast_down(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, n: usize) -> ValueId {
    let t = ty(rw, v);
    let Some(to) = drop_leading(&t, n) else { return v };
    rw.create_value(&vector::ShapeCastOp { source: v, result: to, ..Default::default() }, op)
}

impl IndexedAccess for vector::LoadOp {
    const GROUPS: (usize, usize) = (0, 1);
    fn memref(&self) -> ValueId {
        self.base
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        vector_accessed_rank(&self.result, true)
    }
    fn inbounds(&self) -> bool {
        false
    }
    fn retarget(&self, op: OpId, memref: ValueId, indices: &[ValueId], rw: &mut Rewriter<'_, '_>) {
        let n = rank_of(&self.result).saturating_sub(indices.len());
        if n == 0 {
            rw.set_operand_group(op, 0, &[memref]);
            rw.set_operand_group(op, 1, indices);
            return;
        }
        let Some(result) = drop_leading(&self.result, n) else { return };
        let new = vector::LoadOp { base: memref, indices: indices.to_vec(), result, ..self.clone() };
        cast_back(rw, op, &new, &self.result);
    }
}

impl IndexedAccess for vector::MaskedLoadOp {
    const GROUPS: (usize, usize) = (0, 1);
    fn memref(&self) -> ValueId {
        self.base
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        vector_accessed_rank(&self.result, false)
    }
    fn inbounds(&self) -> bool {
        false
    }
    fn retarget(&self, op: OpId, memref: ValueId, indices: &[ValueId], rw: &mut Rewriter<'_, '_>) {
        let n = rank_of(&self.result).saturating_sub(indices.len());
        if n == 0 {
            rw.set_operand_group(op, 0, &[memref]);
            rw.set_operand_group(op, 1, indices);
            return;
        }
        let Some(result) = drop_leading(&self.result, n) else { return };
        let mask = cast_down(rw, op, self.mask, n);
        let pass_thru = cast_down(rw, op, self.pass_thru, n);
        let new = vector::MaskedLoadOp { base: memref, indices: indices.to_vec(), mask, pass_thru, result, ..self.clone() };
        cast_back(rw, op, &new, &self.result);
    }
}

impl IndexedAccess for vector::ExpandLoadOp {
    const GROUPS: (usize, usize) = (0, 1);
    fn memref(&self) -> ValueId {
        self.base
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn accessed_rank(&self, _: &Rewriter<'_, '_>) -> usize {
        vector_accessed_rank(&self.result, false)
    }
    fn inbounds(&self) -> bool {
        false
    }
    fn retarget(&self, op: OpId, memref: ValueId, indices: &[ValueId], rw: &mut Rewriter<'_, '_>) {
        let n = rank_of(&self.result).saturating_sub(indices.len());
        if n == 0 {
            rw.set_operand_group(op, 0, &[memref]);
            rw.set_operand_group(op, 1, indices);
            return;
        }
        let Some(result) = drop_leading(&self.result, n) else { return };
        let mask = cast_down(rw, op, self.mask, n);
        let pass_thru = cast_down(rw, op, self.pass_thru, n);
        let new = vector::ExpandLoadOp { base: memref, indices: indices.to_vec(), mask, pass_thru, result, ..self.clone() };
        cast_back(rw, op, &new, &self.result);
    }
}

impl IndexedAccess for vector::StoreOp {
    const GROUPS: (usize, usize) = (1, 2);
    fn memref(&self) -> ValueId {
        self.base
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
    fn retarget(&self, op: OpId, memref: ValueId, indices: &[ValueId], rw: &mut Rewriter<'_, '_>) {
        let n = rank_of(&ty(rw, self.value_to_store)).saturating_sub(indices.len());
        if n > 0 {
            let v = cast_down(rw, op, self.value_to_store, n);
            rw.set_operand_group(op, 0, &[v]);
        }
        rw.set_operand_group(op, 1, &[memref]);
        rw.set_operand_group(op, 2, indices);
    }
}

impl IndexedAccess for vector::MaskedStoreOp {
    const GROUPS: (usize, usize) = (0, 1);
    fn memref(&self) -> ValueId {
        self.base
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
    fn retarget(&self, op: OpId, memref: ValueId, indices: &[ValueId], rw: &mut Rewriter<'_, '_>) {
        let n = rank_of(&ty(rw, self.value_to_store)).saturating_sub(indices.len());
        if n > 0 {
            let m = cast_down(rw, op, self.mask, n);
            let v = cast_down(rw, op, self.value_to_store, n);
            rw.set_operand_group(op, 2, &[m]);
            rw.set_operand_group(op, 3, &[v]);
        }
        rw.set_operand_group(op, 0, &[memref]);
        rw.set_operand_group(op, 1, indices);
    }
}

impl IndexedAccess for vector::CompressStoreOp {
    const GROUPS: (usize, usize) = (0, 1);
    fn memref(&self) -> ValueId {
        self.base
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
    fn retarget(&self, op: OpId, memref: ValueId, indices: &[ValueId], rw: &mut Rewriter<'_, '_>) {
        let n = rank_of(&ty(rw, self.value_to_store)).saturating_sub(indices.len());
        if n > 0 {
            let m = cast_down(rw, op, self.mask, n);
            let v = cast_down(rw, op, self.value_to_store, n);
            rw.set_operand_group(op, 2, &[m]);
            rw.set_operand_group(op, 3, &[v]);
        }
        rw.set_operand_group(op, 0, &[memref]);
        rw.set_operand_group(op, 1, indices);
    }
}

fn rank_of(t: &Type<'_>) -> usize {
    VectorType::try_from(t).ok().and_then(|v| v.shape().map(<[Dim]>::len)).unwrap_or(0)
}

/// 建降了秩的读，结果 `shape_cast` 回原类型并替换 `op`
fn cast_back<'a, T: Op<'a>>(rw: &mut Rewriter<'_, 'a>, op: OpId, new: &T, orig: &Type<'static>) {
    let v = rw.create_value(new, op);
    let back = rw.create_value(&vector::ShapeCastOp { source: v, result: orig.clone(), ..Default::default() }, op);
    rw.replace(op, &[back]);
}

/// 根是按下标访问的 op、memref 来自别名 op 时改访问源
struct AccessOfAlias<T>(PhantomData<fn() -> T>);

impl<T> AccessOfAlias<T> {
    fn new() -> Self {
        Self(PhantomData)
    }
}

/// 末尾 `n` 维的静态步长都是 1（上游 `hasTrailingUnitStrides`）
fn trailing_unit_strides(p: &SubViewParts, n: usize) -> bool {
    n == 0 || (n <= p.strides.len() && p.strides[p.strides.len() - n..].iter().all(|s| *s == Ofr::C(1)))
}

/// 末尾 `n` 组都只有一维（上游 `hasTrivialReassociationSuffix`）
fn trivial_suffix(groups: &Reassociation, n: usize) -> bool {
    let g = groups.groups();
    n == 0 || (n <= g.len() && g[g.len() - n..].iter().all(|x| x.len() == 1))
}

fn rank(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<usize> {
    let t = ty(rw, v);
    Some(MemRefType::try_from(&t).ok()?.shape()?.len())
}

impl<'a, T> Rule<'a> for AccessOfAlias<T>
where
    T: IndexedAccess + Op<'a> + 'static,
{
    type Root = T;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let m = r.memref();
        let Some(d) = rw.ssa().value(m).defining_op() else { return false };
        let accessed = r.accessed_rank(rw);
        let def = rw.ssa().op(d);
        let (source, indices) = if let Some(x) = def.get::<memref::SubViewOp>() {
            let Some(p) = SubViewParts::of(&x) else { return false };
            if !trailing_unit_strides(&p, accessed) {
                return false;
            }
            let dropped = p.dropped_dims();
            let src_rank = p.offsets.len();
            if accessed > 1 && dropped.iter().any(|&d| d > src_rank - accessed) {
                return false;
            }
            let mut f = AliasFolder::new(rw, op);
            let Some(idx) = f.through_subview(&x, r.indices()) else { return false };
            (x.source, idx)
        } else if let Some(x) = def.get::<memref::ExpandShapeOp>() {
            let Some(g) = Reassociation::parse(&x.reassociation) else { return false };
            if rank(rw, x.src).is_none_or(|n| n < accessed) || !trivial_suffix(&g, accessed.saturating_sub(1)) {
                return false;
            }
            let mut f = AliasFolder::new(rw, op);
            let Some(idx) = f.through_expand(&x, r.indices(), r.inbounds()) else { return false };
            (x.src, idx)
        } else if let Some(x) = def.get::<memref::CollapseShapeOp>() {
            let Some(g) = Reassociation::parse(&x.reassociation) else { return false };
            if rank(rw, x.src).is_none_or(|n| n < accessed) || !trivial_suffix(&g, accessed.saturating_sub(1)) {
                return false;
            }
            let mut f = AliasFolder::new(rw, op);
            let Some(idx) = f.through_collapse(&x, r.indices(), r.inbounds()) else { return false };
            (x.src, idx)
        } else {
            return false;
        };
        r.retarget(op, source, &indices, rw);
        true
    }
}
