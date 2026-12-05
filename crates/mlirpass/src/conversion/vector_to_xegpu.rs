use crate::patterns::slice::ofr_dropped;
use crate::patterns::slice::ofr_split;
use crate::patterns::slice::ofr_subview_type;
use mlirformat::interfaces::types::Ofr;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::vector;

use mlirformat::{Attribute, Dim, Shaped, ShapedKind, Type};

use crate::{Chip, MemrefLayout, OpId, Rewriter, ValueId};
use mlirformat::{AffineExpr, AffineMap};
use mlirformat::{memref, xegpu};
use mlirformat::{arith, gpu};

type Rw<'r, 'a> = Rewriter<'r, 'a>;

fn memref_of<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Shaped<'a>> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some() => Some(s),
        _ => None,
    }
}

fn vector_shape(t: &Type<'_>) -> Option<Vec<i64>> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::Vector => s.dims(),
        _ => None,
    }
}

fn shaped<'a>(kind: ShapedKind, shape: &[i64], elem: Type<'a>) -> Type<'a> {
    Type::Shaped(alloc::boxed::Box::new(Shaped { kind, shape: Some(shape.iter().map(|&n| if n == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(n) }).collect()), elem: elem.into(), extras: Vec::new() }))
}

fn tensor_desc<'a>(shape: &[i64], elem: &Type<'_>, boundary_check: bool) -> Option<Type<'a>> {
    let dims: String = shape.iter().map(|d| format!("{d}x")).collect();
    let enc = if boundary_check { String::new() } else { String::from(", #xegpu.block_tdesc_attr<boundary_check = false>") };
    let text = format!("!xegpu.tensor_desc<{dims}{elem}{enc}>");
    mlirformat::Parser::read(&text, |p| p.ty()).ok().map(|t| t.owned())
}

trait Xg<'a> {
    fn splat_to(&mut self, v: ValueId, ty: Type<'a>) -> ValueId;
    fn ofr_of(&self, v: ValueId) -> Ofr;
    fn strided_metadata(&mut self, m: ValueId) -> Option<(ValueId, ValueId, Vec<ValueId>, Vec<ValueId>)>;
}

impl<'a> Xg<'a> for Rw<'_, 'a> {
    fn splat_to(&mut self, v: ValueId, ty: Type<'a>) -> ValueId {
        let vt = self.body[v].ty.clone();
        self.put(vector::BroadcastOp { source: v, source_ty: vt, vector: ty, ..Default::default() })
    }

    fn ofr_of(&self, v: ValueId) -> Ofr {
        self.body.int_constant(v).map_or(Ofr::V(v), |c| Ofr::C(c as i64))
    }

    fn strided_metadata(&mut self, m: ValueId) -> Option<(ValueId, ValueId, Vec<ValueId>, Vec<ValueId>)> {
        let s = memref_of(&self.body[m].ty)?.clone();
        let rank = s.shape.as_ref().map_or(0, Vec::len);
        let base = Type::Shaped(alloc::boxed::Box::new(Shaped { shape: Some(Vec::new()), extras: s.memory_space().cloned().into_iter().collect(), ..s.clone() }));
        let mt = self.body[m].ty.clone();
        let o = self.emit(memref::ExtractStridedMetadataOp { source: m, source_ty: mt, base_buffer: base, offset: Type::Index, sizes: alloc::vec![Type::Index; rank], strides: alloc::vec![Type::Index; rank], ..Default::default() });
        let r = self.body[o].results.clone();
        Some((r[0], r[1], r[2..2 + rank].to_vec(), r[2 + rank..].to_vec()))
    }
}

pub struct VectorToXegpu;

impl VectorToXegpu {
    fn block_io(rw: &Rw<'_, '_>, op: OpId) -> bool {
        let b = &*rw.body;
        let mut at = b.parent_op(op);
        while let Some(o) = at.filter(|o| !b[*o].is::<gpu::GPUModuleOp>()) {
            at = b.parent_op(o);
        }
        let Some(Attribute::Array(ts)) = at.and_then(|m| b[m].get("targets")) else { return false };
        matches!(ts.iter().find_map(Chip::of_target), Some(Chip::Pvc | Chip::Bmg | Chip::Cri))
    }

    fn transfer_ok(rw: &Rw<'_, '_>, op: OpId) -> bool {
        let b = &*rw.body;
        let (base, _, _, mask) = b.xfer_parts(op);
        if mask.is_some() {
            return false;
        }
        let Some(s) = memref_of(&b[base].ty) else { return false };
        if !s.strides_and_offset().is_some_and(|(st, _)| st.last() == Some(&1)) {
            return false;
        }
        let Some(shape) = vector_shape(&b.xfer_vector_type(op)) else { return false };
        let rank = shape.len() as u32;
        if rank == 0 {
            return false;
        }
        if b.xfer_out_of_bounds(op) && rank < 2 {
            return false;
        }
        let Some(map) = b.affine_map(op, "permutation_map") else { return false };
        Self::projected_permutation(&map) && map.results.iter().rev().take(rank as usize).all(|e| matches!(e, AffineExpr::Dim(d) if *d >= map.dims - rank))
    }

