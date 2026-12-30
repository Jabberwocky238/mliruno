//! `vector.transfer_read` / `transfer_write` 的 base 折过别名 op（上游 `TransferOpOf{SubView,ExpandShape,CollapseShape}OpFolder`）。

use alloc::vec::Vec;

use mlircontext::{Attr, Dim, OpId, Ty, ValueId, AttrTrait, Context};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::{memref, vector};

use crate::passes::affine_apply::Ofr;
use crate::passes::memref_view::{AliasFolder, Reassociation, SubViewParts};
use crate::{RuleRewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(TransferOfAlias::<vector::TransferReadOp> {
        parts: |x, _| Transfer { base: x.base, indices: &x.indices, map: x.permutation_map, in_bounds: x.in_bounds, masked: !x.mask.is_empty(), vector: x.vector },
        set: |x, base, indices, map| (x.base, x.indices, x.permutation_map) = (base, indices, map),
    });
    t.add(TransferOfAlias::<vector::TransferWriteOp> {
        parts: |x, rw| Transfer { base: x.base, indices: &x.indices, map: x.permutation_map, in_bounds: x.in_bounds, masked: !x.mask.is_empty(), vector: rw.ty_of(x.value_to_store) },
        set: |x, base, indices, map| (x.base, x.indices, x.permutation_map) = (base, indices, map),
    });
}

/// vector 传输 op（上游 `VectorTransferOpInterface` 用到的部分）
struct Transfer<'x> {
    base: ValueId,
    indices: &'x [ValueId],
    /// 置换映射
    map: Attr,
    in_bounds: Attr,
    masked: bool,
    vector: Ty,
}

/// 置换映射扩到 `rank` 维，降掉的维跳过（上游 `expandDimsToRank`）
fn expand_dims(map: &AffineMap, rank: usize, dropped: &[usize]) -> AffineMap {
    let kept: Vec<u32> = (0..rank as u32).filter(|d| !dropped.contains(&(*d as usize))).collect();
    let pairs: Vec<(AffineExpr, AffineExpr)> = kept.iter().enumerate().map(|(i, &k)| (AffineExpr::Dim(i as u32), AffineExpr::Dim(k))).collect();
    let results = map.results.iter().map(|e| e.replace_all(&pairs)).collect();
    AffineMap { dims: rank as u32, syms: map.syms, results }
}

/// 后 `n` 维的恒等映射（上游 `getMinorIdentityMap`）
fn minor_identity(rank: usize, n: usize) -> AffineMap {
    AffineMap { dims: rank as u32, syms: 0, results: (rank - n..rank).map(|d| AffineExpr::Dim(d as u32)).collect() }
}

fn rank_of(ctx: &Context, t: Ty) -> Option<usize> {
    if let Some(m) = Shaped::memref(t, ctx) {
        return m.shape.map(<[Dim]>::len);
    }
    Shaped::vector(t, ctx)?.shape.map(<[Dim]>::len)
}

struct TransferOfAlias<T> {
    parts: for<'x> fn(&'x T, &RuleRewriter<'_, '_>) -> Transfer<'x>,
    /// 换成 `base[indices]` 与新的置换映射
    set: fn(&mut T, ValueId, Vec<ValueId>, Attr),
}

impl<'a, T> Rule<'a> for TransferOfAlias<T>
where
    T: mlircontext::Op + Clone + 'static,
{
    type Root = T;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let t = (self.parts)(r, rw);
        let Some(d) = rw.ssa().value(t.base).defining_op() else { return false };
        let Some(perm) = AffineMap::of(t.map, ctx) else { return false };
        if perm.has_out_of_bounds_dim(ctx, t.in_bounds) {
            return false;
        }
        let Some(vec_rank) = rank_of(ctx, t.vector) else { return false };
        let def = rw.ssa().op(d);
        let (source, indices, map) = if let Some(x) = def.get::<memref::SubViewOp>() {
            let Some(p) = SubViewParts::of(rw.ssa(), &x) else { return false };
            if vec_rank > p.strides.len() || !p.strides[p.strides.len() - vec_rank..].iter().all(|s| *s == Ofr::C(1)) {
                return false;
            }
            let map = expand_dims(&perm, p.offsets.len(), &p.dropped_dims());
            let mut f = AliasFolder::new(rw, op);
            let Some(idx) = f.through_subview(ctx, &x, t.indices) else { return false };
            (x.source, idx, map)
        } else if let Some(x) = def.get::<memref::ExpandShapeOp>() {
            let Some(src_rank) = rank_of(ctx, rw.ty_of(x.src)) else { return false };
            let Some(g) = Reassociation::parse(ctx, x.reassociation) else { return false };
            if src_rank < vec_rank {
                return false;
            }
            let mut results = Vec::with_capacity(perm.results.len());
            for e in &perm.results {
                let AffineExpr::Dim(dim) = e else { return false };
                let Some(s) = g.groups().iter().position(|grp| grp.last() == Some(&(*dim as usize))) else { return false };
                results.push(AffineExpr::Dim(s as u32));
            }
            let map = AffineMap { dims: src_rank as u32, syms: 0, results };
            let mut f = AliasFolder::new(rw, op);
            let Some(idx) = f.through_expand(ctx, &x, t.indices, !t.masked) else { return false };
            (x.src, idx, map)
        } else if let Some(x) = def.get::<memref::CollapseShapeOp>() {
            let Some(base_rank) = rank_of(ctx, rw.ty_of(t.base)) else { return false };
            if perm != minor_identity(base_rank, vec_rank) {
                return false;
            }
            let Some(src_rank) = rank_of(ctx, rw.ty_of(x.src)) else { return false };
            let Some(g) = Reassociation::parse(ctx, x.reassociation) else { return false };
            let gs = g.groups();
            if src_rank < vec_rank || vec_rank > gs.len() || !gs[gs.len() - vec_rank..].iter().all(|x| x.len() == 1) {
                return false;
            }
            let mut f = AliasFolder::new(rw, op);
            let Some(idx) = f.through_collapse(ctx, &x, t.indices, !t.masked) else { return false };
            (x.src, idx, minor_identity(src_rank, vec_rank))
        } else {
            return false;
        };
        let mut new = r.clone();
        (self.set)(&mut new, source, indices, map.attr(ctx));
        rw.update(op, &new)
    }
}
