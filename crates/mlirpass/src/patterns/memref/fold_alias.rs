use crate::patterns::slice::ofr_mixed;
use mlirformat::interfaces::types::Ofr;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::memref;

use mlirformat::{gpu, nvgpu, vector, AffineExpr, AffineMap, Attribute, Dim, Type};

use crate::{MemrefLayout, OpId, Rewriter, ValueId};
use mlirformat::affine;

pub struct FoldAlias;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Access {
    Scalar,
    Vector { rank_zero: bool },
    Row,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Alias {
    SubView,
    Expand,
    Collapse,
}

impl Alias {
    fn of(b: &crate::Body<'_>, op: OpId) -> Option<Self> {
        if b[op].is::<memref::SubViewOp>() {
            Some(Self::SubView)
        } else if b[op].is::<memref::ExpandShapeOp>() {
            Some(Self::Expand)
        } else if b[op].is::<memref::CollapseShapeOp>() {
            Some(Self::Collapse)
        } else {
            None
        }
    }
}

#[crate::patterns]
impl FoldAlias {
    #[rewrite(memref::LoadOp)]
    fn access_memref_load<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: memref::LoadOp<'a>) -> bool {
        Self::access(rw, op, 0, Access::Scalar)
    }

    #[rewrite(memref::PrefetchOp)]
    fn access_memref_prefetch<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: memref::PrefetchOp<'a>) -> bool {
        Self::access(rw, op, 0, Access::Scalar)
    }

    #[rewrite(memref::GenericAtomicRMWOp)]
    fn access_memref_generic_atomic_rmw<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: memref::GenericAtomicRMWOp<'a>) -> bool {
        Self::access(rw, op, 0, Access::Scalar)
    }

    #[rewrite(memref::StoreOp)]
    fn access_memref_store<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: memref::StoreOp<'a>) -> bool {
        Self::access(rw, op, 1, Access::Scalar)
    }

    #[rewrite(memref::AtomicRMWOp)]
    fn access_memref_atomic_rmw<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: memref::AtomicRMWOp<'a>) -> bool {
        Self::access(rw, op, 1, Access::Scalar)
    }

    #[rewrite(vector::LoadOp)]
    fn access_vector_load<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: vector::LoadOp<'a>) -> bool {
        Self::access(rw, op, 0, Access::Vector { rank_zero: true })
    }

    #[rewrite(vector::StoreOp)]
    fn access_vector_store<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: vector::StoreOp<'a>) -> bool {
        Self::access(rw, op, 1, Access::Vector { rank_zero: true })
    }

    #[rewrite(vector::MaskedLoadOp)]
    fn access_vector_masked_load<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: vector::MaskedLoadOp<'a>) -> bool {
        Self::access(rw, op, 0, Access::Vector { rank_zero: false })
    }

    #[rewrite(vector::MaskedStoreOp)]
    fn access_vector_masked_store<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: vector::MaskedStoreOp<'a>) -> bool {
        Self::access(rw, op, 0, Access::Vector { rank_zero: false })
    }

    #[rewrite(vector::ExpandLoadOp)]
    fn access_vector_expand_load<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: vector::ExpandLoadOp<'a>) -> bool {
        Self::access(rw, op, 0, Access::Vector { rank_zero: false })
    }

    #[rewrite(vector::CompressStoreOp)]
    fn access_vector_compress_store<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: vector::CompressStoreOp<'a>) -> bool {
        Self::access(rw, op, 0, Access::Vector { rank_zero: false })
    }

    #[rewrite(gpu::SubgroupMmaLoadMatrixOp)]
    fn access_mma_load_matrix<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: gpu::SubgroupMmaLoadMatrixOp<'a>) -> bool {
        Self::access(rw, op, 0, Access::Row)
    }

    #[rewrite(nvgpu::LdMatrixOp)]
    fn access_ldmatrix<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: nvgpu::LdMatrixOp<'a>) -> bool {
        Self::access(rw, op, 0, Access::Row)
    }

    #[rewrite(gpu::SubgroupMmaStoreMatrixOp)]
    fn access_mma_store_matrix<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: gpu::SubgroupMmaStoreMatrixOp<'a>) -> bool {
        Self::access(rw, op, 1, Access::Row)
    }

    #[rewrite(memref::DmaStartOp, name = "IndexedMemCopyOpOfAlias")]
    fn dma_start_of_alias<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: memref::DmaStartOp<'a>) -> bool {
        Self::mem_copy(rw, op, true)
    }

    #[rewrite(nvgpu::DeviceAsyncCopyOp, name = "DeviceAsyncCopyOfAlias")]
    fn device_async_copy_of_alias<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: nvgpu::DeviceAsyncCopyOp<'a>) -> bool {
        Self::mem_copy(rw, op, false)
    }

    #[rewrite(vector::TransferReadOp, name = "TransferReadOfAlias")]
    fn transfer_read_of_alias<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, r: vector::TransferReadOp<'a>) -> bool {
        Self::transfer(rw, op, true, &r.permutation_map, &r.in_bounds, !r.mask.is_empty())
    }

    #[rewrite(vector::TransferWriteOp, name = "TransferWriteOfAlias")]
    fn transfer_write_of_alias<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, w: vector::TransferWriteOp<'a>) -> bool {
        Self::transfer(rw, op, false, &w.permutation_map, &w.in_bounds, !w.mask.is_empty())
    }

    #[rewrite(memref::SubViewOp)]
    fn subview_of_subview<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: memref::SubViewOp<'a>) -> bool {
        let Some(inner) = rw.body.def_of::<memref::SubViewOp>(rw.body[op].operands()[0]) else { return false };
        let [offsets, sizes, strides] = rw.body.slice_lists(op);
        let [p_offsets, p_sizes, p_strides] = rw.body.slice_lists(inner);
        let dropped = Self::dropped(rw, inner);
        rw.set_before(op);
        let (madd, mul) = (Self::map(AffineExpr::Sym(0).mul(AffineExpr::Sym(1)).add(AffineExpr::Sym(2))), Self::map(AffineExpr::Sym(0).mul(AffineExpr::Sym(1))));
        let (mut o, mut s, mut t) = (Vec::new(), Vec::new(), Vec::new());
        let mut consumer = 0;
        for i in 0..p_offsets.len() {
            if dropped[i] {
                o.push(p_offsets[i]);
                s.push(p_sizes[i]);
                t.push(p_strides[i]);
                continue;
            }
            o.push(rw.composed_folded_apply(madd.clone(), &[offsets[consumer], p_strides[i], p_offsets[i]]));
            s.push(sizes[consumer]);
            t.push(rw.composed_folded_apply(mul.clone(), &[strides[consumer], p_strides[i]]));
            consumer += 1;
        }
        let src = rw.body[inner].operands()[0];
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        rw.replace_by(op, crate::patterns::slice::subview(&rw.body, src, &[o, s, t], ty));
        true
    }
}

