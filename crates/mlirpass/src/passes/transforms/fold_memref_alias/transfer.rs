//! `vector.transfer_read` / `transfer_write` 的 base 折过别名 op（上游 `TransferOpOf{SubView,ExpandShape,CollapseShape}OpFolder`）。

use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, Dim, MemRefType, OpId, ShapedType, Type, ValueId, VectorType};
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
    fn permutation_map(&self) -> &Attribute<'static>;
    fn in_bounds(&self) -> &Attribute<'static>;
    fn masked(&self) -> bool;
    fn vector_type(&self, rw: &Rewriter<'_, '_>) -> Type<'static>;
    /// 换成 `base[indices]`、置换映射 `map` 的同一个 op
    fn moved(&self, base: ValueId, indices: Vec<ValueId>, map: Attribute<'static>) -> Self;
}

impl Transfer for vector::TransferReadOp {
    fn base(&self) -> ValueId {
        self.base
    }
    fn indices(&self) -> &[ValueId] {
        &self.indices
    }
    fn permutation_map(&self) -> &Attribute<'static> {
        &self.permutation_map
    }
    fn in_bounds(&self) -> &Attribute<'static> {
        &self.in_bounds
    }
    fn masked(&self) -> bool {
        !self.mask.is_empty()
    }
    fn vector_type(&self, _: &Rewriter<'_, '_>) -> Type<'static> {
        self.vector.clone()
    }
    fn moved(&self, base: ValueId, indices: Vec<ValueId>, permutation_map: Attribute<'static>) -> Self {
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
    fn permutation_map(&self) -> &Attribute<'static> {
        &self.permutation_map
    }
    fn in_bounds(&self) -> &Attribute<'static> {
        &self.in_bounds
    }
    fn masked(&self) -> bool {
        !self.mask.is_empty()
    }
    fn vector_type(&self, rw: &Rewriter<'_, '_>) -> Type<'static> {
        use mlircontext::IntoStatic;
        rw.ssa().value(self.value_to_store).ty().clone().into_static()
    }
    fn moved(&self, base: ValueId, indices: Vec<ValueId>, permutation_map: Attribute<'static>) -> Self {
        Self { base, indices, permutation_map, ..self.clone() }
    }
}

/// `in_bounds` 各项（广播的维总在界内）有越界的（上游 `hasOutOfBoundsDim`）
fn out_of_bounds(map: &AffineMap, in_bounds: &Attribute<'_>) -> bool {
    let b: Vec<bool> = match in_bounds {
        Attribute::Array(xs) => xs.iter().map(|x| matches!(x, Attribute::Bool(true))).collect(),
        _ => Vec::new(),
    };
    map.results.iter().enumerate().any(|(i, e)| !matches!(e, AffineExpr::Const(_)) && !b.get(i).copied().unwrap_or(false))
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

fn rank_of(t: &Type<'_>) -> Option<usize> {
    if let Ok(m) = MemRefType::try_from(t) {
        return m.shape().map(<[Dim]>::len);
    }
    VectorType::try_from(t).ok()?.shape().map(<[Dim]>::len)
}

struct TransferOfAlias<T>(core::marker::PhantomData<fn() -> T>);

impl<T> TransferOfAlias<T> {
    fn new() -> Self {
        Self(core::marker::PhantomData)
    }
}

impl<'a, T> Rule<'a> for TransferOfAlias<T>
where
    T: Transfer + mlircontext::Op<'a> + 'static,
{
    type Root = T;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(d) = rw.ssa().value(r.base()).defining_op() else { return false };
        let Ok(perm) = AffineMap::try_from(r.permutation_map()) else { return false };
        if out_of_bounds(&perm, r.in_bounds()) {
            return false;
        }
        let Some(vec_rank) = rank_of(&r.vector_type(rw)) else { return false };
        let ty_of = |rw: &Rewriter<'_, 'a>, v: ValueId| {
            use mlircontext::IntoStatic;
            rw.ssa().value(v).ty().clone().into_static()
        };
        let def = rw.ssa().op(d);
        let (source, indices, map) = if let Some(x) = def.get::<memref::SubViewOp>() {
            let Some(p) = SubViewParts::of(&x) else { return false };
            if vec_rank > p.strides.len() || !p.strides[p.strides.len() - vec_rank..].iter().all(|s| *s == Ofr::C(1)) {
                return false;
            }
            let map = expand_dims(&perm, p.offsets.len(), &p.dropped_dims());
            let mut f = AliasFolder::new(rw, op);
            let Some(idx) = f.through_subview(&x, r.indices()) else { return false };
            (x.source, idx, map)
        } else if let Some(x) = def.get::<memref::ExpandShapeOp>() {
            let Some(src_rank) = rank_of(&ty_of(rw, x.src)) else { return false };
            let Some(g) = Reassociation::parse(&x.reassociation) else { return false };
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
            let Some(idx) = f.through_expand(&x, r.indices(), !r.masked()) else { return false };
            (x.src, idx, map)
        } else if let Some(x) = def.get::<memref::CollapseShapeOp>() {
            let Some(base_rank) = rank_of(&ty_of(rw, r.base())) else { return false };
            if perm != minor_identity(base_rank, vec_rank) {
                return false;
            }
            let Some(src_rank) = rank_of(&ty_of(rw, x.src)) else { return false };
            let Some(g) = Reassociation::parse(&x.reassociation) else { return false };
            let gs = g.groups();
            if src_rank < vec_rank || vec_rank > gs.len() || !gs[gs.len() - vec_rank..].iter().all(|x| x.len() == 1) {
                return false;
            }
            let mut f = AliasFolder::new(rw, op);
            let Some(idx) = f.through_collapse(&x, r.indices(), !r.masked()) else { return false };
            (x.src, idx, minor_identity(src_rank, vec_rank))
        } else {
            return false;
        };
        let new = r.moved(source, indices, Attribute::from(&map));
        rw.update(op, &new)
    }
}
