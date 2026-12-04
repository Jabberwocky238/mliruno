use alloc::vec::Vec;

use mlirformat::{amdgpu, arith, memref, vector, Attribute, Const, Dim, Type};

use crate::{Body, MemrefLayout, OpId, ValueId};
use mlirformat::{ApFloat, ApInt, Scalar};

/// The addressing of a raw buffer op: its buffer, indices, sgpr offset and bounds settings
struct RawBuffer<'r, 'a> {
    memref: ValueId,
    indices: &'r [ValueId],
    sgpr_offset: &'r [ValueId],
    bounds_check: &'r Option<Attribute<'a>>,
    index_offset: &'r Option<Attribute<'a>>,
}

/// The addressing of `op` if it is a raw buffer op
fn raw_buffer<'r, 'a>(b: &'r Body<'a>, op: OpId) -> Option<RawBuffer<'r, 'a>> {
    macro_rules! of {
        ($($ty:ident),*) => {$(
            if let Some(o) = b[op].typed::<amdgpu::$ty>() {
                return Some(RawBuffer { memref: o.memref, indices: &o.indices, sgpr_offset: &o.sgpr_offset, bounds_check: &o.bounds_check, index_offset: &o.index_offset });
            }
        )*};
    }
    of!(RawBufferLoadOp, RawBufferStoreOp, RawBufferAtomicFaddOp, RawBufferAtomicFmaxOp, RawBufferAtomicSmaxOp, RawBufferAtomicUminOp, RawBufferAtomicCmpswapOp);
    None
}

const PACKED_SCALES: i64 = 4;

fn attr_int(a: &Option<Attribute<'_>>) -> Option<i64> {
    match a.as_ref()? {
        Attribute::Int { lit, .. } => lit.parse().ok(),
        _ => None,
    }
}

impl Body<'_> {
    fn const_u32(&self, v: ValueId) -> Option<i64> {
        if self[v].ty != Type::int(32) {
            return None;
        }
        Some(self.const_int(v)?.unsigned() as i64)
    }

    fn raw_buffer_out_of_bounds(&self, r: &RawBuffer<'_, '_>) -> bool {
        if matches!(r.bounds_check, Some(Attribute::Bool(false))) {
            return false;
        }
        let Type::Shaped(s) = &self[r.memref].ty else { return false };
        let Some(shape) = s.shape.as_ref().filter(|d| d.iter().all(|d| matches!(d, Dim::Static(_)))) else { return false };
        let Some((strides, offset)) = s.strides_and_offset() else { return false };
        let mut result = offset + attr_int(r.index_offset).unwrap_or(0);
        if let Some(&sgpr) = r.sgpr_offset.first() {
            let Some(v) = self.const_u32(sgpr) else { return false };
            result += v;
        }
        if strides.len() != r.indices.len() {
            return false;
        }
        for (stride, idx) in strides.iter().zip(r.indices) {
            let Some(v) = self.const_u32(*idx) else { return false };
            result += stride * v;
        }
        if result > i64::from(u32::MAX) {
            return false;
        }
        let elements: i64 = shape.iter().map(|d| if let Dim::Static(n) = d { *n } else { 0 }).product();
        result >= elements
    }
}

pub struct AmdgpuCanon;

#[crate::patterns]
impl AmdgpuCanon {
    #[rewrite(_)]
    fn remove_statically_oob_buffer_ops(rw: &mut crate::Rewriter<'_, '_>, op: crate::OpId) -> bool {
        let b = &*rw.body;
        let Some(r) = raw_buffer(b, op) else { return false };
        if !b.raw_buffer_out_of_bounds(&r) {
            return false;
        }
        match b[op].results.first() {
            Some(r) => {
                let ty = b[*r].ty.clone();
                let Some(zero) = Self::zero(&ty) else { return false };
                rw.set_before(op);
                let c = rw.emit(arith::Constant { value: zero, result: ty, ..Default::default() });
                let v = rw.body[c].results[0];
                rw.replace_op(op, &[v]);
            }
            None => rw.erase_op(op),
        }
        true
    }