impl FoldAlias {
    fn map(e: AffineExpr) -> AffineMap {
        AffineMap { dims: 0, syms: 3, results: vec![e] }
    }

    fn access_vector<'a>(rw: &Rewriter<'_, 'a>, op: OpId) -> Option<Type<'a>> {
        let b = &*rw.body;
        let v = match b[op].results.first() {
            Some(r) => *r,
            None if b[op].is::<vector::StoreOp>() => b[op].operands()[0],
            None => *b[op].operands().last()?,
        };
        Some(b[v].ty.clone())
    }

    fn leading_units(t: &Type<'_>) -> usize {
        t.shape().map_or(0, |d| d.iter().take_while(|x| matches!(x, Dim::Static(1))).count())
    }

    fn accessed_rank(rw: &Rewriter<'_, '_>, op: OpId, kind: Access) -> Option<usize> {
        Some(match kind {
            Access::Scalar => 0,
            Access::Row => 1,
            Access::Vector { rank_zero } => {
                let t = Self::access_vector(rw, op)?;
                let rank = t.shape()?.len();
                let mut lead = Self::leading_units(&t);
                if !rank_zero && lead == rank {
                    lead -= 1;
                }
                rank - lead
            }
        })
    }

    fn trailing_unit_strides(rw: &Rewriter<'_, '_>, subview: OpId, n: usize) -> bool {
        let strides = rw.body.dense_i64(subview, "static_strides");
        n <= strides.len() && strides[strides.len() - n..].iter().all(|s| *s == 1)
    }

    fn trivial_suffix(rw: &Rewriter<'_, '_>, reshape: OpId, n: usize) -> bool {
        let groups = rw.body.reassociation(reshape);
        n <= groups.len() && groups[groups.len() - n..].iter().all(|g| g.len() == 1)
    }

