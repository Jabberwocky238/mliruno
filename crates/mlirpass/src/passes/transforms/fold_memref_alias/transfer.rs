//! `vector.transfer_read` / `transfer_write` 的 base 折过别名 op（上游 `TransferOpOf{SubView,ExpandShape,CollapseShape}OpFolder`）。

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, ValueId, AttrTrait, Context};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::{memref, vector};

use crate::passes::affine_apply::Ofr;
use crate::passes::memref_view::{AliasFolder, Reassociation, SubViewParts};
use crate::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(TransferOfAlias::<vector::TransferReadOp>::new()).add(TransferOfAlias::<vector::TransferWriteOp>::new());
}

/// vector 传输 op（上游 `VectorTransferOpInterface` 用到的部分）
trait Transfer: Clone {
    fn base(&self) -> ValueId;
    fn indices(&self) -> &[ValueId];
    fn permutation_map(&self) -> Attr;
    fn in_bounds(&self) -> Attr;
    fn masked(&self) -> bool;
    fn vector_type(&self, rw: &Rewriter<'_, '_>) -> Ty;
    /// 换成 `base[indices]`、置换映射 `map` 的同一个 op
    fn moved(&self, base: ValueId, indices: Vec<ValueId>, map: Attr) -> Self;
}

impl Transfer for vector::TransferReadOp {
    fn base(&self) -> ValueId {
        self.base
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn permutation_map(&self) -> Attr {
        self.permutation_map
    }
    fn in_bounds(&self) -> Attr {
        self.in_bounds
    }
    fn masked(&self) -> bool {
        !self.mask.is_empty()
    }
    fn vector_type(&self, rw: &Rewriter<'_, '_>) -> Ty {
        self.vector.clone()
    }
    fn moved(&self, base: ValueId, indices: Vec<ValueId>, permutation_map: Attr) -> Self {
        Self { base, indices, permutation_map, ..self.clone() }
    }
}

impl Transfer for vector::TransferWriteOp {
    fn base(&self) -> ValueId {
        self.base
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn permutation_map(&self) -> Attr {
        self.permutation_map
    }
    fn in_bounds(&self) -> Attr {
        self.in_bounds
    }
    fn masked(&self) -> bool {
        !self.mask.is_empty()
    }
    fn vector_type(&self, rw: &Rewriter<'_, '_>) -> Ty {
        rw.ssa().value(self.value_to_store).ty().clone()
    }
    fn moved(&self, base: ValueId, indices: Vec<ValueId>, permutation_map: Attr) -> Self {
        Self { base, indices, permutation_map, ..self.clone() }
    }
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
        return m.shape().map(<[Dim]>::len);
    }
    Shaped::vector(t, ctx)?.shape.map(<[Dim]>::len)
}

struct TransferOfAlias<T>(core::marker::PhantomData<fn() -> T>);

impl<T> TransferOfAlias<T> {
    fn new() -> Self {
        Self(core::marker::PhantomData)
    }
}

impl<'a, T> Rule<'a> for TransferOfAlias<T>
where
    T: Transfer + mlircontext::Op + 'static,
{
    type Root = T;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(d) = rw.ssa().value(r.base()).defining_op() else { return false };
        let Some(perm) = AffineMap::of(r.permutation_map(), ctx) else { return false };
        if perm.has_out_of_bounds_dim(ctx, r.in_bounds()) {
            return false;
        }
        let Some(vec_rank) = rank_of(ctx, r.vector_type(rw)) else { return false };
        let ty_of = |rw: &Rewriter<'_, 'a>, v: ValueId| {
            rw.ssa().value(v).ty().clone()
        };
        let def = rw.ssa().op(d);
        let (source, indices, map) = if let Some(x) = def.get::<memref::SubViewOp>() {
            let Some(p) = SubViewParts::of(rw.ssa(), &x) else { return false };
            if vec_rank > p.strides.len() || !p.strides[p.strides.len() - vec_rank..].iter().all(|s| *s == Ofr::C(1)) {
                return false;
            }
            let map = expand_dims(&perm, p.offsets.len(), &p.dropped_dims());
            let mut f = AliasFolder::new(rw, op);
            let Some(idx) = f.through_subview(ctx, &x, r.indices()) else { return false };
            (x.source, idx, map)
        } else if let Some(x) = def.get::<memref::ExpandShapeOp>() {
            let Some(src_rank) = rank_of(ctx, ty_of(rw, x.src)) else { return false };
            let Some(g) = Reassociation::parse(ctx, x.reassociation) else { return false };
            if src_rank < vec_rank {
                return false;
            }
            let mut results = Vec::with_capacity(perm.results.len());
            for e in &perm.results {
                let AffineExpr::Dim(dim) = e else { return false };
                let Some(s) = g.groups().iter().position(|grp| grp.last() == Some(&(dim as usize))) else { return false };
                results.push(AffineExpr::Dim(s as u32));
            }
            let map = AffineMap { dims: src_rank as u32, syms: 0, results };
            let mut f = AliasFolder::new(rw, op);
            let Some(idx) = f.through_expand(ctx, &x, r.indices(), !r.masked()) else { return false };
            (x.src, idx, map)
        } else if let Some(x) = def.get::<memref::CollapseShapeOp>() {
            let Some(base_rank) = rank_of(ctx, ty_of(rw, r.base())) else { return false };
            if perm != minor_identity(base_rank, vec_rank) {
                return false;
            }
            let Some(src_rank) = rank_of(ctx, ty_of(rw, x.src)) else { return false };
            let Some(g) = Reassociation::parse(ctx, x.reassociation) else { return false };
            let gs = g.groups();
            if src_rank < vec_rank || vec_rank > gs.len() || !gs[gs.len() - vec_rank..].iter().all(|x| x.len() == 1) {
                return false;
            }
            let mut f = AliasFolder::new(rw, op);
            let Some(idx) = f.through_collapse(ctx, &x, r.indices(), !r.masked()) else { return false };
            (x.src, idx, minor_identity(src_rank, vec_rank))
        } else {
            return false;
        };
        let new = r.moved(source, indices, map.attr(ctx));
        rw.update(op, &new)
    }
}