    pub(crate) fn shared_memory(t: &Type<'_>) -> bool {
        let Some(s) = memref_of(t) else { return false };
        match s.memory_space() {
            Some(Attribute::Int { lit, .. }) => lit == "3",
            Some(a) => {
                let text = format!("{a}");
                text.contains("memory_space<slm>") || text.contains("addr_space<shared>") || text == "#gpu.address_space<workgroup>"
            }
            None => false,
        }
    }

    fn store_load_ok(vt: &Type<'_>, mt: &Type<'_>) -> bool {
        let scalar = |t: &Type<'_>| matches!(t, Type::Integer { .. } | Type::Float(_));
        let (Type::Shaped(v), Some(m)) = (vt, memref_of(mt)) else { return false };
        matches!(v.dims().map(|d| d.len()), Some(1 | 2)) && scalar(&v.elem) && scalar(&m.elem)
    }

    fn mem_desc(rw: &mut Rw<'_, '_>, base: ValueId) -> Option<ValueId> {
        let s = memref_of(&rw.body[base].ty)?.clone();
        let dims: String = s.dims()?.iter().map(|d| format!("{d}x")).collect();
        let ty = mlirformat::Parser::read(&format!("!xegpu.mem_desc<{dims}{}>", s.elem), |p| p.ty()).ok()?.owned();
        Some(rw.put(xegpu::CreateMemDescOp { source: base, source_ty: rw.body[base].ty.clone(), mem_desc: ty, ..Default::default() }))
    }

    fn projected_permutation(m: &AffineMap) -> bool {
        let mut seen = Vec::new();
        m.syms == 0
            && m.results.iter().all(|e| match e {
                AffineExpr::Dim(d) if !seen.contains(d) => {
                    seen.push(*d);
                    true
                }
                _ => false,
            })
    }

    fn minor_identity(m: &AffineMap) -> bool {
        let n = m.results.len() as u32;
        m.dims >= n && m.results.iter().enumerate().all(|(i, e)| matches!(e, AffineExpr::Dim(d) if *d == m.dims - n + i as u32))
    }

    fn permute_strides(m: &AffineMap, strides: Vec<ValueId>) -> Vec<ValueId> {
        let n_res = m.results.len() as u32;
        let mut inv: Vec<Option<u32>> = vec![None; m.dims as usize];
        for (i, e) in m.results.iter().enumerate() {
            if let AffineExpr::Dim(d) = e {
                inv[*d as usize] = Some(i as u32);
            }
        }
        let (inputs, results) = (n_res, m.dims);
        let start = inputs.saturating_sub(results);
        let lead = results.saturating_sub(inputs);
        let mut perm = vec![0u32; results as usize];
        let mut found = vec![false; inputs.max(results) as usize];
        let mut bcast = Vec::new();
        for (i, r) in inv.iter().enumerate() {
            match r {
                None => bcast.push(i),
                Some(d) => {
                    let p = d - start + lead;
                    perm[i] = p;
                    found[p as usize] = true;
                }
            }
        }
        let mut pos = 0;
        for i in bcast {
            while pos < found.len() && found[pos] {
                pos += 1;
            }
            perm[i] = pos as u32;
            pos += 1;
        }
        perm.iter().map(|&p| strides[p as usize]).collect()
    }

    fn memref_meta(rw: &mut Rw<'_, '_>, op: OpId, base: ValueId) -> Option<(Vec<ValueId>, ValueId)> {
        let s = memref_of(&rw.body[base].ty)?.clone();
        let mut strides = Vec::new();
        let mut offset = None;
        if s.shape.as_ref().is_some_and(|sh| sh.iter().all(|d| matches!(d, Dim::Static(_)))) {
            let (st, off) = s.strides_and_offset()?;
            if !st.contains(&Dim::DYNAMIC) {
                strides = st.iter().map(|&x| rw.value_of(Ofr::C(x))).collect();
            }
            if off != Dim::DYNAMIC {
                offset = Some(rw.value_of(Ofr::C(off)));
            }
        }
        if strides.is_empty() || offset.is_none() {
            let rank = s.shape.as_ref().map_or(0, Vec::len);
            let types: Vec<Type<'_>> = [shaped(ShapedKind::MemRef, &[], (*s.elem).clone()), Type::Index].into_iter().chain(core::iter::repeat_n(Type::Index, 2 * rank)).collect();
            let o = rw.emit(memref::ExtractStridedMetadataOp { source: base, source_ty: rw.body[base].ty.clone(), base_buffer: types[0].clone(), offset: types[1].clone(), sizes: types[2..2 + (types.len() - 2) / 2].to_vec(), strides: types[2 + (types.len() - 2) / 2..].to_vec(), ..Default::default() });
            let r = rw.body[o].results.clone();
            if strides.is_empty() {
                strides = r[2 + rank..].to_vec();
            }
            offset = offset.or(Some(r[1]));
        }
        let _ = op;
        Some((strides, offset?))
    }

