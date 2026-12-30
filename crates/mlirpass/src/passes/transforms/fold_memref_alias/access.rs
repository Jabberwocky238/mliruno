//! 按下标访问 memref 的 op 折过别名 op（上游 `AccessOpOf{SubView,ExpandShape,CollapseShape}OpFolder`，
//! 各 op 的访问描述见上游 `IndexedAccessOpInterface` 的各方言实现）。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Dim, Op, OpId, Ty, ValueId, Context};
use mlirformat::Shaped;
use mlirformat::dialects::{amdgpu, gpu, memref, nvgpu, vector};

use super::alias::{AliasOf, Folded};
use crate::{RuleRewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(AccessOfAlias::<memref::LoadOp>::new(|x| (Some(x.memref), &x.indices), |x, m, i| (x.memref, x.indices) = (m, i)));
    t.add(AccessOfAlias::<memref::StoreOp>::new(|x| (Some(x.memref), &x.indices), |x, m, i| (x.memref, x.indices) = (m, i)));
    t.add(AccessOfAlias::<memref::PrefetchOp>::new(|x| (Some(x.memref), &x.indices), |x, m, i| (x.memref, x.indices) = (m, i)));
    t.add(AccessOfAlias::<memref::AtomicRMWOp>::new(|x| (Some(x.memref), &x.indices), |x, m, i| (x.memref, x.indices) = (m, i)));
    t.add(AccessOfAlias::<memref::GenericAtomicRMWOp>::new(|x| (Some(x.memref), &x.indices), |x, m, i| (x.memref, x.indices) = (m, i)));
    t.add(AccessOfAlias::<gpu::SubgroupMmaLoadMatrixOp>::new(|x| (Some(x.src_memref), &x.indices), |x, m, i| (x.src_memref, x.indices) = (m, i)).rank(1));
    t.add(AccessOfAlias::<gpu::SubgroupMmaStoreMatrixOp>::new(|x| (Some(x.dst_memref), &x.indices), |x, m, i| (x.dst_memref, x.indices) = (m, i)).rank(1));
    t.add(AccessOfAlias::<nvgpu::LdMatrixOp>::new(|x| (Some(x.src_memref), &x.indices), |x, m, i| (x.src_memref, x.indices) = (m, i)).rank(1));
    t.add(AccessOfAlias::<amdgpu::TransposeLoadOp>::new(|x| (Some(x.src), &x.src_indices), |x, m, i| (x.src, x.src_indices) = (m, i)).rank(1));
    t.add(AccessOfAlias::<amdgpu::GlobalTransposeLoadOp>::new(|x| (Some(x.src), &x.src_indices), |x, m, i| (x.src, x.src_indices) = (m, i)).rank(1));
    t.add(AccessOfAlias::<amdgpu::DsBarrierInitOp>::new(|x| (Some(x.base), &x.indices), |x, m, i| (x.base, x.indices) = (m, i)));
    t.add(AccessOfAlias::<amdgpu::DsBarrierPollStateOp>::new(|x| (Some(x.base), &x.indices), |x, m, i| (x.base, x.indices) = (m, i)));
    t.add(AccessOfAlias::<amdgpu::DsAsyncBarrierArriveOp>::new(|x| (Some(x.base), &x.indices), |x, m, i| (x.base, x.indices) = (m, i)));
    t.add(AccessOfAlias::<amdgpu::DsBarrierArriveOp>::new(|x| (Some(x.base), &x.indices), |x, m, i| (x.base, x.indices) = (m, i)));
    t.add(AccessOfAlias::<amdgpu::MakeDmaDescriptorOp>::new(|x| (x.atomic_barrier_address, &x.atomic_barrier_indices), |x, m, i| (x.atomic_barrier_address, x.atomic_barrier_indices) = (Some(m), i)));
    t.add(AccessOfAlias::<amdgpu::MakeGatherDmaDescriptorOp>::new(|x| (x.atomic_barrier_address, &x.atomic_barrier_indices), |x, m, i| (x.atomic_barrier_address, x.atomic_barrier_indices) = (Some(m), i)));
    t.add(AccessOfAlias::<vector::LoadOp>::new(|x| (Some(x.base), &x.indices), |x, m, i| (x.base, x.indices) = (m, i)).vector(VectorPart {
        ty: |x, _| x.result,
        rank_zero: true,
        operands: |_| Vec::new(),
        result: Some(|x| &mut x.result),
    }));
    t.add(AccessOfAlias::<vector::StoreOp>::new(|x| (Some(x.base), &x.indices), |x, m, i| (x.base, x.indices) = (m, i)).vector(VectorPart {
        ty: |x, rw| rw.ty_of(x.value_to_store),
        rank_zero: true,
        operands: |x| vec![&mut x.value_to_store],
        result: None,
    }));
    t.add(AccessOfAlias::<vector::MaskedLoadOp>::new(|x| (Some(x.base), &x.indices), |x, m, i| (x.base, x.indices) = (m, i)).vector(VectorPart {
        ty: |x, _| x.result,
        rank_zero: false,
        operands: |x| vec![&mut x.mask, &mut x.pass_thru],
        result: Some(|x| &mut x.result),
    }));
    t.add(AccessOfAlias::<vector::MaskedStoreOp>::new(|x| (Some(x.base), &x.indices), |x, m, i| (x.base, x.indices) = (m, i)).vector(VectorPart {
        ty: |x, rw| rw.ty_of(x.value_to_store),
        rank_zero: false,
        operands: |x| vec![&mut x.mask, &mut x.value_to_store],
        result: None,
    }));
    t.add(AccessOfAlias::<vector::ExpandLoadOp>::new(|x| (Some(x.base), &x.indices), |x, m, i| (x.base, x.indices) = (m, i)).vector(VectorPart {
        ty: |x, _| x.result,
        rank_zero: false,
        operands: |x| vec![&mut x.mask, &mut x.pass_thru],
        result: Some(|x| &mut x.result),
    }));
    t.add(AccessOfAlias::<vector::CompressStoreOp>::new(|x| (Some(x.base), &x.indices), |x, m, i| (x.base, x.indices) = (m, i)).vector(VectorPart {
        ty: |x, rw| rw.ty_of(x.value_to_store),
        rank_zero: false,
        operands: |x| vec![&mut x.mask, &mut x.value_to_store],
        result: None,
    }));
}