    fn src_rank(rw: &Rewriter<'_, '_>, alias: OpId) -> usize {
        rw.body[rw.body[alias].operands()[0]].ty.dims().unwrap_or_default().len()
    }

    fn resolve_through(rw: &mut Rewriter<'_, '_>, alias: OpId, kind: Alias, indices: &[ValueId], inbounds: bool) -> Vec<ValueId> {
        match kind {
            Alias::SubView => {
                let [offsets, _, strides] = rw.body.slice_lists(alias);
                let dropped = Self::dropped(rw, alias);
                let indices: Vec<Ofr> = indices.iter().map(|v| Ofr::V(*v)).collect();
                Self::resolve(rw, &offsets, &strides, &dropped, &indices)
            }
            Alias::Expand => Self::resolve_expand(rw, alias, indices, inbounds),
            Alias::Collapse => Self::resolve_collapse(rw, alias, indices, inbounds),
        }
    }

    /// Folds the alias (a subview or reshape) feeding the memref operand `at` of the access `op`
    fn access(rw: &mut Rewriter<'_, '_>, op: OpId, at: usize, kind: Access) -> bool {
        let base = rw.body[op].operands()[at];
        let Some(alias) = rw.body.def_op(base) else { return false };
        let Some(how) = Alias::of(rw.body, alias) else { return false };
        let Some(rank) = rw.body[base].ty.dims().map(|d| d.len()) else { return false };
        let Some(accessed) = Self::accessed_rank(rw, op, kind) else { return false };
        let src_rank = Self::src_rank(rw, alias);
        match how {
            Alias::SubView => {
                if !Self::trailing_unit_strides(rw, alias, accessed) {
                    return false;
                }
                let dropped = Self::dropped(rw, alias);
                if accessed > 0 && (src_rank + 1 - accessed..src_rank).any(|d| dropped[d]) {
                    return false;
                }
            }
            Alias::Expand | Alias::Collapse => {
                if src_rank < accessed || !Self::trivial_suffix(rw, alias, accessed.saturating_sub(1)) {
                    return false;
                }
            }
        }
        let indices = rw.body[op].operands()[at + 1..at + 1 + rank].to_vec();
        rw.set_before(op);
        let inbounds = kind != (Access::Vector { rank_zero: true }) && kind != (Access::Vector { rank_zero: false });
        let resolved = Self::resolve_through(rw, alias, how, &indices, inbounds);
        let src = rw.body[alias].operands()[0];
        Self::update_access(rw, op, at, rank, kind, src, &resolved);
        true
    }