    fn transfer_offsets(rw: &mut Rw<'_, '_>, op: OpId, strides: &[ValueId], mut base: ValueId) -> Option<ValueId> {
        let shape = vector_shape(&rw.body.xfer_vector_type(op))?;
        let (_, indices, _, _) = rw.body.xfer_parts(op);
        let map = rw.body.affine_map(op, "permutation_map")?;
        let permuted = Self::permute_strides(&map, strides.to_vec());
        let steps: Vec<ValueId> = shape.iter().map(|&d| rw.put(vector::StepOp { result: shaped(ShapedKind::Vector, &[d], Type::Index), ..Default::default() })).collect();
        let (mr, vr) = (permuted.len(), shape.len());
        let mut muls = Vec::new();
        for i in 0..vr {
            let ty = rw.body[steps[i]].ty.clone();
            let b = rw.splat_to(permuted[mr - vr + i], ty);
            muls.push(rw.put(arith::MulI { lhs: steps[i], rhs: b, result: rw.body[steps[i]].ty.clone(), ..Default::default() }));
        }
        let full = shaped(ShapedKind::Vector, &shape, Type::Index);
        let mut casts = Vec::new();
        for (i, m) in muls.into_iter().enumerate() {
            let mut unit = vec![1; vr];
            unit[i] = shape[i];
            casts.push(rw.put(vector::ShapeCastOp { source: m, source_ty: rw.body[m].ty.clone(), result: shaped(ShapedKind::Vector, &unit, Type::Index), ..Default::default() }));
        }
        let bcast: Vec<ValueId> = casts.into_iter().map(|c| rw.splat_to(c, full.clone())).collect();
        let mut local = bcast[0];
        for b in &bcast[1..] {
            local = rw.put(arith::AddI { lhs: local, rhs: *b, result: rw.body[local].ty.clone(), ..Default::default() });
        }
        for (i, idx) in indices.iter().enumerate() {
            let c = rw.put(arith::MulI { lhs: *idx, rhs: strides[i], result: rw.body[*idx].ty.clone(), ..Default::default() });
            base = rw.put(arith::AddI { lhs: base, rhs: c, result: rw.body[base].ty.clone(), ..Default::default() });
        }
        let b = rw.splat_to(base, full);
        Some(rw.put(arith::AddI { lhs: b, rhs: local, result: rw.body[b].ty.clone(), ..Default::default() }))
    }

    fn gather_offsets(rw: &mut Rw<'_, '_>, offsets: &[ValueId], indices: ValueId, strides: &[ValueId], mut base: ValueId) -> ValueId {
        for (o, s) in offsets.iter().zip(strides) {
            let c = rw.put(arith::MulI { lhs: *o, rhs: *s, result: rw.body[*o].ty.clone(), ..Default::default() });
            base = rw.put(arith::AddI { lhs: base, rhs: c, result: rw.body[base].ty.clone(), ..Default::default() });
        }
        let ity = rw.body[indices].ty.clone();
        let sv = rw.splat_to(*strides.last().expect("a stride"), ity.clone());
        let si = rw.put(arith::MulI { lhs: sv, rhs: indices, result: rw.body[sv].ty.clone(), ..Default::default() });
        let shape = vector_shape(&ity).unwrap_or_default();
        let bv = rw.splat_to(base, shaped(ShapedKind::Vector, &shape, Type::Index));
        rw.put(arith::AddI { lhs: bv, rhs: si, result: rw.body[bv].ty.clone(), ..Default::default() })
    }

    fn index_ptr(rw: &mut Rw<'_, '_>, base: ValueId) -> ValueId {
        let p = rw.put(memref::ExtractAlignedPointerAsIndexOp { source: base, source_ty: rw.body[base].ty.clone(), aligned_pointer: Type::Index, ..Default::default() });
        rw.put(arith::IndexCast { input: p, in_ty: rw.body[p].ty.clone(), out: Type::int(64), ..Default::default() })
    }

    fn to_rank(rw: &mut Rw<'_, '_>, m: ValueId, offsets: Vec<Ofr>, rank: usize) -> Option<(ValueId, Vec<Ofr>)> {
        let s = memref_of(&rw.body[m].ty)?.clone();
        let shape = s.dims()?;
        if shape.len() <= rank {
            return Some((m, offsets));
        }
        let combined = shape.len() - rank;
        let (_, _, sizes_v, _) = rw.strided_metadata(m)?;
        let mut offs: Vec<Ofr> = offsets[..combined].to_vec();
        let mut sizes = vec![Ofr::C(1); combined];
        let mut result = Vec::new();
        for i in combined..shape.len() {
            offs.push(Ofr::C(0));
            if shape[i] == Dim::DYNAMIC {
                sizes.push(Ofr::V(sizes_v[i]));
                result.push(Dim::DYNAMIC);
            } else {
                sizes.push(Ofr::C(shape[i]));
                result.push(shape[i]);
            }
        }
        let strides = vec![Ofr::C(1); shape.len()];
        let dropped = ofr_dropped(&sizes, &result);
        let ty = ofr_subview_type(&s, &offs, &sizes, &strides, &dropped)?;
        let lists = [offs, sizes, strides];
        let o = rw.emit(crate::patterns::slice::subview(&rw.body, m, &lists, ty));
        Some((rw.body[o].results[0], offsets[combined..].to_vec()))
    }

