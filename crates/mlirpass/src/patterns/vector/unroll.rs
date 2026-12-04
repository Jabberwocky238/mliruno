//! VectorUnroll.cpp: the patterns that unroll vector ops to the native shapes an option gives,
//! with the native shapes and traversal order of `transform.apply_patterns.gpu.unroll_vectors_subgroup_mma`
//! (GPUTransformOps.cpp)

use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{affine_ops, vector, AffineExpr, AffineMap, Attribute, Const, Scalar, Trait, Type};

use crate::{Body, OpId, Pattern, PatternSet, Rewriter, ValueId};

/// The native shapes ops unroll to, with the order their tiles are visited in
#[derive(Clone, Copy, Debug)]
pub enum VectorUnroll {
    /// `getSubgroupMmaNativeVectorSize` and `gpuMmaUnrollOrder`
    SubgroupMma { m: i64, n: i64, k: i64 },
}

impl VectorUnroll {
    /// The patterns of `populateVectorUnrollPatterns` that native shapes of these options reach
    pub fn patterns(self, set: &mut PatternSet) {
        set.add(Unroll { options: self, kind: Kind::TransferRead })
            .add(Unroll { options: self, kind: Kind::TransferWrite })
            .add(Unroll { options: self, kind: Kind::Contraction })
            .add(Unroll { options: self, kind: Kind::Elementwise });
    }

    /// `nativeShape`
    fn native(self, b: &Body<'_>, op: OpId) -> Option<Vec<i64>> {
        let VectorUnroll::SubgroupMma { m, n, k } = self;
        if let Some(c) = b[op].typed::<vector::ContractionOp>() {
            let rank = iterators(&c.iterator_types).len();
            if rank < 3 {
                return None;
            }
            let mut s = vec![1; rank - 3];
            s.extend([m, n, k]);
            return Some(s);
        }
        if let Some(w) = b[op].typed::<vector::TransferWriteOp>() {
            let rank = w.value_to_store_ty.dims()?.len();
            if rank < 2 {
                return None;
            }
            let mut s = vec![1; rank - 2];
            s.extend([m, n]);
            return Some(s);
        }
        if b[op].is::<vector::TransferReadOp>() {
            return slice_shape(b, op);
        }
        if elementwise(b, op) {
            let rank = b[b[op].results[0]].ty.dims().filter(|_| is_vector(&b[b[op].results[0]].ty))?.len();
            if rank < 2 {
                return None;
            }
            if b[b[op].results[0]].uses.is_empty() {
                let mut s = vec![1; rank - 2];
                s.extend([m, n]);
                return Some(s);
            }
            return slice_shape(b, op);
        }
        None
    }

    /// `traversalOrderCallback`
    fn order(self, b: &Body<'_>, op: OpId) -> Option<Vec<usize>> {
        let c = b[op].typed::<vector::ContractionOp>()?;
        let its = iterators(&c.iterator_types);
        let maps = contraction_maps(c)?;
        let lhs: Vec<u32> = maps.first()?.results.iter().filter_map(|e| if let AffineExpr::Dim(d) = e { Some(*d) } else { None }).collect();
        let mut order: Vec<usize> = (0..its.len()).filter(|i| its[*i]).collect();
        order.extend((0..its.len()).filter(|i| !its[*i] && lhs.contains(&(*i as u32))));
        order.extend((0..its.len()).filter(|i| !its[*i] && !lhs.contains(&(*i as u32))));
        Some(order)
    }

    /// `getTargetShape`: the native shape of `op` when it is not `op`'s own shape and divides it
    fn target(self, b: &Body<'_>, op: OpId) -> Option<Vec<i64>> {
        if !b.has(op, Trait::VectorUnrollOpInterface) {
            return None;
        }
        let shape = shape_for_unroll(b, op)?;
        let target = self.native(b, op)?;
        let ratio = shape_ratio(&shape, &target)?;
        if ratio.iter().all(|r| *r == 1) {
            return None;
        }
        Some(target)
    }

    /// `getUnrollOrder`
    fn loop_order(self, b: &Body<'_>, op: OpId, n: usize) -> Vec<usize> {
        self.order(b, op).unwrap_or_else(|| (0..n).collect())
    }
}

/// The shape of the `vector.extract_strided_slice` ops all users of `op`'s result are, when one
fn slice_shape(b: &Body<'_>, op: OpId) -> Option<Vec<i64>> {
    let mut shape: Option<Type<'_>> = None;
    for u in b[b[op].results[0]].uses.iter().map(|u| u.op) {
        let e = b[u].typed::<vector::ExtractStridedSliceOp>()?;
        if shape.as_ref().is_some_and(|s| *s != e.result) {
            return None;
        }
        shape = Some(e.result.clone());
    }
    shape?.dims()
}