    #[rewrite(amdgpu::LDSBarrierOp)]
    fn erase_redundant_lds_barrier<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: amdgpu::LDSBarrierOp<'a>) -> bool {
        if !rw.body.next_op(op).is_some_and(|n| rw.body[n].typed::<amdgpu::LDSBarrierOp>().is_some()) {
            return false;
        }
        rw.erase_op(op);
        true
    }

    #[rewrite(amdgpu::MemoryCounterWaitOp)]
    fn fuse_memory_counter_wait<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, w: amdgpu::MemoryCounterWaitOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(next) = b.next_op(op) else { return false };
        let Some(n) = b[next].typed::<amdgpu::MemoryCounterWaitOp>() else { return false };
        let min = |l: &Option<Attribute<'_>>, r: &Option<Attribute<'_>>| match (attr_int(l), attr_int(r)) {
            (Some(l), Some(r)) => Some(l.min(r)),
            (l, r) => l.or(r),
        };
        let merged = [min(&w.load, &n.load), min(&w.store, &n.store), min(&w.ds, &n.ds), min(&w.exp, &n.exp), min(&w.tensor, &n.tensor)];
        rw.update::<amdgpu::MemoryCounterWaitOp>(op, |w| {
            for (field, v) in [&mut w.load, &mut w.store, &mut w.ds, &mut w.exp, &mut w.tensor].into_iter().zip(merged) {
                if let Some(v) = v {
                    *field = Some(Attribute::i32(v));
                }
            }
        });
        rw.erase_op(next);
        true
    }

    #[rewrite(amdgpu::GatherToLDSOp)]
    fn fold_gather_to_lds_of_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, g: amdgpu::GatherToLDSOp<'a>) -> bool {
        let b = &*rw.body;
        let uncast = |v: ValueId| {
            let (_, cast) = b.def_as::<memref::CastOp>(v)?;
            crate::patterns::memref_cast_foldable(&b[cast.source].ty, &b[v].ty).then_some((cast.source, b[cast.source].ty.clone()))
        };
        let (src, dst) = (uncast(g.src), uncast(g.dst));
        if src.is_none() && dst.is_none() {
            return false;
        }
        rw.update::<amdgpu::GatherToLDSOp>(op, |g| {
            if let Some((v, t)) = src {
                (g.src, g.src_ty) = (v, t);
            }
            if let Some((v, t)) = dst {
                (g.dst, g.dst_ty) = (v, t);
            }
        });
        true
    }

    #[rewrite(amdgpu::GlobalLoadAsyncToLDSOp)]
    fn fold_global_load_async_to_lds_constant_mask<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, l: amdgpu::GlobalLoadAsyncToLDSOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(&mask) = l.mask.first() else { return false };
        let Some(m) = b.constant_of(mask).and_then(|a| Const::try_from(&a).ok()).and_then(|k| k.as_int()) else { return false };
        if m.is_zero() {
            rw.erase_op(op);
            return true;
        }
        rw.update::<amdgpu::GlobalLoadAsyncToLDSOp>(op, |l| {
                l.mask.clear();
        });
        true
    }

    #[rewrite(amdgpu::ScaledMFMAOp)]
    fn pack_scales<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, mfma: amdgpu::ScaledMFMAOp<'a>) -> bool {
        let mut picks = Vec::new();
        for (a, scales) in [(true, mfma.scales_a), (false, mfma.scales_b)] {
            let b = &*rw.body;
            let Some((_, insert)) = b.def_as::<vector::InsertOp>(scales) else { return false };
            let stored = insert.value_to_store;
            if matches!(&b[stored].ty, Type::Shaped(_)) {
                return false;
            }
            let Some((_, extract)) = b.def_as::<vector::ExtractOp>(stored) else { return false };
            let src = extract.source;
            let Type::Shaped(s) = &b[src].ty else { return false };
            let Some(shape) = s.shape.as_ref().and_then(|d| d.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect::<Option<Vec<i64>>>()) else { return false };
            let n: i64 = shape.iter().product();
            if n < PACKED_SCALES {
                return false;
            }
            let pos: Vec<i64> = match &extract.static_position {
                Attribute::DenseArray { values, .. } => values.iter().filter_map(|v| v.parse().ok()).collect(),
                _ => return false,
            };
            let idx = pos.iter().zip(&shape).fold(0i64, |acc, (p, d)| acc * d + p);
            let (mut offset, mut opsel) = (idx - idx % PACKED_SCALES, idx % PACKED_SCALES);
            if n - offset < PACKED_SCALES {
                opsel = PACKED_SCALES - (n - idx);
                offset = n - PACKED_SCALES;
            }
            picks.push((a, src, s.elem.as_ref().clone(), n, offset, opsel));
        }
        rw.set_before(op);
        let mut news = Vec::new();
        for (a, src, elem, n, offset, opsel) in picks {
            let flat = Type::vector(&[n], &[false], elem.clone());
            let src_ty = rw.body[src].ty.clone();
            let cast = rw.emit(vector::ShapeCastOp { source: src, source_ty: src_ty, result: flat.clone(), ..Default::default() });
            let flat_v = rw.body[cast].results[0];
            let slice_ty = Type::vector(&[PACKED_SCALES], &[false], elem);
            let slice = rw.emit(vector::ExtractStridedSliceOp { source: flat_v, offsets: Attribute::int_array(&[offset]), sizes: Attribute::int_array(&[PACKED_SCALES]), strides: Attribute::int_array(&[1]), source_ty: flat, result: slice_ty.clone(), ..Default::default() });
            news.push((a, rw.body[slice].results[0], slice_ty, opsel));
        }
        rw.update::<amdgpu::ScaledMFMAOp>(op, |m| {
            for (a, v, ty, opsel) in news {
                if a {
                    (m.scales_a, m.scales_a_ty, m.scales_idx_a) = (v, ty, Attribute::i32(opsel));
                } else {
                    (m.scales_b, m.scales_b_ty, m.scales_idx_b) = (v, ty, Attribute::i32(opsel));
                }
            }
        });
        true
    }
}

impl AmdgpuCanon {
    fn zero<'a>(ty: &Type<'a>) -> Option<Attribute<'a>> {
        let elem = ty.element_type();
        let s = match elem {
            Type::Float(k) => Scalar::Float(ApFloat::from_f64(*k, 0.0)?),
            t => Scalar::Int(ApInt::zero(t.int_width()?.0)),
        };
        Some(if matches!(ty, Type::Shaped(_)) { Const::splat(s, ty.clone()).into() } else { Const::scalar(s, ty.clone()).into() })
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(RemoveStaticallyOobBufferOps);
        set.add(EraseRedundantLdsBarrier);
        set.add(FuseMemoryCounterWait);
        set.add(FoldGatherToLdsOfCast);
        set.add(FoldGlobalLoadAsyncToLdsConstantMask);
        set.add(PackScales);
    }
}