    fn nd_desc<'a>(rw: &mut Rw<'_, 'a>, desc: Type<'a>, src: ValueId) -> Option<ValueId> {
        let s = memref_of(&rw.body[src].ty)?.clone();
        let (strides, offset) = s.strides_and_offset()?;
        let static_shape = s.shape.as_ref()?.iter().all(|d| matches!(d, Dim::Static(_)));
        if static_shape && offset != Dim::DYNAMIC && !strides.contains(&Dim::DYNAMIC) {
            return Some({ let st = rw.body[src].ty.clone(); rw.put(xegpu::CreateNdDescOp { source: src, source_ty: st, shape_ty: Type::Index, strides_ty: Type::Index, tensor_desc: desc, ..Default::default() }) });
        }
        let (base, off, sizes_v, strides_v) = rw.strided_metadata(src)?;
        let ptr = rw.put(memref::ExtractAlignedPointerAsIndexOp { source: base, source_ty: rw.body[base].ty.clone(), aligned_pointer: Type::Index, ..Default::default() });
        let size = rw.value_of(Ofr::C(i64::from(s.elem.bit_width()? / 8)));
        let bytes = rw.put(arith::MulI { lhs: off, rhs: size, result: rw.body[off].ty.clone(), ..Default::default() });
        let addr = rw.put(arith::AddI { lhs: ptr, rhs: bytes, result: rw.body[ptr].ty.clone(), ..Default::default() });
        let addr = rw.put(arith::IndexCast { input: addr, in_ty: rw.body[addr].ty.clone(), out: Type::int(64), ..Default::default() });
        let constify = |rw: &Rw<'_, '_>, vals: &[ValueId], statics: &[i64]| -> Vec<Ofr> { vals.iter().zip(statics).map(|(v, s)| if *s != Dim::DYNAMIC { Ofr::C(*s) } else { rw.ofr_of(*v) }).collect() };
        let shape = s.dims()?;
        let sizes = constify(rw, &sizes_v, &shape);
        let strides = constify(rw, &strides_v, &strides);
        let ((sv, cs), (tv, ct)) = (crate::patterns::slice::ofr_parts(&sizes), crate::patterns::slice::ofr_parts(&strides));
        let at = rw.body[addr].ty.clone();
        Some(rw.put(xegpu::CreateNdDescOp { source: addr, shape: sv, strides: tv, const_shape: Some(cs), const_strides: Some(ct), source_ty: at, shape_ty: Type::Index, strides_ty: Type::Index, tensor_desc: desc, ..Default::default() }))
    }

    /// The dynamic offsets and the static ones' attribute
    fn offsets<'a>(offsets: &[Ofr]) -> (Vec<ValueId>, Attribute<'a>) {
        let (statics, dynamics) = ofr_split(offsets);
        (dynamics, Attribute::dense_i64(&statics))
    }

    fn load_nd<'a>(rw: &mut Rw<'_, 'a>, d: ValueId, offs: &[Ofr], ty: Type<'a>) -> ValueId {
        let (dy, st) = Self::offsets(offs);
        let dt = rw.body[d].ty.clone();
        rw.put(xegpu::LoadNdOp { tensor_desc: d, offsets: dy, const_offsets: st, tensor_desc_ty: dt, offsets_ty: Type::Index, value: ty, ..Default::default() })
    }

    fn store_nd(rw: &mut Rw<'_, '_>, value: ValueId, d: ValueId, offs: &[Ofr]) {
        let (dy, st) = Self::offsets(offs);
        let (vt, dt) = (rw.body[value].ty.clone(), rw.body[d].ty.clone());
        rw.emit(xegpu::StoreNdOp { value, tensor_desc: d, offsets: dy, const_offsets: st, value_ty: vt, tensor_desc_ty: dt, offsets_ty: Type::Index, ..Default::default() });
    }

    fn scattered(rw: &mut Rw<'_, '_>, op: OpId) -> bool {
        let read = rw.body[op].is::<vector::TransferReadOp>();
        let (base, _, value, _) = rw.body.xfer_parts(op);
        let vt = rw.body.xfer_vector_type(op);
        let Some(shape) = vector_shape(&vt) else { return false };
        rw.set_before(op);
        let Some((strides, offset)) = Self::memref_meta(rw, op, base) else { return false };
        let Some(offsets) = Self::transfer_offsets(rw, op, &strides, offset) else { return false };
        let flat = Self::index_ptr(rw, base);
        let mask = rw.put(vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&shape), result: shaped(ShapedKind::Vector, &shape, Type::int(1)), ..Default::default() });
        if read {
            let r = rw.put(xegpu::LoadGatherOp { source: flat, offsets, mask, source_ty: rw.body[flat].ty.clone(), offsets_ty: rw.body[offsets].ty.clone(), mask_ty: rw.body[mask].ty.clone(), value: vt, ..Default::default() });
            rw.replace_op(op, &[r]);
        } else {
            rw.emit(xegpu::StoreScatterOp { value, dest: flat, offsets, mask, value_ty: rw.body[value].ty.clone(), dest_ty: rw.body[flat].ty.clone(), offsets_ty: rw.body[offsets].ty.clone(), mask_ty: rw.body[mask].ty.clone(), ..Default::default() });
            rw.erase_op(op);
        }
        true
    }

    fn nd_source<'a>(rw: &mut Rw<'_, 'a>, base: ValueId, indices: &[ValueId], desc: Type<'a>, rank: usize) -> Option<(ValueId, Vec<Ofr>)> {
        let offs: Vec<Ofr> = indices.iter().map(|v| rw.ofr_of(*v)).collect();
        let (src, offs) = Self::to_rank(rw, base, offs, rank)?;
        let d = Self::nd_desc(rw, desc, src)?;
        Some((d, offs))
    }
}