fn is_vector(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == mlirformat::ShapedKind::Vector)
}

/// `hasElementwiseMappableTraits` with one result
fn elementwise(b: &Body<'_>, op: OpId) -> bool {
    b[op].results.len() == 1 && [Trait::Elementwise, Trait::Scalarizable, Trait::Vectorizable, Trait::Tensorizable].iter().all(|t| b.has(op, *t))
}

/// The indexing maps of a contraction
fn contraction_maps(c: &vector::ContractionOp<'_>) -> Option<Vec<AffineMap>> {
    match &c.indexing_maps {
        Attribute::Array(a) => a.iter().map(|m| AffineMap::try_from(m).ok()).collect(),
        _ => None,
    }
}

/// Which iterators of a contraction are reductions
fn iterators(a: &Attribute<'_>) -> Vec<bool> {
    match a {
        Attribute::Array(xs) => xs.iter().map(|x| alloc::format!("{x}").contains("reduction")).collect(),
        _ => Vec::new(),
    }
}

/// `getShapeForUnroll`
fn shape_for_unroll(b: &Body<'_>, op: OpId) -> Option<Vec<i64>> {
    if let Some(c) = b[op].typed::<vector::ContractionOp>() {
        let maps = contraction_maps(c)?;
        let n = maps.first()?.dims;
        let shapes = [c.lhs_ty.dims()?, c.rhs_ty.dims()?, c.acc_ty.dims().unwrap_or_default()];
        return (0..n)
            .map(|d| maps.iter().zip(&shapes).find_map(|(m, s)| m.results.iter().position(|e| *e == AffineExpr::Dim(d)).and_then(|p| s.get(p).copied())))
            .collect();
    }
    if let Some(r) = b[op].typed::<vector::TransferReadOp>() {
        return r.vector.dims();
    }
    if let Some(w) = b[op].typed::<vector::TransferWriteOp>() {
        return w.value_to_store_ty.dims();
    }
    let t = &b[*b[op].results.first()?].ty;
    if is_vector(t) { t.dims() } else { None }
}

/// `computeShapeRatio`
fn shape_ratio(shape: &[i64], sub: &[i64]) -> Option<Vec<i64>> {
    if shape.len() < sub.len() {
        return None;
    }
    let lead = shape.len() - sub.len();
    let mut r = shape[..lead].to_vec();
    for (s, t) in shape[lead..].iter().zip(sub) {
        if *t <= 0 || s % t != 0 {
            return None;
        }
        r.push(s / t);
    }
    Some(r)
}

/// `StaticTileOffsetRange`: the offsets of the tiles of `tile` (padded with leading ones) in
/// `shape`, the loops nested as `order` says
fn tile_offsets(shape: &[i64], tile: &[i64], order: &[usize]) -> Vec<Vec<i64>> {
    let mut tile_p = vec![1; shape.len().saturating_sub(tile.len())];
    tile_p.extend_from_slice(tile);
    let Some(ratio) = shape_ratio(shape, &tile_p) else { return Vec::new() };
    let permuted: Vec<i64> = order.iter().map(|d| ratio[*d]).collect();
    let mut strides = vec![1i64; permuted.len()];
    for i in (0..permuted.len().saturating_sub(1)).rev() {
        strides[i] = strides[i + 1] * permuted[i + 1];
    }
    let total: i64 = ratio.iter().product();
    let mut inverse = vec![0; order.len()];
    for (i, d) in order.iter().enumerate() {
        inverse[*d] = i;
    }
    (0..total)
        .map(|mut lin| {
            let coords: Vec<i64> = strides
                .iter()
                .map(|s| {
                    let c = lin / s;
                    lin %= s;
                    c
                })
                .collect();
            (0..shape.len()).map(|d| coords[inverse[d]] * tile_p[d]).collect()
        })
        .collect()
}

/// `applyPermutationMap`
fn permute(m: &AffineMap, values: &[i64]) -> Vec<i64> {
    m.results.iter().map(|e| if let AffineExpr::Dim(d) = e { values[*d as usize] } else { 0 }).collect()
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    TransferRead,
    TransferWrite,
    Contraction,
    Elementwise,
}

struct Unroll {
    options: VectorUnroll,
    kind: Kind,
}

impl Pattern for Unroll {
    fn name(&self) -> &str {
        match self.kind {
            Kind::TransferRead => "UnrollTransferReadPattern",
            Kind::TransferWrite => "UnrollTransferWritePattern",
            Kind::Contraction => "UnrollContractionPattern",
            Kind::Elementwise => "UnrollElementwisePattern",
        }
    }

