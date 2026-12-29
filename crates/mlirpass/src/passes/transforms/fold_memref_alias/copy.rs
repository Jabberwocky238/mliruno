//! 带源、目的两对 memref / 下标的拷贝 op 折过别名 op（上游 `IndexedMemCopyOpOf{SubView,ExpandShape,CollapseShape}OpFolder`，
//! 拷贝的起点不会因折叠而变，所以无条件折）。

use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{Op, OpId, ValueId};
use mlirformat::{Shaped, Printer};
use mlirformat::dialects::{amdgpu, memref, nvgpu};

use super::alias::{AliasOf, Folded};
use crate::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(CopyOfAlias::<memref::DmaStartOp>(PhantomData))
        .add(CopyOfAlias::<nvgpu::DeviceAsyncCopyOp>(PhantomData))
        .add(CopyOfAlias::<amdgpu::GatherToLDSOp>(PhantomData))
        .add(CopyOfAlias::<amdgpu::GlobalLoadAsyncToLDSOp>(PhantomData))
        .add(CopyOfAlias::<amdgpu::MakeDmaBaseOp>(PhantomData))
        .add(CopyOfAlias::<amdgpu::MakeGatherDmaBaseOp>(PhantomData));
}

/// 一对 memref 与下标
#[derive(Clone)]
struct Side {
    memref: ValueId,
    indices: Vec<ValueId>,
}

/// 按下标拷贝的 op（上游 `IndexedMemCopyOpInterface`）
trait IndexedCopy<'a>: Op + Clone {
    /// 源与目的
    fn sides(&self, rw: &Rewriter<'_, '_>) -> Option<[Side; 2]>;

    /// 源、目的下标各自是否已知在界内
    fn inbounds(&self, _: &Rewriter<'_, '_>) -> [bool; 2] {
        [true, true]
    }

    /// 换成新的源与目的
    fn moved(&self, rw: &Rewriter<'_, '_>, sides: [Side; 2]) -> Self;
}

impl<'a> IndexedCopy<'a> for nvgpu::DeviceAsyncCopyOp {
    fn sides(&self, _: &Rewriter<'_, '_>) -> Option<[Side; 2]> {
        Some([Side { memref: self.src, indices: self.src_indices.clone() }, Side { memref: self.dst, indices: self.dst_indices.clone() }])
    }
    fn moved(&self, _: &Rewriter<'_, '_>, [s, d]: [Side; 2]) -> Self {
        Self { src: s.memref, src_indices: s.indices, dst: d.memref, dst_indices: d.indices, ..self.clone() }
    }
}

impl<'a> IndexedCopy<'a> for amdgpu::GatherToLDSOp {
    fn sides(&self, _: &Rewriter<'_, '_>) -> Option<[Side; 2]> {
        Some([Side { memref: self.src, indices: self.src_indices.clone() }, Side { memref: self.dst, indices: self.dst_indices.clone() }])
    }
    /// 源在 fat_raw_buffer 地址空间时下标可能越界（越界读返回 0）
    fn inbounds(&self, rw: &Rewriter<'_, '_>) -> [bool; 2] {
        let ctx = rw.ctx();
        let t = rw.ssa().value(self.src).ty();
        let fat = Shaped::memref(t, ctx).and_then(|m| m.memory_space(ctx).map(|a| alloc::format!("{a}", a = Printer::attr_text(ctx, a)))).is_some_and(|s| s.contains("fat_raw_buffer"));
        [!fat, true]
    }
    fn moved(&self, _: &Rewriter<'_, '_>, [s, d]: [Side; 2]) -> Self {
        Self { src: s.memref, src_indices: s.indices, dst: d.memref, dst_indices: d.indices, ..self.clone() }
    }
}

impl<'a> IndexedCopy<'a> for amdgpu::GlobalLoadAsyncToLDSOp {
    fn sides(&self, _: &Rewriter<'_, '_>) -> Option<[Side; 2]> {
        Some([Side { memref: self.src, indices: self.src_indices.clone() }, Side { memref: self.dst, indices: self.dst_indices.clone() }])
    }
    fn inbounds(&self, _: &Rewriter<'_, '_>) -> [bool; 2] {
        [true, self.mask.is_none()]
    }
    fn moved(&self, _: &Rewriter<'_, '_>, [s, d]: [Side; 2]) -> Self {
        Self { src: s.memref, src_indices: s.indices, dst: d.memref, dst_indices: d.indices, ..self.clone() }
    }
}