#[crate::patterns]
impl VectorToXegpu {
    #[rewrite(vector::TransferReadOp)]
    fn transfer_read_lowering<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: vector::TransferReadOp<'a>) -> bool {
        if !Self::transfer_ok(rw, op) {
            return false;
        }
        let oob = rw.body.xfer_out_of_bounds(op);
        let vt = rw.body.xfer_vector_type(op);
        let Some(shape) = vector_shape(&vt) else { return false };
        let (base, indices, padding, _) = rw.body.xfer_parts(op);
        let Some(map) = rw.body.affine_map(op, "permutation_map") else { return false };
        let mt = rw.body[base].ty.clone();
        if Self::shared_memory(&mt) {
            if !matches!(shape.len(), 1 | 2) || !Self::minor_identity(&map) || oob {
                return false;
            }
            rw.set_before(op);
            let Some(md) = Self::mem_desc(rw, base) else { return false };
            let offs: Vec<Ofr> = indices.iter().map(|v| rw.ofr_of(*v)).collect();
            let (dy, st) = Self::offsets(&offs);
            let r = rw.put(xegpu::LoadMatrixOp { mem_desc: md, offsets: dy, const_offsets: st, mem_desc_ty: rw.body[md].ty.clone(), offsets_ty: Type::Index, res: vt, ..Default::default() });
            rw.replace_op(op, &[r]);
            return true;
        }
        if !Self::block_io(rw, op) || shape.len() > 2 {
            return !oob && Self::scattered(rw, op);
        }
        if shape.len() == 1 && !oob {
            return Self::scattered(rw, op);
        }
        if !Self::store_load_ok(&vt, &mt) {
            return false;
        }
        if oob && !Self::zero_constant(rw, padding) {
            return false;
        }
        let n = map.dims;
        let transpose = map.results.len() == 2 && n >= 2 && map.results[0] == AffineExpr::Dim(n - 1) && map.results[1] == AffineExpr::Dim(n - 2);
        let Type::Shaped(s) = &vt else { return false };
        let elem = (*s.elem).clone();
        let mut dshape = shape.clone();
        let loaded = if transpose {
            let r = dshape.len();
            dshape.swap(r - 1, r - 2);
            shaped(ShapedKind::Vector, &dshape, elem.clone())
        } else {
            vt.clone()
        };
        let Some(desc) = tensor_desc(&dshape, &elem, oob) else { return false };
        rw.set_before(op);
        let Some((d, offs)) = Self::nd_source(rw, base, &indices, desc, shape.len()) else { return false };
        let mut r = Self::load_nd(rw, d, &offs, loaded);
        if transpose {
            let perm: Vec<i64> = (0..map.results.len() as i64).rev().collect();
            r = rw.put(vector::TransposeOp { vector: r, permutation: Attribute::dense_i64(&perm), vector_ty: rw.body[r].ty.clone(), result: vt, ..Default::default() });
        }
        rw.replace_op(op, &[r]);
        true
    }

    #[rewrite(vector::TransferWriteOp)]
    fn transfer_write_lowering<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: vector::TransferWriteOp<'a>) -> bool {
        if !Self::transfer_ok(rw, op) {
            return false;
        }
        let oob = rw.body.xfer_out_of_bounds(op);
        let vt = rw.body.xfer_vector_type(op);
        let Some(shape) = vector_shape(&vt) else { return false };
        let (base, indices, value, _) = rw.body.xfer_parts(op);
        let mt = rw.body[base].ty.clone();
        if Self::shared_memory(&mt) {
            if !matches!(shape.len(), 1 | 2) {
                return false;
            }
            rw.set_before(op);
            let Some(md) = Self::mem_desc(rw, base) else { return false };
            let offs: Vec<Ofr> = indices.iter().map(|v| rw.ofr_of(*v)).collect();
            let (dy, st) = Self::offsets(&offs);
            rw.emit(xegpu::StoreMatrixOp { data: value, mem_desc: md, offsets: dy, const_offsets: st, data_ty: rw.body[value].ty.clone(), mem_desc_ty: rw.body[md].ty.clone(), offsets_ty: Type::Index, ..Default::default() });
            rw.erase_op(op);
            return true;
        }
        if !Self::block_io(rw, op) || shape.len() > 2 {
            return !oob && Self::scattered(rw, op);
        }
        if !Self::store_load_ok(&vt, &mt) {
            return false;
        }
        let Some(map) = rw.body.affine_map(op, "permutation_map") else { return false };
        if !Self::minor_identity(&map) {
            return false;
        }
        let Type::Shaped(s) = &vt else { return false };
        let Some(desc) = tensor_desc(&shape, &s.elem, oob) else { return false };
        rw.set_before(op);
        let Some((d, offs)) = Self::nd_source(rw, base, &indices, desc, shape.len()) else { return false };
        Self::store_nd(rw, value, d, &offs);
        rw.erase_op(op);
        true
    }

    #[rewrite(vector::LoadOp)]
    fn load_lowering<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: vector::LoadOp<'a>) -> bool {
        let vt = rw.body[rw.body[op].results[0]].ty.clone();
        let Some(shape) = vector_shape(&vt) else { return false };
        let ops = rw.body[op].operands();
        if !Self::store_load_ok(&vt, &rw.body[ops[0]].ty) {
            return false;
        }
        let Type::Shaped(s) = &vt else { return false };
        let Some(desc) = tensor_desc(&shape, &s.elem, shape.len() > 1) else { return false };
        rw.set_before(op);
        let Some((d, offs)) = Self::nd_source(rw, ops[0], &ops[1..], desc, shape.len()) else { return false };
        let r = Self::load_nd(rw, d, &offs, vt);
        rw.replace_op(op, &[r]);
        true
    }

    #[rewrite(vector::StoreOp)]
    fn store_lowering<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: vector::StoreOp<'a>) -> bool {
        let ops = rw.body[op].operands();
        let vt = rw.body[ops[0]].ty.clone();
        let Some(shape) = vector_shape(&vt) else { return false };
        if !Self::store_load_ok(&vt, &rw.body[ops[1]].ty) {
            return false;
        }
        let Type::Shaped(s) = &vt else { return false };
        let Some(desc) = tensor_desc(&shape, &s.elem, shape.len() > 1) else { return false };
        rw.set_before(op);
        let Some((d, offs)) = Self::nd_source(rw, ops[1], &ops[2..], desc, shape.len()) else { return false };
        Self::store_nd(rw, ops[0], d, &offs);
        rw.erase_op(op);
        true
    }

    #[rewrite(vector::GatherOp)]
    fn gather_lowering<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: vector::GatherOp<'a>) -> bool {
        let ops = rw.body[op].operands();
        let n = ops.len();
        if n < 4 || memref_of(&rw.body[ops[0]].ty).is_none() {
            return false;
        }
        let (base, offsets, indices, mask, pass) = (ops[0], &ops[1..n - 3], ops[n - 3], ops[n - 2], ops[n - 1]);
        let vt = rw.body[rw.body[op].results[0]].ty.clone();
        rw.set_before(op);
        let Some((strides, offset)) = Self::memref_meta(rw, op, base) else { return false };
        let local = Self::gather_offsets(rw, offsets, indices, &strides, offset);
        let flat = Self::index_ptr(rw, base);
        let g = rw.put(xegpu::LoadGatherOp { source: flat, offsets: local, mask, source_ty: rw.body[flat].ty.clone(), offsets_ty: rw.body[local].ty.clone(), mask_ty: rw.body[mask].ty.clone(), value: vt.clone(), ..Default::default() });
        let r = rw.put(arith::Select { condition: mask, true_value: g, false_value: pass, condition_ty: rw.body[mask].ty.clone(), result: vt, ..Default::default() });
        rw.replace_op(op, &[r]);
        true
    }

    #[rewrite(vector::ScatterOp)]
    fn scatter_lowering<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: vector::ScatterOp<'a>) -> bool {
        let ops = rw.body[op].operands();
        let n = ops.len();
        if n < 4 || memref_of(&rw.body[ops[0]].ty).is_none() {
            return false;
        }
        let (base, offsets, indices, mask, value) = (ops[0], &ops[1..n - 3], ops[n - 3], ops[n - 2], ops[n - 1]);
        rw.set_before(op);
        let Some((strides, offset)) = Self::memref_meta(rw, op, base) else { return false };
        let local = Self::gather_offsets(rw, offsets, indices, &strides, offset);
        let flat = Self::index_ptr(rw, base);
        rw.emit(xegpu::StoreScatterOp { value, dest: flat, offsets: local, mask, value_ty: rw.body[value].ty.clone(), dest_ty: rw.body[flat].ty.clone(), offsets_ty: rw.body[local].ty.clone(), mask_ty: rw.body[mask].ty.clone(), ..Default::default() });
        rw.erase_op(op);
        true
    }

    #[rewrite(vector::ContractionOp)]
    fn contraction_lowering<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: vector::ContractionOp<'a>) -> bool {
        let b = &*rw.body;
        let kind = b[op].get("kind").map(|a| format!("{a}"));
        if kind.as_deref().is_some_and(|k| k != "#vector.kind<add>") {
            return false;
        }
        let ops = b[op].operands();
        if ops.len() != 3 || [ops[0], ops[1], ops[2]].iter().any(|v| vector_shape(&b[*v].ty).map(|s| s.len()) != Some(2)) {
            return false;
        }
        let Some(Attribute::Array(maps)) = b[op].get("indexing_maps") else { return false };
        let maps: Option<Vec<AffineMap>> = maps.iter().map(|m| AffineMap::try_from(m).ok()).collect();
        if !maps.is_some_and(|m| Self::row_major_matmul(&m)) {
            return false;
        }
        let rt = b[b[op].results[0]].ty.clone();
        rw.set_before(op);
        let r = { let o_: &[ValueId] = &ops; rw.put(xegpu::DpasOp { lhs: o_[0], rhs: o_[1], acc: o_[2..].to_vec(), lhs_ty: rw.body[o_[0]].ty.clone(), rhs_ty: rw.body[o_[1]].ty.clone(), acc_ty: rw.body.types(&o_[2..]), result: rt, ..Default::default() }) };
        rw.replace_op(op, &[r]);
        true
    }
}