    fn root(&self) -> Option<core::any::TypeId> {
        match self.kind {
            Kind::TransferRead => Some(crate::op_key!(vector::TransferReadOp)),
            Kind::TransferWrite => Some(crate::op_key!(vector::TransferWriteOp)),
            Kind::Contraction => Some(crate::op_key!(vector::ContractionOp)),
            Kind::Elementwise => None,
        }
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        match self.kind {
            Kind::TransferRead => self.read(rw, op),
            Kind::TransferWrite => self.write(rw, op),
            Kind::Contraction => self.contraction(rw, op),
            Kind::Elementwise => self.elementwise(rw, op),
        }
    }
}

impl Unroll {
    fn zero<'a>(rw: &mut Rewriter<'_, 'a>, ty: &Type<'a>) -> Option<ValueId> {
        let z = Scalar::zero(ty.element_type())?;
        Some(rw.put(mlirformat::arith::Constant { value: Const::splat(z, ty.clone()).into(), result: ty.clone(), ..Default::default() }))
    }

    fn extract<'a>(rw: &mut Rewriter<'_, 'a>, v: ValueId, offsets: &[i64], sizes: &[i64]) -> ValueId {
        let st = rw.body[v].ty.clone();
        let rt = Type::vector(sizes, &[], st.element_type().clone());
        rw.emit_or_fold(vector::ExtractStridedSliceOp { source: v, offsets: Attribute::int_array(offsets), sizes: Attribute::int_array(sizes), strides: Attribute::int_array(&vec![1; offsets.len()]), source_ty: st, result: rt, ..Default::default() })[0]
    }

    fn insert<'a>(rw: &mut Rewriter<'_, 'a>, v: ValueId, dest: ValueId, offsets: &[i64]) -> ValueId {
        let (vt, dt) = (rw.body[v].ty.clone(), rw.body[dest].ty.clone());
        let rank = vt.dims().map_or(0, |d| d.len());
        rw.emit_or_fold(vector::InsertStridedSliceOp { value_to_store: v, dest, offsets: Attribute::int_array(offsets), strides: Attribute::int_array(&vec![1; rank]), value_to_store_ty: vt, result: dt, ..Default::default() })[0]
    }

    /// `sliceTransferIndices`
    fn slice_indices(rw: &mut Rewriter<'_, '_>, offsets: &[i64], indices: &[ValueId], map: &AffineMap) -> Vec<ValueId> {
        let mut out = indices.to_vec();
        for (i, e) in map.results.iter().enumerate() {
            let off = offsets[i];
            let AffineExpr::Dim(pos) = e else { continue };
            if off == 0 {
                continue;
            }
            let m = AffineMap { dims: 1, syms: 0, results: vec![AffineExpr::Dim(0).add(AffineExpr::Const(off))] };
            let at = indices[*pos as usize];
            out[*pos as usize] = rw.put(affine_ops::Apply { map_operands: vec![at], map: Attribute::from(&m), operands_ty: Type::Index, result: Type::Index, ..Default::default() });
        }
        out
    }

    fn read(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let Some(r) = rw.body[op].typed::<vector::TransferReadOp>().cloned() else { return false };
        let Ok(map) = AffineMap::try_from(&r.permutation_map) else { return false };
        if map.results.is_empty() || !r.mask.is_empty() {
            return false;
        }
        let Some(target) = self.options.target(rw.body, op) else { return false };
        let Some(original) = r.vector.dims() else { return false };
        let order = self.options.loop_order(rw.body, op, original.len());
        rw.set_before(op);
        let Some(mut result) = Self::zero(rw, &r.vector) else { return false };
        let target_ty = Type::vector(&target, &[], r.vector.element_type().clone());
        for offsets in tile_offsets(&original, &target, &order) {
            let indices = Self::slice_indices(rw, &offsets, &r.indices, &map);
            let sliced = rw.put(vector::TransferReadOp { indices, vector: target_ty.clone(), ..r.clone() });
            result = Self::insert(rw, sliced, result, &offsets);
        }
        rw.replace_op(op, &[result]);
        true
    }

    fn write(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let Some(w) = rw.body[op].typed::<vector::TransferWriteOp>().cloned() else { return false };
        let Ok(map) = AffineMap::try_from(&w.permutation_map) else { return false };
        if map.results.is_empty() || !w.mask.is_empty() {
            return false;
        }
        let Some(target) = self.options.target(rw.body, op) else { return false };
        let Some(original) = w.value_to_store_ty.dims() else { return false };
        if original.len() != target.len() {
            return false;
        }
        let order = self.options.loop_order(rw.body, op, original.len());
        rw.set_before(op);
        let mut tensor: Option<ValueId> = None;
        for offsets in tile_offsets(&original, &target, &order) {
            let sliced = Self::extract(rw, w.value_to_store, &offsets, &target);
            let indices = Self::slice_indices(rw, &offsets, &w.indices, &map);
            let base = tensor.unwrap_or(w.base);
            let n = rw.emit(vector::TransferWriteOp { value_to_store: sliced, value_to_store_ty: rw.body[sliced].ty.clone(), base, base_ty: rw.body[base].ty.clone(), indices, ..w.clone() });
            if let Some(r) = rw.body[n].results.first() {
                tensor = Some(*r);
            }
        }
        match tensor {
            Some(t) => rw.replace_op(op, &[t]),
            None => rw.erase_op(op),
        }
        true
    }

    fn contraction(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let Some(c) = rw.body[op].typed::<vector::ContractionOp>().cloned() else { return false };
        let Some(target) = self.options.target(rw.body, op) else { return false };
        let Some(original) = shape_for_unroll(rw.body, op) else { return false };
        let Some(maps) = contraction_maps(&c) else { return false };
        let dst = c.result.clone();
        let order = self.options.loop_order(rw.body, op, iterators(&c.iterator_types).len());
        rw.set_before(op);
        let mut cache: Vec<(Vec<i64>, ValueId)> = Vec::new();
        for offsets in tile_offsets(&original, &target, &order) {
            let lhs_o = permute(&maps[0], &offsets);
            let lhs = Self::extract(rw, c.lhs, &lhs_o, &permute(&maps[0], &target));
            let rhs_o = permute(&maps[1], &offsets);
            let rhs = Self::extract(rw, c.rhs, &rhs_o, &permute(&maps[1], &target));
            let acc_o = permute(&maps[2], &offsets);
            let acc = match cache.iter().find(|(k, _)| *k == acc_o) {
                Some((_, v)) => *v,
                None => Self::extract(rw, c.acc, &acc_o, &permute(&maps[2], &target)),
            };
            let dst_shape = permute(&maps[2], &target);
            let ty = Type::vector(&dst_shape, &[], dst.element_type().clone());
            let (lt, rt, at) = (rw.body[lhs].ty.clone(), rw.body[rhs].ty.clone(), rw.body[acc].ty.clone());
            let r = rw.put(vector::ContractionOp { lhs, rhs, acc, lhs_ty: lt, rhs_ty: rt, acc_ty: at, result: ty, ..c.clone() });
            match cache.iter_mut().find(|(k, _)| *k == acc_o) {
                Some(e) => e.1 = r,
                None => cache.push((acc_o, r)),
            }
        }
        let Some(mut result) = Self::zero(rw, &dst) else { return false };
        for (offsets, v) in cache {
            result = Self::insert(rw, v, result, &offsets);
        }
        rw.replace_op(op, &[result]);
        true
    }

    fn elementwise(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        if !elementwise(rw.body, op) {
            return false;
        }
        let Some(target) = self.options.target(rw.body, op) else { return false };
        let dst = rw.body[rw.body[op].results[0]].ty.clone();
        let Some(original) = shape_for_unroll(rw.body, op) else { return false };
        let diff = original.len() - target.len();
        let mut adjusted = vec![1; diff];
        adjusted.extend_from_slice(&target);
        rw.set_before(op);
        let Some(mut result) = Self::zero(rw, &dst) else { return false };
        let unrolled = Type::vector(&target, &[], dst.element_type().clone());
        let operands = rw.body[op].operands().to_vec();
        let order: Vec<usize> = (0..original.len()).collect();
        for offsets in tile_offsets(&original, &adjusted, &order) {
            let mut sliced = Vec::new();
            for v in &operands {
                let vt = rw.body[*v].ty.clone();
                if !is_vector(&vt) {
                    sliced.push(*v);
                    continue;
                }
                let mut e = Self::extract(rw, *v, &offsets, &adjusted);
                if diff > 0 {
                    let rt = Type::vector(&target, &[], vt.element_type().clone());
                    let st = rw.body[e].ty.clone();
                    e = rw.emit_or_fold(vector::ShapeCastOp { source: e, source_ty: st, result: rt, ..Default::default() })[0];
                }
                sliced.push(e);
            }
            // cloneOpWithOperandsAndTypes
            let mut o = rw.body[op].op.clone_box();
            o.parts_mut().results.iter_mut().flat_map(|g| g.iter_mut()).for_each(|t| *t = unrolled.clone());
            let n = rw.emit_box(o);
            rw.body.set_operands(n, sliced);
            let r = rw.body[n].results[0];
            result = Self::insert(rw, r, result, &offsets);
        }
        rw.replace_op(op, &[result]);
        true
    }
}