    fn update_access(rw: &mut Rewriter<'_, '_>, op: OpId, at: usize, rank: usize, kind: Access, src: ValueId, indices: &[ValueId]) {
        let mut operands = rw.body[op].operands()[..at].to_vec();
        operands.push(src);
        operands.extend(indices);
        operands.extend(&rw.body[op].operands()[at + 1 + rank..]);
        let vt = match kind {
            Access::Vector { .. } => Self::access_vector(rw, op),
            _ => None,
        };
        let drop = vt.as_ref().and_then(|t| t.shape()?.len().checked_sub(indices.len())).filter(|n| *n > 0);
        let (Some(vt), Some(n)) = (vt, drop) else {
            rw.modify(op, |b| b.set_operands(op, operands));
            return;
        };
        let Type::Shaped(vs) = &vt else { return };
        fn lower<'a>(t: &Type<'a>, vs: &mlirformat::Shaped<'_>, n: usize) -> Option<Type<'a>> {
            let Type::Shaped(s) = t else { return None };
            (s.kind == vs.kind && s.shape == vs.shape).then(|| Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { shape: s.shape.as_ref().map(|d| d[n..].to_vec()), ..*s.clone() })))
        }
        let mut cast: Vec<(ValueId, ValueId)> = Vec::new();
        for i in 0..operands.len() {
            let v = operands[i];
            if let Some(&(_, c)) = cast.iter().find(|(from, _)| *from == v) {
                operands[i] = c;
                continue;
            }
            let Some(t) = lower(&rw.body[v].ty, vs, n) else { continue };
            let c = rw.put(vector::ShapeCastOp { source: v, source_ty: rw.body[v].ty.clone(), result: t, ..Default::default() });
            cast.push((v, c));
            operands[i] = c;
        }
        match rw.body[op].results.first().copied() {
            Some(r) => {
                let Some(low) = lower(&rw.body[r].ty, vs, n) else { return };
                let new = rw.remake(op, &operands, &[low]);
                let nr = rw.body[new].results[0];
                let back = rw.put(vector::ShapeCastOp { source: nr, source_ty: rw.body[nr].ty.clone(), result: vt.clone(), ..Default::default() });
                rw.replace_op(op, &[back]);
            }
            None => rw.modify(op, |b| b.set_operands(op, operands)),
        }
    }

    /// Folds aliases feeding a `memref.dma_start` (`dma`) or `nvgpu.device_async_copy`
    fn mem_copy(rw: &mut Rewriter<'_, '_>, op: OpId, dma: bool) -> bool {
        let b = &*rw.body;
        let ops = b[op].operands().to_vec();
        let rank = |v: ValueId| b[v].ty.dims().map_or(0, |d| d.len());
        let (src_at, dst_at) = if dma { (0, 1 + rank(ops[0])) } else { (1 + rank(ops[0]), 0) };
        let (src, dst) = (ops[src_at], ops[dst_at]);
        let alias = |v: ValueId| b.def_op(v).and_then(|a| Some((a, Alias::of(b, a)?)));
        let (sa, da) = (alias(src), alias(dst));
        if sa.is_none() && da.is_none() {
            return false;
        }
        let (src_idx, dst_idx) = (ops[src_at + 1..src_at + 1 + rank(src)].to_vec(), ops[dst_at + 1..dst_at + 1 + rank(dst)].to_vec());
        rw.set_before(op);
        let fold = |rw: &mut Rewriter<'_, '_>, a: Option<(OpId, Alias)>, base: ValueId, idx: Vec<ValueId>| match a {
            Some((a, how)) => (rw.body[a].operands()[0], Self::resolve_through(rw, a, how, &idx, true)),
            None => (base, idx),
        };
        let (nsrc, nsrc_idx) = fold(rw, sa, src, src_idx.clone());
        let (ndst, ndst_idx) = fold(rw, da, dst, dst_idx.clone());
        let (first, second) = if src_at < dst_at { ((nsrc, &nsrc_idx, src_idx.len()), (ndst, &ndst_idx, dst_idx.len())) } else { ((ndst, &ndst_idx, dst_idx.len()), (nsrc, &nsrc_idx, src_idx.len())) };
        let mut operands = vec![first.0];
        operands.extend(first.1);
        operands.push(second.0);
        operands.extend(second.1);
        operands.extend(&ops[2 + first.2 + second.2..]);
        let (src_ty, dst_ty) = (rw.body[nsrc].ty.clone(), rw.body[ndst].ty.clone());
        if !rw.update::<nvgpu::DeviceAsyncCopyOp>(op, |c| {
            (c.src, c.src_indices, c.src_ty) = (nsrc, nsrc_idx.clone(), src_ty);
            (c.dst, c.dst_indices, c.dst_ty) = (ndst, ndst_idx.clone(), dst_ty);
        }) {
            rw.modify(op, |b| b.set_operands(op, operands));
        }
        true
    }

    fn out_of_bounds(in_bounds: &Attribute<'_>) -> bool {
        match in_bounds {
            Attribute::Array(a) => a.iter().any(|x| !matches!(x, Attribute::Bool(true))),
            _ => true,
        }
    }

    /// Folds the alias feeding a `vector.transfer_read` (`read`) or `vector.transfer_write`
    fn transfer(rw: &mut Rewriter<'_, '_>, op: OpId, read: bool, permutation_map: &Attribute<'_>, in_bounds: &Attribute<'_>, masked: bool) -> bool {
        let b = &*rw.body;
        let at = usize::from(!read);
        let base = b[op].operands()[at];
        let Some(alias) = b.def_op(base) else { return false };
        let Some(how) = Alias::of(b, alias) else { return false };
        let Ok(perm) = AffineMap::try_from(permutation_map) else { return false };
        let vt = if read { b[b[op].results[0]].ty.clone() } else { b[b[op].operands()[0]].ty.clone() };
        let vrank = vt.shape().map_or(0, |d| d.len());
        let rank = b[base].ty.dims().map_or(0, |d| d.len());
        let src_rank = Self::src_rank(rw, alias);
        if Self::out_of_bounds(in_bounds) {
            return false;
        }
        let new_perm = match how {
            Alias::SubView => {
                if !Self::trailing_unit_strides(rw, alias, vrank) {
                    return false;
                }
                let dropped = Self::dropped(rw, alias);
                let kept: Vec<AffineExpr> = (0..dropped.len() as u32).filter(|d| !dropped[*d as usize]).map(AffineExpr::Dim).collect();
                perm.compose(&AffineMap { dims: dropped.len() as u32, syms: 0, results: kept })
            }
            Alias::Expand => {
                if src_rank < vrank {
                    return false;
                }
                let groups = rw.body.reassociation(alias);
                let mut results = Vec::new();
                for e in &perm.results {
                    let AffineExpr::Dim(d) = e else { return false };
                    let Some(g) = groups.iter().position(|g| g.last() == Some(&i64::from(*d))) else { return false };
                    results.push(AffineExpr::Dim(g as u32));
                }
                AffineMap { dims: src_rank as u32, syms: 0, results }
            }
            Alias::Collapse => {
                let minor = perm.syms == 0 && perm.results.len() <= perm.dims as usize && perm.results.iter().enumerate().all(|(i, e)| *e == AffineExpr::Dim(perm.dims - perm.results.len() as u32 + i as u32));
                if !minor || src_rank < vrank || !Self::trivial_suffix(rw, alias, vrank) {
                    return false;
                }
                let r = src_rank as u32;
                AffineMap { dims: r, syms: 0, results: (r - vrank as u32..r).map(AffineExpr::Dim).collect() }
            }
        };
        let indices = rw.body[op].operands()[at + 1..at + 1 + rank].to_vec();
        rw.set_before(op);
        let resolved = Self::resolve_through(rw, alias, how, &indices, !masked);
        let src = rw.body[alias].operands()[0];
        let src_ty = rw.body[src].ty.clone();
        let perm = Attribute::from(&new_perm);
        if read {
            rw.update::<vector::TransferReadOp>(op, |r| {
                (r.base, r.base_ty, r.indices, r.permutation_map) = (src, src_ty, resolved, perm);
            })
        } else {
            rw.update::<vector::TransferWriteOp>(op, |w| {
                (w.base, w.base_ty, w.indices, w.permutation_map) = (src, src_ty, resolved, perm);
            })
        }
    }

    fn dropped(rw: &Rewriter<'_, '_>, subview: OpId) -> Vec<bool> {
        let b = &*rw.body;
        let (src, res) = (&b[b[subview].operands()[0]].ty, &b[b[subview].results[0]].ty);
        let (rank, reduced) = (src.dims().unwrap_or_default().len(), res.dims().unwrap_or_default().len());
        let sizes: Vec<i64> = b.slice_lists(subview)[1].iter().map(|s| b.ofr_int(*s).unwrap_or(Dim::DYNAMIC)).collect();
        let unused: Vec<bool> = sizes.iter().map(|s| *s == 1).collect();
        if rank <= reduced {
            return vec![false; rank];
        }
        if unused.iter().filter(|u| **u).count() + reduced == rank {
            return unused;
        }
        let strides = |t: &Type<'_>| match t {
            Type::Shaped(s) => s.strides_and_offset().map(|(st, _)| st),
            _ => None,
        };
        let (Some(original), Some(candidate)) = (strides(src), strides(res)) else { return unused };
        let static_outer = |s: &[i64]| s.len() > 1 && s[..s.len() - 1].iter().any(|x| *x != Dim::DYNAMIC);
        if static_outer(&original) || static_outer(&candidate) {
            if let Some(by_strides) = Self::dropped_by_strides(&original, &candidate, unused.clone(), reduced) {
                return by_strides;
            }
        }
        let mut used = vec![false; rank];
        let mut start = 0;
        for r in res.dims().unwrap_or_default() {
            let Some(j) = (start..rank).find(|j| sizes[*j] == r) else { return unused };
            used[j] = true;
            start = j + 1;
        }
        used.into_iter().map(|u| !u).collect()
    }

    fn dropped_by_strides(original: &[i64], candidate: &[i64], mut unused: Vec<bool>, reduced: usize) -> Option<Vec<bool>> {
        let count = |v: &[i64], x: i64| v.iter().filter(|y| **y == x).count();
        let mut unaccounted: alloc::collections::BTreeMap<i64, usize> = original.iter().map(|s| (*s, count(original, *s))).collect();
        for (d, u) in unused.iter_mut().enumerate() {
            if !*u {
                continue;
            }
            let stride = original[d];
            let (left, want) = (unaccounted.get(&stride).copied().unwrap_or(0), count(candidate, stride));
            match left.cmp(&want) {
                core::cmp::Ordering::Greater => {
                    unaccounted.insert(stride, left - 1);
                }
                core::cmp::Ordering::Equal => *u = false,
                core::cmp::Ordering::Less => return None,
            }
        }
        (unused.iter().filter(|u| **u).count() + reduced == original.len()).then_some(unused)
    }

    fn resolve(rw: &mut Rewriter<'_, '_>, offsets: &[Ofr], strides: &[Ofr], dropped: &[bool], indices: &[Ofr]) -> Vec<ValueId> {
        let mut consumer = indices.iter();
        let map = Self::map(AffineExpr::Sym(0).add(AffineExpr::Sym(1).mul(AffineExpr::Sym(2))));
        offsets
            .iter()
            .zip(strides)
            .zip(dropped)
            .map(|((o, s), d)| {
                let i = if *d { Ofr::C(0) } else { *consumer.next().expect("an index") };
                let r = rw.composed_folded_apply(map.clone(), &[*o, i, *s]);
                rw.value_of(r)
            })
            .collect()
    }

    fn resolve_expand(rw: &mut Rewriter<'_, '_>, ex: OpId, indices: &[ValueId], inbounds: bool) -> Vec<ValueId> {
        let shape = ofr_mixed(&rw.body.dense_i64(ex, "static_output_shape"), &rw.body[ex].operands()[1..]);
        let mut sources = Vec::new();
        for g in &rw.body.reassociation(ex) {
            if let [d] = g.as_slice() {
                sources.push(indices[*d as usize]);
                continue;
            }
            let basis: Vec<Ofr> = g.iter().map(|d| shape[*d as usize]).collect();
            let multi: Vec<ValueId> = g.iter().map(|d| indices[*d as usize]).collect();
            let dynamic: Vec<ValueId> = basis.iter().filter_map(|o| if let Ofr::V(v) = o { Some(*v) } else { None }).collect();
            let statics: Vec<i64> = basis.iter().map(|o| if let Ofr::C(c) = o { *c } else { Dim::DYNAMIC }).collect();
            sources.push(rw.put(mlirformat::affine::AffineLinearizeIndexOp { multi_index: multi, dynamic_basis: dynamic, static_basis: Attribute::dense_i64(&statics), disjoint: inbounds, dynamic_basis_ty: Type::Index, linear_index: Type::Index, ..Default::default() }));
        }
        sources
    }

    fn resolve_collapse(rw: &mut Rewriter<'_, '_>, co: OpId, indices: &[ValueId], inbounds: bool) -> Vec<ValueId> {
        let src = rw.body[co].operands()[0];
        let groups = rw.body.reassociation(co);
        let meta = rw.extract_metadata(src);
        let dims = rw.body[src].ty.dims().unwrap_or_default();
        let sizes: Vec<Ofr> = dims.iter().enumerate().map(|(i, d)| if *d == Dim::DYNAMIC { Ofr::V(rw.body[meta].results[2 + i]) } else { Ofr::C(*d) }).collect();
        let mut sources = Vec::new();
        for (index, g) in indices.iter().zip(&groups) {
            if g.len() == 1 {
                sources.push(*index);
                continue;
            }
            let trimmed = &g[usize::from(!inbounds)..];
            let basis: Vec<Ofr> = trimmed.iter().map(|d| sizes[*d as usize]).collect();
            let mut operands = vec![*index];
            operands.extend(basis.iter().filter_map(|o| if let Ofr::V(v) = o { Some(*v) } else { None }));
            let statics: Vec<i64> = basis.iter().map(|o| if let Ofr::C(c) = o { *c } else { Dim::DYNAMIC }).collect();
            let d = { let o_: &[ValueId] = &operands; rw.emit(affine::AffineDelinearizeIndexOp { linear_index: o_[0], dynamic_basis: o_[1..].to_vec(), static_basis: Attribute::dense_i64(&statics), linear_index_ty: rw.body[o_[0]].ty.clone(), dynamic_basis_ty: Type::Index, multi_index: (vec![Type::Index; g.len()]).to_vec(), ..Default::default() }) };
            sources.extend(rw.body[d].results.iter().copied());
        }
        if groups.is_empty() {
            let zero = rw.composed_folded_apply(AffineMap { dims: 0, syms: 0, results: vec![AffineExpr::Const(0)] }, &[]);
            for _ in 0..dims.len() {
                let v = rw.value_of(zero);
                sources.push(v);
            }
        }
        sources
    }
}