/// vector 读写：前导的静态单位维不算访问形状；不支持 0 维向量的 op 至少保留一维
/// （上游 `getAccessedVectorShape`）
fn vector_accessed_rank(ctx: &Context, t: Ty, rank_zero: bool) -> usize {
    let Some(v) = Shaped::vector(t, ctx) else { return 0 };
    let shape = v.shape.unwrap_or(&[]);
    let mut lead = shape.iter().take_while(|d| matches!(d, Dim::Static(1))).count();
    if !rank_zero && lead == shape.len() && lead > 0 {
        lead -= 1;
    }
    shape.len() - lead
}

fn rank_of(ctx: &Context, t: Ty) -> usize {
    Shaped::vector(t, ctx).and_then(|v| v.shape.map(<[Dim]>::len)).unwrap_or(0)
}

/// 去掉前 `n` 维的 vector 类型
fn drop_leading(ctx: &Context, t: Ty, n: usize) -> Option<Ty> {
    let v = Shaped::vector(t, ctx)?;
    let (dims, scal): (Vec<i64>, Vec<bool>) = v.shape?[n..]
        .iter()
        .map(|d| match d {
            Dim::Scalable(k) => (*k, true),
            Dim::Static(k) => (*k, false),
            _ => (0, false),
        })
        .unzip();
    Some(ctx.scalable_vector(&dims, &scal, ctx.elem(t)))
}