impl<'a> IndexedCopy<'a> for amdgpu::MakeDmaBaseOp {
    fn sides(&self, _: &Rewriter<'_, '_>) -> Option<[Side; 2]> {
        Some([Side { memref: self.global, indices: self.global_indices.clone() }, Side { memref: self.lds, indices: self.lds_indices.clone() }])
    }
    fn moved(&self, _: &Rewriter<'_, '_>, [s, d]: [Side; 2]) -> Self {
        Self { global: s.memref, global_indices: s.indices, lds: d.memref, lds_indices: d.indices, ..self.clone() }
    }
}

impl<'a> IndexedCopy<'a> for amdgpu::MakeGatherDmaBaseOp {
    fn sides(&self, _: &Rewriter<'_, '_>) -> Option<[Side; 2]> {
        Some([Side { memref: self.global, indices: self.global_indices.clone() }, Side { memref: self.lds, indices: self.lds_indices.clone() }])
    }
    fn moved(&self, _: &Rewriter<'_, '_>, [s, d]: [Side; 2]) -> Self {
        Self { global: s.memref, global_indices: s.indices, lds: d.memref, lds_indices: d.indices, ..self.clone() }
    }
}

fn rank(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<usize> {
    let ctx = rw.ctx();
    let t = rw.ssa().value(v).ty();
    Some(Shaped::memref(t, ctx)?.shape?.len())
}

/// `memref.dma_start` 的操作数是一整组：
/// `src, src 下标, dst, dst 下标, 元素数, tag, tag 下标[, 步长, 每步元素数]`
impl<'a> IndexedCopy<'a> for memref::DmaStartOp {
    fn sides(&self, rw: &Rewriter<'_, '_>) -> Option<[Side; 2]> {
        let o = &self.operands;
        let src = *o.first()?;
        let ns = rank(rw, src)?;
        let dst = *o.get(1 + ns)?;
        let nd = rank(rw, dst)?;
        Some([Side { memref: src, indices: o.get(1..1 + ns)?.to_vec() }, Side { memref: dst, indices: o.get(2 + ns..2 + ns + nd)?.to_vec() }])
    }
    fn moved(&self, rw: &Rewriter<'_, '_>, [s, d]: [Side; 2]) -> Self {
        let o = &self.operands;
        let (ns, nd) = (rank(rw, o[0]).unwrap_or(0), rank(rw, o[1 + rank(rw, o[0]).unwrap_or(0)]).unwrap_or(0));
        let mut operands = Vec::with_capacity(o.len() + s.indices.len() + d.indices.len());
        operands.push(s.memref);
        operands.extend(s.indices);
        operands.push(d.memref);
        operands.extend(d.indices);
        operands.extend_from_slice(&o[2 + ns + nd..]);
        Self { operands, ..self.clone() }
    }
}

struct CopyOfAlias<T>(PhantomData<fn() -> T>);

impl<'a, T> Rule<'a> for CopyOfAlias<T>
where
    T: IndexedCopy<'a> + 'static,
{
    type Root = T;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(mut sides) = r.sides(rw) else { return false };
        let aliases = [AliasOf::find(rw, sides[0].memref), AliasOf::find(rw, sides[1].memref)];
        if aliases.iter().all(Option::is_none) {
            return false;
        }
        let inbounds = r.inbounds(rw);
        let mut folded = [None, None];
        for (i, a) in aliases.iter().enumerate() {
            if let Some(a) = a {
                let Some(Folded { source, indices }) = a.fold(rw, op, &sides[i].indices, inbounds[i]) else { return false };
                folded[i] = Some(Side { memref: source, indices });
            }
        }
        for (i, f) in folded.into_iter().enumerate() {
            if let Some(f) = f {
                sides[i] = f;
            }
        }
        let new = r.moved(rw, sides);
        rw.update(op, &new)
    }
}