impl VectorToXegpu {
    fn zero_constant(rw: &Rw<'_, '_>, v: ValueId) -> bool {
        let Some(d) = rw.body.def_of::<arith::Constant>(v) else { return false };
        let Some(c) = rw.body[d].get("value").and_then(|a| mlirformat::Const::try_from(&a).ok()) else { return false };
        !c.elements
            && match c.values.first() {
                Some(mlirformat::Scalar::Int(i)) => i.is_zero(),
                Some(mlirformat::Scalar::Float(f)) => f.is_zero(),
                _ => false,
            }
    }

    fn row_major_matmul(maps: &[AffineMap]) -> bool {
        let [a, b, c] = maps else { return false };
        if [a, b, c].iter().any(|m| m.results.len() != 2 || m.syms != 0) {
            return false;
        }
        let (m, n, k) = (&c.results[0], &c.results[1], &a.results[1]);
        let dims = [m, n, k].iter().filter_map(|e| if let AffineExpr::Dim(d) = e { Some(*d + 1) } else { None }).max().unwrap_or(0);
        [(a, [m, k]), (b, [k, n]), (c, [m, n])].iter().all(|(map, want)| map.dims == dims && map.results.iter().zip(want).all(|(x, y)| x == *y))
    }
}

pub struct PrepareVectorToMma;