/// 新下标比向量秩少时，把与向量同形的操作数 `shape_cast` 掉前 `n` 维
fn cast_down(rw: &mut RuleRewriter<'_, '_>, op: OpId, v: ValueId, n: usize) -> ValueId {
    let ctx = rw.ctx();
    let t = rw.ty_of(v);
    let Some(to) = drop_leading(ctx, t, n) else { return v };
    rw.create_value(&vector::ShapeCastOp { source: v, result: to, ..Default::default() }, op)
}

/// 建降了秩的读，结果 `shape_cast` 回原类型并替换 `op`
fn cast_back<'a, T: Op>(rw: &mut RuleRewriter<'_, 'a>, op: OpId, new: &T, orig: Ty) {
    let v = rw.create_value(new, op);
    rw.replace_with(op, &vector::ShapeCastOp { source: v, result: orig, ..Default::default() });
}

/// 根是按下标访问 memref 的 op（上游 `IndexedAccessOpInterface`）、memref 来自别名 op 时改访问源。
/// 各 op 只差字段名与访问的形状，登记时给出
struct AccessOfAlias<T> {
    /// 被访问的 memref（可选操作数没给时没有）与下标
    at: fn(&T) -> (Option<ValueId>, &[ValueId]),
    /// 换成访问 `memref[indices]`
    set: fn(&mut T, ValueId, Vec<ValueId>),
    /// 一次访问的形状的秩：末尾这么多维的步长不能被改写改变（标量访问为 0）
    rank: usize,
    /// 读写 vector 的（访问的秩由 vector 定）
    vector: Option<VectorPart<T>>,
}

/// 读写 vector 的 op 里随 vector 形状变的部分
struct VectorPart<T> {
    /// 读写的 vector 类型
    ty: fn(&T, &RuleRewriter<'_, '_>) -> Ty,
    /// 支持 0 维向量
    rank_zero: bool,
    /// 与向量同形的操作数，按操作数次序（同上游：先 mask 后值）
    operands: fn(&mut T) -> Vec<&mut ValueId>,
    /// 读的结果类型；写的没有
    result: Option<fn(&mut T) -> &mut Ty>,
}

impl<T> AccessOfAlias<T> {
    fn new(at: fn(&T) -> (Option<ValueId>, &[ValueId]), set: fn(&mut T, ValueId, Vec<ValueId>)) -> Self {
        Self { at, set, rank: 0, vector: None }
    }

    fn rank(self, rank: usize) -> Self {
        Self { rank, ..self }
    }

    fn vector(self, v: VectorPart<T>) -> Self {
        Self { vector: Some(v), ..self }
    }
}

impl<'a, T> Rule<'a> for AccessOfAlias<T>
where
    T: Op + Clone + 'static,
{
    type Root = T;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let (Some(m), indices) = (self.at)(r) else { return false };
        let Some(alias) = AliasOf::find(rw, m) else { return false };
        let ctx = rw.ctx();
        // vector 读写的下标不知道在不在界内，其余的已知在界内（上游 `hasInboundsIndices`）
        let vector = self.vector.as_ref().map(|v| (v, (v.ty)(r, rw)));
        let accessed = vector.as_ref().map_or(self.rank, |(v, t)| vector_accessed_rank(ctx, *t, v.rank_zero));
        if !alias.keeps_trailing(rw, accessed) {
            return false;
        }
        let Some(Folded { source, indices }) = alias.fold(rw, op, indices, vector.is_none()) else { return false };
        let count = indices.len();
        let mut new = r.clone();
        (self.set)(&mut new, source, indices);
        if let Some((v, t)) = vector
            && let n = rank_of(ctx, t).saturating_sub(count)
            && n > 0
        {
            for x in (v.operands)(&mut new) {
                *x = cast_down(rw, op, *x, n);
            }
            if let Some((result, to)) = v.result.zip(drop_leading(ctx, t, n)) {
                *result(&mut new) = to;
                cast_back(rw, op, &new, t);
                return true;
            }
        }
        rw.update(op, &new);
        true
    }
}
