//! 带源、目的两对 memref / 下标的拷贝 op 折过别名 op（上游 `IndexedMemCopyOpOf{SubView,ExpandShape,CollapseShape}OpFolder`，
//! 拷贝的起点不会因折叠而变，所以无条件折）。

use alloc::vec::Vec;

use mlircontext::{Op, OpId, ValueId};
use mlirformat::{Shaped, Printer};
use mlirformat::dialects::{amdgpu, memref, nvgpu};

use super::alias::{rank, AliasOf, Folded};
use crate::{RuleRewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(CopyOfAlias::<memref::DmaStartOp> { sides: dma_sides, inbounds: |_, _| [true, true], set: set_dma });
    t.add(CopyOfAlias::<nvgpu::DeviceAsyncCopyOp> {
        sides: |x, _| Some([Side { memref: x.src, indices: x.src_indices.clone() }, Side { memref: x.dst, indices: x.dst_indices.clone() }]),
        inbounds: |_, _| [true, true],
        set: |x, _, [s, d]| (x.src, x.src_indices, x.dst, x.dst_indices) = (s.memref, s.indices, d.memref, d.indices),
    });
    t.add(CopyOfAlias::<amdgpu::GatherToLDSOp> {
        sides: |x, _| Some([Side { memref: x.src, indices: x.src_indices.clone() }, Side { memref: x.dst, indices: x.dst_indices.clone() }]),
        inbounds: |x, rw| [!in_fat_buffer(rw, x.src), true],
        set: |x, _, [s, d]| (x.src, x.src_indices, x.dst, x.dst_indices) = (s.memref, s.indices, d.memref, d.indices),
    });
    t.add(CopyOfAlias::<amdgpu::GlobalLoadAsyncToLDSOp> {
        sides: |x, _| Some([Side { memref: x.src, indices: x.src_indices.clone() }, Side { memref: x.dst, indices: x.dst_indices.clone() }]),
        inbounds: |x, _| [true, x.mask.is_none()],
        set: |x, _, [s, d]| (x.src, x.src_indices, x.dst, x.dst_indices) = (s.memref, s.indices, d.memref, d.indices),
    });
    t.add(CopyOfAlias::<amdgpu::MakeDmaBaseOp> {
        sides: |x, _| Some([Side { memref: x.global, indices: x.global_indices.clone() }, Side { memref: x.lds, indices: x.lds_indices.clone() }]),
        inbounds: |_, _| [true, true],
        set: |x, _, [s, d]| (x.global, x.global_indices, x.lds, x.lds_indices) = (s.memref, s.indices, d.memref, d.indices),
    });
    t.add(CopyOfAlias::<amdgpu::MakeGatherDmaBaseOp> {
        sides: |x, _| Some([Side { memref: x.global, indices: x.global_indices.clone() }, Side { memref: x.lds, indices: x.lds_indices.clone() }]),
        inbounds: |_, _| [true, true],
        set: |x, _, [s, d]| (x.global, x.global_indices, x.lds, x.lds_indices) = (s.memref, s.indices, d.memref, d.indices),
    });
}

/// 一对 memref 与下标
struct Side {
    memref: ValueId,
    indices: Vec<ValueId>,
}

/// `v` 在 fat_raw_buffer 地址空间：下标可能越界（越界读返回 0）
fn in_fat_buffer(rw: &RuleRewriter<'_, '_>, v: ValueId) -> bool {
    let ctx = rw.ctx();
    Shaped::memref(rw.ty_of(v), ctx).and_then(|m| m.memory_space(ctx).map(|a| Printer::attr_text(ctx, a))).is_some_and(|s| s.contains("fat_raw_buffer"))
}

/// `memref.dma_start` 的操作数是一整组：
/// `src, src 下标, dst, dst 下标, 元素数, tag, tag 下标[, 步长, 每步元素数]`
fn dma_sides(x: &memref::DmaStartOp, rw: &RuleRewriter<'_, '_>) -> Option<[Side; 2]> {
    let o = &x.operands;
    let src = *o.first()?;
    let ns = rank(rw, src)?;
    let dst = *o.get(1 + ns)?;
    let nd = rank(rw, dst)?;
    Some([Side { memref: src, indices: o.get(1..1 + ns)?.to_vec() }, Side { memref: dst, indices: o.get(2 + ns..2 + ns + nd)?.to_vec() }])
}

fn set_dma(x: &mut memref::DmaStartOp, rw: &RuleRewriter<'_, '_>, [s, d]: [Side; 2]) {
    let o = &x.operands;
    let (ns, nd) = (rank(rw, o[0]).unwrap_or(0), rank(rw, o[1 + rank(rw, o[0]).unwrap_or(0)]).unwrap_or(0));
    let mut operands = Vec::with_capacity(o.len() + s.indices.len() + d.indices.len());
    operands.push(s.memref);
    operands.extend(s.indices);
    operands.push(d.memref);
    operands.extend(d.indices);
    operands.extend_from_slice(&o[2 + ns + nd..]);
    x.operands = operands;
}

/// 按下标拷贝的 op（上游 `IndexedMemCopyOpInterface`）：各 op 只差字段名，登记时给出
struct CopyOfAlias<T> {
    /// 源与目的
    sides: fn(&T, &RuleRewriter<'_, '_>) -> Option<[Side; 2]>,
    /// 源、目的下标各自是否已知在界内
    inbounds: fn(&T, &RuleRewriter<'_, '_>) -> [bool; 2],
    /// 换成新的源与目的
    set: fn(&mut T, &RuleRewriter<'_, '_>, [Side; 2]),
}

impl<'a, T> Rule<'a> for CopyOfAlias<T>
where
    T: Op + Clone + 'static,
{
    type Root = T;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let Some(mut sides) = (self.sides)(r, rw) else { return false };
        let aliases = [AliasOf::find(rw, sides[0].memref), AliasOf::find(rw, sides[1].memref)];
        if aliases.iter().all(Option::is_none) {
            return false;
        }
        let inbounds = (self.inbounds)(r, rw);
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
        let mut new = r.clone();
        (self.set)(&mut new, rw, sides);
        rw.update(op, &new)
    }
}