#[crate::patterns]
impl PrepareVectorToMma {
    #[rewrite(vector::ContractionOp)]
    fn prepare_contract_to_gpu_mma<'a>(rw: &mut Rw<'_, 'a>, op: OpId, c: vector::ContractionOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(Attribute::Array(iters)) = b[op].get("iterator_types") else { return false };
        let kinds: Vec<String> = iters.iter().map(|a| format!("{a}")).collect();
        if kinds.len() != 3 || !kinds[0].contains("parallel") || !kinds[1].contains("parallel") || !kinds[2].contains("reduction") {
            return false;
        }
        let Some(Attribute::Array(maps)) = b[op].get("indexing_maps") else { return false };
        let Some(maps) = maps.iter().map(|m| AffineMap::try_from(m).ok()).collect::<Option<Vec<AffineMap>>>() else { return false };
        let pairs: Option<Vec<[u32; 2]>> = maps
            .iter()
            .map(|m| match (m.dims, m.syms, m.results.as_slice()) {
                (3, 0, [AffineExpr::Dim(x), AffineExpr::Dim(y)]) => Some([*x, *y]),
                _ => None,
            })
            .collect();
        let Some(pairs) = pairs else { return false };
        let (m, n, k) = (0, 1, 2);
        let is = |want: [[u32; 2]; 3]| pairs.as_slice() == want.as_slice();
        let (swap, t_lhs, t_rhs) = if is([[m, k], [k, n], [m, n]]) {
            return false;
        } else if is([[m, k], [n, k], [m, n]]) {
            (false, false, true)
        } else if is([[k, m], [k, n], [m, n]]) {
            (false, true, false)
        } else if is([[k, m], [n, k], [m, n]]) {
            (false, true, true)
        } else if is([[m, k], [k, n], [n, m]]) {
            (true, true, true)
        } else if is([[m, k], [n, k], [n, m]]) {
            (true, false, true)
        } else if is([[k, m], [k, n], [n, m]]) {
            (true, true, false)
        } else if is([[k, m], [n, k], [n, m]]) {
            (true, false, false)
        } else {
            return false;
        };
        let ops = b[op].operands();
        let (mut lhs, mut rhs, acc) = (ops[0], ops[1], ops[2]);
        rw.set_before(op);
        if swap {
            core::mem::swap(&mut lhs, &mut rhs);
        }
        let transpose = |rw: &mut Rw<'_, '_>, v: ValueId| {
            let Some(d) = vector_shape(&rw.body[v].ty) else { return v };
            let Type::Shaped(s) = rw.body[v].ty.clone() else { return v };
            let t = shaped(ShapedKind::Vector, &[d[1], d[0]], (*s.elem).clone());
            rw.put(vector::TransposeOp { vector: v, permutation: Attribute::dense_i64(&[1, 0]), vector_ty: rw.body[v].ty.clone(), result: t, ..Default::default() })
        };
        if t_rhs {
            rhs = transpose(rw, rhs);
        }
        if t_lhs {
            lhs = transpose(rw, lhs);
        }
        let row = |rs: [u32; 2]| Attribute::from(&AffineMap { dims: 3, syms: 0, results: rs.iter().map(|d| AffineExpr::Dim(*d)).collect() });
        let (lhs_ty, rhs_ty) = (rw.body[lhs].ty.clone(), rw.body[rhs].ty.clone());
        let indexing_maps = Attribute::Array(vec![row([m, k]), row([k, n]), row([m, n])]);
        rw.replace_by(op, vector::ContractionOp { lhs, rhs, acc, indexing_maps, lhs_ty, rhs_ty, ..c });
        true
    }

    #[rewrite(vector::TransposeOp)]
    fn combine_transfer_read_op_transpose<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let mut source = b[op].operands()[0];
        let res_ty = b[b[op].results[0]].ty.clone();
        let ext = Ext::of(b, source);
        let mut read_ty = res_ty.clone();
        if let Some(e) = &ext {
            source = e.input();
            let Type::Shaped(s) = &b[source].ty else { return false };
            read_ty = res_ty.with_element((*s.elem).clone());
        }
        let Some(read) = b.def_of::<vector::TransferReadOp>(source) else { return false };
        let Some(map) = b.affine_map(read, "permutation_map") else { return false };
        if map.results.is_empty() {
            return false;
        }
        let (_, _, _, mask) = b.xfer_parts(read);
        if mask.is_some() || b.xfer_out_of_bounds(read) {
            return false;
        }
        let perm = b.dense_i64(op, "permutation");
        let pmap = AffineMap { dims: perm.len() as u32, syms: 0, results: perm.iter().map(|p| AffineExpr::Dim(*p as u32)).collect() };
        let new_map = pmap.compose(&map);
        let Some(old) = b[read].typed::<vector::TransferReadOp>().cloned() else { return false };
        rw.set_before(op);
        let mut r = rw.put(vector::TransferReadOp { permutation_map: Attribute::from(&new_map), vector: read_ty.clone(), ..old });
        if let Some(e) = ext {
            let o = rw.emit_box(e.with(r, read_ty, res_ty));
            r = rw.body[o].results[0];
        }
        rw.replace_op(op, &[r]);
        true
    }
}

impl PrepareVectorToMma {
    pub fn promote_allocas(body: &mut crate::Body<'_>, root: OpId) {
        let mut allocas = Vec::new();
        body.walk(root, &mut |o| allocas.push(o));
        let allocas: Vec<OpId> = allocas.into_iter().filter(|o| body[*o].is::<memref::AllocaOp>() && memref_of(&body[body[*o].results[0]].ty).is_some() && !VectorToXegpu::shared_memory(&body[body[*o].results[0]].ty)).collect();
        for a in allocas {
            let r = body[a].results[0];
            Self::to_slm(body, r);
        }
    }

    fn to_slm(body: &mut crate::Body<'_>, v: ValueId) {
        let ty = body[v].ty.clone();
        let Type::Shaped(mut s) = ty else { return };
        if s.kind != ShapedKind::MemRef || VectorToXegpu::shared_memory(&body[v].ty) {
            return;
        }
        let space = Attribute::Int { lit: "3".into(), ty: None };
        match s.memory_space().is_some() {
            true => {
                if let Some(last) = s.extras.last_mut() {
                    *last = space;
                }
            }
            false => s.extras.push(space),
        }
        body[v].ty = Type::Shaped(s);
        let mut users: Vec<OpId> = body[v].uses.iter().map(|u| u.op).collect();
        users.dedup();
        for u in users {
            if !body.is_memory_effect_free(u) {
                continue;
            }
            let results = body[u].results.clone();
            if results.iter().any(|r| matches!(&body[*r].ty, Type::Shaped(s) if s.kind == ShapedKind::MemRef)) {
                for r in results {
                    Self::to_slm(body, r);
                }
            }
        }
    }
}

/// An extension of a transfer read's elements
enum Ext<'a> {
    S(arith::ExtSI<'a>),
    U(arith::ExtUI<'a>),
    F(arith::ExtF<'a>),
}

impl<'a> Ext<'a> {
    fn of(b: &crate::Body<'a>, v: ValueId) -> Option<Self> {
        let d = b.def_op(v)?;
        let o = &b[d];
        o.typed::<arith::ExtSI>().cloned().map(Ext::S).or_else(|| o.typed::<arith::ExtUI>().cloned().map(Ext::U)).or_else(|| o.typed::<arith::ExtF>().cloned().map(Ext::F))
    }

    fn input(&self) -> ValueId {
        match self {
            Ext::S(e) => e.input,
            Ext::U(e) => e.input,
            Ext::F(e) => e.input,
        }
    }

    /// The same extension of `input`, an `in_ty`, to an `out`
    fn with(self, input: ValueId, in_ty: Type<'a>, out: Type<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a> {
        use alloc::boxed::Box;
        match self {
            Ext::S(e) => Box::new(arith::ExtSI { input, in_ty, out, ..e }),
            Ext::U(e) => Box::new(arith::ExtUI { input, in_ty, out, ..e }),
            Ext::F(e) => Box::new(arith::ExtF { input, in_ty, out, ..e }),
        }
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/vector/convert_vector_to_xegpu.rs, to port onto SSA<O> ----

use crate::{pass, Body, GreedyConfig, OpId, PrepareVectorToMma, VectorToXegpu};

#[pass("convert-vector-to-xegpu")]
pub struct ConvertVectorToXegpu;

impl crate::Run for ConvertVectorToXegpu {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), mlirformat::Error> {
        PrepareVectorToMma::promote_allocas(body, op);
        let mut set = crate::PatternSet::default();
        VectorToXegpu::patterns(&mut set);
        PrepareVectorToMma::patterns(&mut set);
        for r in body[op].regions() {
            body.apply_greedily(r, &set, &GreedyConfig::default());
        }
        Ok(())
    }
}
