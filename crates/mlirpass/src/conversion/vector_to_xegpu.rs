//! `convert-vector-to-xegpu` (upstream `VectorToXeGPU.cpp`): vector transfers, loads, stores,
//! gathers, scatters and row-major matmul contractions as xegpu ops (block reads and writes where
//! the `gpu.module`'s xevm target has them, gathers and scatters otherwise, matrix ops on shared
//! local memory); `PrepareVectorToMma`'s contraction and transpose canonicalizations with them,
//! and allocas promoted to shared local memory first

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{AffineExpr, AffineMap, Attribute, Const, Contains, Dim, OpId, Scalar, Shaped, ShapedKind, Type, ValueId, SSA};
use mlirformat::{arith, gpu, memref, vector, xegpu, Ofr, Read};
use moremath::Executor;

use crate::analysis::{has_no_effect, MemrefLayout};
use crate::dialects::{const_index, ofr_dropped, ofr_parts, ofr_split, ofr_subview_type, subview, value_of, SliceRegistry};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// The ops the patterns look at or make
pub(crate) trait XegpuConvRegistry<'a>:
    SliceRegistry<'a>
    + Contains<vector::TransferReadOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<vector::LoadOp<'a>> + Contains<vector::StoreOp<'a>> + Contains<vector::GatherOp<'a>> + Contains<vector::ScatterOp<'a>> + Contains<vector::ContractionOp<'a>> + Contains<vector::TransposeOp<'a>> + Contains<vector::StepOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::ShapeCastOp<'a>> + Contains<vector::ConstantMaskOp<'a>>
    + Contains<xegpu::CreateMemDescOp<'a>> + Contains<xegpu::CreateNdDescOp<'a>> + Contains<xegpu::LoadNdOp<'a>> + Contains<xegpu::StoreNdOp<'a>> + Contains<xegpu::LoadGatherOp<'a>> + Contains<xegpu::StoreScatterOp<'a>> + Contains<xegpu::LoadMatrixOp<'a>> + Contains<xegpu::StoreMatrixOp<'a>> + Contains<xegpu::DpasOp<'a>>
    + Contains<memref::ExtractStridedMetadataOp<'a>> + Contains<memref::ExtractAlignedPointerAsIndexOp<'a>> + Contains<memref::AllocaOp<'a>>
    + Contains<arith::MulI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::Select<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::ExtF<'a>>
    + Contains<gpu::GPUModuleOp<'a>>
{
}

impl<'a, O> XegpuConvRegistry<'a> for O where
    O: SliceRegistry<'a>
        + Contains<vector::TransferReadOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<vector::LoadOp<'a>> + Contains<vector::StoreOp<'a>> + Contains<vector::GatherOp<'a>> + Contains<vector::ScatterOp<'a>> + Contains<vector::ContractionOp<'a>> + Contains<vector::TransposeOp<'a>> + Contains<vector::StepOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::ShapeCastOp<'a>> + Contains<vector::ConstantMaskOp<'a>>
        + Contains<xegpu::CreateMemDescOp<'a>> + Contains<xegpu::CreateNdDescOp<'a>> + Contains<xegpu::LoadNdOp<'a>> + Contains<xegpu::StoreNdOp<'a>> + Contains<xegpu::LoadGatherOp<'a>> + Contains<xegpu::StoreScatterOp<'a>> + Contains<xegpu::LoadMatrixOp<'a>> + Contains<xegpu::StoreMatrixOp<'a>> + Contains<xegpu::DpasOp<'a>>
        + Contains<memref::ExtractStridedMetadataOp<'a>> + Contains<memref::ExtractAlignedPointerAsIndexOp<'a>> + Contains<memref::AllocaOp<'a>>
        + Contains<arith::MulI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::Select<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::ExtF<'a>>
        + Contains<gpu::GPUModuleOp<'a>>
{
}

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
    Type::Shaped(Box::new(Shaped { kind, shape: Some(shape.iter().map(|&n| if n == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(n) }).collect()), elem: elem.into(), extras: Vec::new() }))
}

/// A type of xegpu's from its text
fn type_of<'a>(text: &str) -> Option<Type<'a>> {
    <Type<'_> as Read<'_>>::from_text(text).ok().map(|t| mlircontext::IntoStatic::into_static(t))
}

fn tensor_desc<'a>(shape: &[i64], elem: &Type<'_>, boundary_check: bool) -> Option<Type<'a>> {
    let dims: String = shape.iter().map(|d| format!("{d}x")).collect();
    let enc = if boundary_check { String::new() } else { String::from(", #xegpu.block_tdesc_attr<boundary_check = false>") };
    type_of(&format!("!xegpu.tensor_desc<{dims}{elem}{enc}>"))
}

/// A transfer op read apart
struct Xfer<'a> {
    read: bool,
    base: ValueId,
    indices: Vec<ValueId>,
    /// The padding of a read, the value of a write
    value: ValueId,
    mask: Option<ValueId>,
    vt: Type<'a>,
    map: AffineMap,
    in_bounds: Vec<bool>,
}

impl<'a> Xfer<'a> {
    fn of<O: XegpuConvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Self> {
        let (read, base, indices, value, mask, vt, map, ib) = if let Some(r) = ssa.get::<vector::TransferReadOp<'a>>(op) {
            let p = vector::TransferReadOp::parts(ssa, op);
            (true, p.base, p.indices, p.padding, p.mask.first().copied(), p.vector, r.permutation_map.clone(), r.in_bounds.clone())
        } else if let Some(w) = ssa.get::<vector::TransferWriteOp<'a>>(op) {
            let p = vector::TransferWriteOp::parts(ssa, op);
            (false, p.base, p.indices, p.value_to_store, p.mask.first().copied(), p.value_to_store_ty, w.permutation_map.clone(), w.in_bounds.clone())
        } else {
            return None;
        };
        let in_bounds = match ib {
            Attribute::Array(a) => a.iter().map(|x| matches!(x, Attribute::Bool(true))).collect(),
            _ => Vec::new(),
        };
        Some(Self { read, base, indices, value, mask, vt, map: AffineMap::try_from(&map).ok()?, in_bounds })
    }

    /// A dim not in bounds that is not broadcast (`hasOutOfBoundsDim`)
    fn out_of_bounds(&self) -> bool {
        self.map.results.iter().enumerate().any(|(i, e)| !matches!(e, AffineExpr::Const(0)) && !self.in_bounds.get(i).copied().unwrap_or(false))
    }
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

fn permute_strides(m: &AffineMap, strides: &[ValueId]) -> Vec<ValueId> {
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
    perm.iter().filter_map(|&p| strides.get(p as usize).copied()).collect()
}

fn shared_memory(t: &Type<'_>) -> bool {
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

fn row_major_matmul(maps: &[AffineMap]) -> bool {
    let [a, b, c] = maps else { return false };
    if [a, b, c].iter().any(|m| m.results.len() != 2 || m.syms != 0) {
        return false;
    }
    let (m, n, k) = (&c.results[0], &c.results[1], &a.results[1]);
    let dims = [m, n, k].iter().filter_map(|e| if let AffineExpr::Dim(d) = e { Some(*d + 1) } else { None }).max().unwrap_or(0);
    [(a, [m, k]), (b, [k, n]), (c, [m, n])].iter().all(|(map, want)| map.dims == dims && map.results.iter().zip(want).all(|(x, y)| x == *y))
}

/// What the patterns build with, at the rewriter's insertion point
struct B<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: XegpuConvRegistry<'a>> B<'_, '_, 'a, O> {
    fn ssa(&self) -> &SSA<'a, O> {
        self.rw.ssa()
    }

    fn ty(&self, v: ValueId) -> Type<'a> {
        self.ssa().value_type(v).clone()
    }

    fn splat_to(&mut self, v: ValueId, vector: Type<'a>) -> ValueId {
        let source_ty = self.ty(v);
        self.rw.put(vector::BroadcastOp::default(), vector::BroadcastOp::state(vector::BroadcastOpParts { source: v, source_ty, vector }, Vec::new(), None))
    }

    fn ofr_of(&self, v: ValueId) -> Ofr {
        const_index(self.ssa(), v).map_or(Ofr::V(v), Ofr::C)
    }

    fn muli(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn addi(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn index_cast_i64(&mut self, v: ValueId) -> ValueId {
        let in_ty = self.ty(v);
        self.rw.put(arith::IndexCast::default(), arith::IndexCast::state(arith::IndexCastParts { input: v, in_ty, out: Type::int(64) }, Vec::new(), None))
    }

    fn aligned_pointer(&mut self, m: ValueId) -> ValueId {
        let source_ty = self.ty(m);
        self.rw.put(memref::ExtractAlignedPointerAsIndexOp::default(), memref::ExtractAlignedPointerAsIndexOp::state(memref::ExtractAlignedPointerAsIndexOpParts { source: m, source_ty, aligned_pointer: Type::Index }, Vec::new(), None))
    }

    /// `memref.extract_strided_metadata` of `m`: base, offset, sizes, strides
    fn strided_metadata(&mut self, m: ValueId) -> Option<(ValueId, ValueId, Vec<ValueId>, Vec<ValueId>)> {
        let source_ty = self.ty(m);
        let s = memref_of(&source_ty)?.clone();
        let rank = s.shape.as_ref().map_or(0, Vec::len);
        let base = Type::Shaped(Box::new(Shaped { shape: Some(Vec::new()), extras: s.memory_space().cloned().into_iter().collect(), ..s.clone() }));
        let parts = memref::ExtractStridedMetadataOpParts { source: m, source_ty, base_buffer: base, offset: Type::Index, sizes: vec![Type::Index; rank], strides: vec![Type::Index; rank] };
        let o = self.rw.create(memref::ExtractStridedMetadataOp::default(), memref::ExtractStridedMetadataOp::state(parts, Vec::new(), None));
        let r: Vec<ValueId> = self.ssa().results(o).to_vec();
        Some((r[0], r[1], r[2..2 + rank].to_vec(), r[2 + rank..].to_vec()))
    }

    fn mem_desc(&mut self, base: ValueId) -> Option<ValueId> {
        let source_ty = self.ty(base);
        let s = memref_of(&source_ty)?.clone();
        let dims: String = s.dims()?.iter().map(|d| format!("{d}x")).collect();
        let mem_desc = type_of(&format!("!xegpu.mem_desc<{dims}{}>", s.elem))?;
        Some(self.rw.put(xegpu::CreateMemDescOp::default(), xegpu::CreateMemDescOp::state(xegpu::CreateMemDescOpParts { source: base, source_ty, mem_desc }, Vec::new(), None)))
    }

    /// The memref's strides and offset as values, constants where its layout has them
    fn memref_meta(&mut self, base: ValueId) -> Option<(Vec<ValueId>, ValueId)> {
        let s = memref_of(&self.ty(base))?.clone();
        let mut strides = Vec::new();
        let mut offset = None;
        if s.shape.as_ref().is_some_and(|sh| sh.iter().all(|d| matches!(d, Dim::Static(_)))) {
            let (st, off) = s.strides_and_offset()?;
            if !st.contains(&Dim::DYNAMIC) {
                strides = st.iter().map(|&x| value_of(self.rw, Ofr::C(x))).collect();
            }
            if off != Dim::DYNAMIC {
                offset = Some(value_of(self.rw, Ofr::C(off)));
            }
        }
        if strides.is_empty() || offset.is_none() {
            let (_, off, _, st) = self.strided_metadata(base)?;
            if strides.is_empty() {
                strides = st;
            }
            offset = offset.or(Some(off));
        }
        Some((strides, offset?))
    }

    /// The flat offset of each element of the transfer
    fn transfer_offsets(&mut self, x: &Xfer<'a>, strides: &[ValueId], mut base: ValueId) -> Option<ValueId> {
        let shape = vector_shape(&x.vt)?;
        let permuted = permute_strides(&x.map, strides);
        let steps: Vec<ValueId> = shape.iter().map(|&d| self.rw.put(vector::StepOp::default(), vector::StepOp::state(vector::StepOpParts { result: shaped(ShapedKind::Vector, &[d], Type::Index) }, Vec::new(), None))).collect();
        let (mr, vr) = (permuted.len(), shape.len());
        if mr < vr {
            return None;
        }
        let mut muls = Vec::new();
        for i in 0..vr {
            let ty = self.ty(steps[i]);
            let b = self.splat_to(permuted[mr - vr + i], ty);
            muls.push(self.muli(steps[i], b));
        }
        let full = shaped(ShapedKind::Vector, &shape, Type::Index);
        let mut bcast = Vec::new();
        for (i, m) in muls.into_iter().enumerate() {
            let mut unit = vec![1; vr];
            unit[i] = shape[i];
            let source_ty = self.ty(m);
            let c = self.rw.put(vector::ShapeCastOp::default(), vector::ShapeCastOp::state(vector::ShapeCastOpParts { source: m, source_ty, result: shaped(ShapedKind::Vector, &unit, Type::Index) }, Vec::new(), None));
            bcast.push(self.splat_to(c, full.clone()));
        }
        let mut local = bcast[0];
        for b in &bcast[1..] {
            local = self.addi(local, *b);
        }
        for (i, idx) in x.indices.iter().enumerate() {
            let c = self.muli(*idx, *strides.get(i)?);
            base = self.addi(base, c);
        }
        let b = self.splat_to(base, full);
        Some(self.addi(b, local))
    }

    fn gather_offsets(&mut self, offsets: &[ValueId], indices: ValueId, strides: &[ValueId], mut base: ValueId) -> Option<ValueId> {
        for (o, s) in offsets.iter().zip(strides) {
            let c = self.muli(*o, *s);
            base = self.addi(base, c);
        }
        let ity = self.ty(indices);
        let sv = self.splat_to(*strides.last()?, ity.clone());
        let si = self.muli(sv, indices);
        let shape = vector_shape(&ity).unwrap_or_default();
        let bv = self.splat_to(base, shaped(ShapedKind::Vector, &shape, Type::Index));
        Some(self.addi(bv, si))
    }

    fn index_ptr(&mut self, base: ValueId) -> ValueId {
        let p = self.aligned_pointer(base);
        self.index_cast_i64(p)
    }

    /// `m` as a memref of rank `rank` (a subview of its trailing dims), with the offsets left
    fn to_rank(&mut self, m: ValueId, offsets: Vec<Ofr>, rank: usize) -> Option<(ValueId, Vec<Ofr>)> {
        let s = memref_of(&self.ty(m))?.clone();
        let shape = s.dims()?;
        if shape.len() <= rank {
            return Some((m, offsets));
        }
        let combined = shape.len() - rank;
        let (_, _, sizes_v, _) = self.strided_metadata(m)?;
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
        let v = subview(self.rw, m, &[offs, sizes, strides], ty);
        Some((v, offsets[combined..].to_vec()))
    }

    fn nd_desc(&mut self, tensor_desc: Type<'a>, src: ValueId) -> Option<ValueId> {
        let source_ty = self.ty(src);
        let s = memref_of(&source_ty)?.clone();
        let (strides, offset) = s.strides_and_offset()?;
        let static_shape = s.shape.as_ref()?.iter().all(|d| matches!(d, Dim::Static(_)));
        if static_shape && offset != Dim::DYNAMIC && !strides.contains(&Dim::DYNAMIC) {
            let parts = xegpu::CreateNdDescOpParts { source: src, shape: Vec::new(), strides: Vec::new(), source_ty, shape_ty: Type::Index, strides_ty: Type::Index, tensor_desc };
            return Some(self.rw.put(xegpu::CreateNdDescOp::default(), xegpu::CreateNdDescOp::state(parts, Vec::new(), None)));
        }
        let (base, off, sizes_v, strides_v) = self.strided_metadata(src)?;
        let ptr = self.aligned_pointer(base);
        let size = value_of(self.rw, Ofr::C(i64::from(s.elem.bit_width()? / 8)));
        let bytes = self.muli(off, size);
        let addr = self.addi(ptr, bytes);
        let addr = self.index_cast_i64(addr);
        let constify = |b: &Self, vals: &[ValueId], statics: &[i64]| -> Vec<Ofr> { vals.iter().zip(statics).map(|(v, s)| if *s != Dim::DYNAMIC { Ofr::C(*s) } else { b.ofr_of(*v) }).collect() };
        let shape = s.dims()?;
        let sizes = constify(self, &sizes_v, &shape);
        let strides = constify(self, &strides_v, &strides);
        let ((sv, cs), (tv, ct)) = (ofr_parts(&sizes), ofr_parts(&strides));
        let source_ty = self.ty(addr);
        let parts = xegpu::CreateNdDescOpParts { source: addr, shape: sv, strides: tv, source_ty, shape_ty: Type::Index, strides_ty: Type::Index, tensor_desc };
        Some(self.rw.put(xegpu::CreateNdDescOp { const_shape: Some(cs), const_strides: Some(ct) }, xegpu::CreateNdDescOp::state(parts, Vec::new(), None)))
    }

    fn load_nd(&mut self, d: ValueId, offs: &[Ofr], value: Type<'a>) -> ValueId {
        let (statics, dy) = ofr_split(offs);
        let tensor_desc_ty = self.ty(d);
        let parts = xegpu::LoadNdOpParts { tensor_desc: d, offsets: dy, tensor_desc_ty, offsets_ty: Type::Index, value };
        self.rw.put(xegpu::LoadNdOp { const_offsets: Attribute::dense_i64(&statics), ..Default::default() }, xegpu::LoadNdOp::state(parts, Vec::new(), None))
    }

    fn store_nd(&mut self, value: ValueId, d: ValueId, offs: &[Ofr]) {
        let (statics, dy) = ofr_split(offs);
        let (value_ty, tensor_desc_ty) = (self.ty(value), self.ty(d));
        let parts = xegpu::StoreNdOpParts { value, tensor_desc: d, offsets: dy, value_ty, tensor_desc_ty, offsets_ty: Type::Index };
        self.rw.create(xegpu::StoreNdOp { const_offsets: Attribute::dense_i64(&statics), ..Default::default() }, xegpu::StoreNdOp::state(parts, Vec::new(), None));
    }

    fn load_gather(&mut self, source: ValueId, offsets: ValueId, mask: ValueId, value: Type<'a>) -> ValueId {
        let (source_ty, offsets_ty, mask_ty) = (self.ty(source), self.ty(offsets), self.ty(mask));
        let parts = xegpu::LoadGatherOpParts { source, offsets, mask, source_ty, offsets_ty, mask_ty, value };
        self.rw.put(xegpu::LoadGatherOp::default(), xegpu::LoadGatherOp::state(parts, Vec::new(), None))
    }

    fn store_scatter(&mut self, value: ValueId, dest: ValueId, offsets: ValueId, mask: ValueId) {
        let (value_ty, dest_ty, offsets_ty, mask_ty) = (self.ty(value), self.ty(dest), self.ty(offsets), self.ty(mask));
        let parts = xegpu::StoreScatterOpParts { value, dest, offsets, mask, value_ty, dest_ty, offsets_ty, mask_ty };
        self.rw.create(xegpu::StoreScatterOp::default(), xegpu::StoreScatterOp::state(parts, Vec::new(), None));
    }

    /// A transfer as a gather or a scatter of its flat offsets (`lowerToScatteredLoadOp` /
    /// `lowerToScatteredStoreOp`)
    fn scattered(&mut self, op: OpId, x: &Xfer<'a>) -> bool {
        let Some(shape) = vector_shape(&x.vt) else { return false };
        self.rw.set_before(op);
        let Some((strides, offset)) = self.memref_meta(x.base) else { return false };
        let Some(offsets) = self.transfer_offsets(x, &strides, offset) else { return false };
        let flat = self.index_ptr(x.base);
        let mask = self.rw.put(vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&shape) }, vector::ConstantMaskOp::state(vector::ConstantMaskOpParts { result: shaped(ShapedKind::Vector, &shape, Type::int(1)) }, Vec::new(), None));
        if x.read {
            let r = self.load_gather(flat, offsets, mask, x.vt.clone());
            self.rw.replace_op(op, &[r]);
        } else {
            self.store_scatter(x.value, flat, offsets, mask);
            self.rw.erase_op(op);
        }
        true
    }

    fn nd_source(&mut self, base: ValueId, indices: &[ValueId], desc: Type<'a>, rank: usize) -> Option<(ValueId, Vec<Ofr>)> {
        let offs: Vec<Ofr> = indices.iter().map(|v| self.ofr_of(*v)).collect();
        let (src, offs) = self.to_rank(base, offs, rank)?;
        let d = self.nd_desc(desc, src)?;
        Some((d, offs))
    }

    fn zero_constant(&self, v: ValueId) -> bool {
        let ssa = self.ssa();
        let Some(c) = ssa.defining_op(v).and_then(|d| ssa.get::<arith::Constant<'a>>(d)) else { return false };
        let Ok(c) = Const::try_from(&c.value) else { return false };
        !c.elements
            && match c.values.first() {
                Some(Scalar::Int(i)) => i.is_zero(),
                Some(Scalar::Float(f)) => f.is_zero(),
                _ => false,
            }
    }

    /// Whether `op` is in a `gpu.module` whose xevm target is a chip of block reads and writes
    fn block_io(&self, op: OpId) -> bool {
        let ssa = self.ssa();
        let mut at = ssa.parent_op(op);
        while let Some(o) = at.filter(|o| !ssa.is::<gpu::GPUModuleOp<'a>>(*o)) {
            at = ssa.parent_op(o);
        }
        let Some(Some(Attribute::Array(ts))) = at.and_then(|m| ssa.get::<gpu::GPUModuleOp<'a>>(m)).map(|m| m.targets.clone()) else { return false };
        // the first xevm target's chip (`#xevm.target<.. chip = "pvc" ..>`)
        let chip = ts.iter().find_map(|t| match t {
            Attribute::Extended { ext, .. } if ext.name == "xevm.target" => {
                let body = ext.body.as_deref().unwrap_or("");
                Some(["pvc", "bmg", "cri"].iter().any(|c| body.contains(&format!("chip = \"{c}\""))))
            }
            _ => None,
        });
        chip == Some(true)
    }

    fn transfer_ok(&self, x: &Xfer<'a>) -> bool {
        if x.mask.is_some() {
            return false;
        }
        let bt = self.ty(x.base);
        let Some(s) = memref_of(&bt) else { return false };
        if !s.strides_and_offset().is_some_and(|(st, _)| st.last() == Some(&1)) {
            return false;
        }
        let Some(shape) = vector_shape(&x.vt) else { return false };
        let rank = shape.len() as u32;
        if rank == 0 || (x.out_of_bounds() && rank < 2) {
            return false;
        }
        projected_permutation(&x.map) && x.map.results.iter().rev().take(rank as usize).all(|e| matches!(e, AffineExpr::Dim(d) if *d >= x.map.dims.saturating_sub(rank)))
    }

    fn transpose(&mut self, v: ValueId, perm: &[i64], result: Type<'a>) -> ValueId {
        let vector_ty = self.ty(v);
        self.rw.put(vector::TransposeOp { permutation: Attribute::dense_i64(perm) }, vector::TransposeOp::state(vector::TransposeOpParts { vector: v, vector_ty, result }, Vec::new(), None))
    }
}

/// Which lowering a pattern is
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    TransferRead,
    TransferWrite,
    Load,
    Store,
    Gather,
    Scatter,
    Contraction,
    PrepareContract,
    CombineReadTranspose,
}

/// A lowering, as a type
pub trait Lowering {
    const KIND: Kind;
    const NAME: &'static str;
}

macro_rules! lowering {
    ($($t:ident, $k:ident;)*) => {$(
        #[doc = concat!("`", stringify!($t), "`")]
        pub struct $t;

        impl Lowering for $t {
            const KIND: Kind = Kind::$k;
            const NAME: &'static str = stringify!($t);
        }
    )*};
}

lowering! {
    TransferReadLowering, TransferRead;
    TransferWriteLowering, TransferWrite;
    LoadLowering, Load;
    StoreLowering, Store;
    GatherLowering, Gather;
    ScatterLowering, Scatter;
    ContractionLowering, Contraction;
    PrepareContractToGPUMMA, PrepareContract;
    CombineTransferReadOpTranspose, CombineReadTranspose;
}

fn transfer_read<'a, O: XegpuConvRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let Some(x) = Xfer::of(b.ssa(), op) else { return false };
    if !b.transfer_ok(&x) {
        return false;
    }
    let oob = x.out_of_bounds();
    let Some(shape) = vector_shape(&x.vt) else { return false };
    let mt = b.ty(x.base);
    if shared_memory(&mt) {
        if !matches!(shape.len(), 1 | 2) || !minor_identity(&x.map) || oob {
            return false;
        }
        b.rw.set_before(op);
        let Some(md) = b.mem_desc(x.base) else { return false };
        let offs: Vec<Ofr> = x.indices.iter().map(|v| b.ofr_of(*v)).collect();
        let (statics, dy) = ofr_split(&offs);
        let mem_desc_ty = b.ty(md);
        let parts = xegpu::LoadMatrixOpParts { mem_desc: md, offsets: dy, mem_desc_ty, offsets_ty: Type::Index, res: x.vt.clone() };
        let r = b.rw.put(xegpu::LoadMatrixOp { const_offsets: Attribute::dense_i64(&statics), ..Default::default() }, xegpu::LoadMatrixOp::state(parts, Vec::new(), None));
        b.rw.replace_op(op, &[r]);
        return true;
    }
    if !b.block_io(op) || shape.len() > 2 {
        return !oob && b.scattered(op, &x);
    }
    if shape.len() == 1 && !oob {
        return b.scattered(op, &x);
    }
    if !store_load_ok(&x.vt, &mt) || (oob && !b.zero_constant(x.value)) {
        return false;
    }
    let n = x.map.dims;
    let transpose = x.map.results.len() == 2 && n >= 2 && x.map.results[0] == AffineExpr::Dim(n - 1) && x.map.results[1] == AffineExpr::Dim(n - 2);
    let Type::Shaped(s) = &x.vt else { return false };
    let elem = (*s.elem).clone();
    let mut dshape = shape.clone();
    let loaded = if transpose {
        let r = dshape.len();
        dshape.swap(r - 1, r - 2);
        shaped(ShapedKind::Vector, &dshape, elem.clone())
    } else {
        x.vt.clone()
    };
    let Some(desc) = tensor_desc(&dshape, &elem, oob) else { return false };
    b.rw.set_before(op);
    let Some((d, offs)) = b.nd_source(x.base, &x.indices, desc, shape.len()) else { return false };
    let mut r = b.load_nd(d, &offs, loaded);
    if transpose {
        let perm: Vec<i64> = (0..x.map.results.len() as i64).rev().collect();
        r = b.transpose(r, &perm, x.vt.clone());
    }
    b.rw.replace_op(op, &[r]);
    true
}

fn transfer_write<'a, O: XegpuConvRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let Some(x) = Xfer::of(b.ssa(), op) else { return false };
    if !b.transfer_ok(&x) {
        return false;
    }
    let oob = x.out_of_bounds();
    let Some(shape) = vector_shape(&x.vt) else { return false };
    let mt = b.ty(x.base);
    if shared_memory(&mt) {
        if !matches!(shape.len(), 1 | 2) {
            return false;
        }
        b.rw.set_before(op);
        let Some(md) = b.mem_desc(x.base) else { return false };
        let offs: Vec<Ofr> = x.indices.iter().map(|v| b.ofr_of(*v)).collect();
        let (statics, dy) = ofr_split(&offs);
        let (data_ty, mem_desc_ty) = (b.ty(x.value), b.ty(md));
        let parts = xegpu::StoreMatrixOpParts { data: x.value, mem_desc: md, offsets: dy, data_ty, mem_desc_ty, offsets_ty: Type::Index };
        b.rw.create(xegpu::StoreMatrixOp { const_offsets: Attribute::dense_i64(&statics), ..Default::default() }, xegpu::StoreMatrixOp::state(parts, Vec::new(), None));
        b.rw.erase_op(op);
        return true;
    }
    if !b.block_io(op) || shape.len() > 2 {
        return !oob && b.scattered(op, &x);
    }
    if !store_load_ok(&x.vt, &mt) || !minor_identity(&x.map) {
        return false;
    }
    let Type::Shaped(s) = &x.vt else { return false };
    let Some(desc) = tensor_desc(&shape, &s.elem, oob) else { return false };
    b.rw.set_before(op);
    let Some((d, offs)) = b.nd_source(x.base, &x.indices, desc, shape.len()) else { return false };
    b.store_nd(x.value, d, &offs);
    b.rw.erase_op(op);
    true
}

fn load<'a, O: XegpuConvRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let p = vector::LoadOp::parts(b.ssa(), op);
    let Some(shape) = vector_shape(&p.result) else { return false };
    if !store_load_ok(&p.result, &p.base_ty) {
        return false;
    }
    let Type::Shaped(s) = &p.result else { return false };
    let Some(desc) = tensor_desc(&shape, &s.elem, shape.len() > 1) else { return false };
    b.rw.set_before(op);
    let Some((d, offs)) = b.nd_source(p.base, &p.indices, desc, shape.len()) else { return false };
    let r = b.load_nd(d, &offs, p.result.clone());
    b.rw.replace_op(op, &[r]);
    true
}

fn store<'a, O: XegpuConvRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let p = vector::StoreOp::parts(b.ssa(), op);
    let Some(shape) = vector_shape(&p.value_to_store_ty) else { return false };
    if !store_load_ok(&p.value_to_store_ty, &p.base_ty) {
        return false;
    }
    let Type::Shaped(s) = &p.value_to_store_ty else { return false };
    let Some(desc) = tensor_desc(&shape, &s.elem, shape.len() > 1) else { return false };
    b.rw.set_before(op);
    let Some((d, offs)) = b.nd_source(p.base, &p.indices, desc, shape.len()) else { return false };
    b.store_nd(p.value_to_store, d, &offs);
    b.rw.erase_op(op);
    true
}

fn gather<'a, O: XegpuConvRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let p = vector::GatherOp::parts(b.ssa(), op);
    if memref_of(&p.base_ty).is_none() {
        return false;
    }
    b.rw.set_before(op);
    let Some((strides, offset)) = b.memref_meta(p.base) else { return false };
    let Some(local) = b.gather_offsets(&p.offsets, p.indices, &strides, offset) else { return false };
    let flat = b.index_ptr(p.base);
    let g = b.load_gather(flat, local, p.mask, p.result.clone());
    let condition_ty = b.ty(p.mask);
    let r = b.rw.put(arith::Select::default(), arith::Select::state(arith::SelectParts { condition: p.mask, true_value: g, false_value: p.pass_thru, condition_ty, result: p.result }, Vec::new(), None));
    b.rw.replace_op(op, &[r]);
    true
}

fn scatter<'a, O: XegpuConvRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let p = vector::ScatterOp::parts(b.ssa(), op);
    if memref_of(&p.base_ty).is_none() {
        return false;
    }
    b.rw.set_before(op);
    let Some((strides, offset)) = b.memref_meta(p.base) else { return false };
    let Some(local) = b.gather_offsets(&p.offsets, p.indices, &strides, offset) else { return false };
    let flat = b.index_ptr(p.base);
    b.store_scatter(p.value_to_store, flat, local, p.mask);
    b.rw.erase_op(op);
    true
}

fn contraction_maps<'a, O: XegpuConvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<(vector::ContractionOp<'a>, Vec<AffineMap>)> {
    let c = ssa.get::<vector::ContractionOp<'a>>(op)?.clone();
    let Attribute::Array(maps) = &c.indexing_maps else { return None };
    let maps = maps.iter().map(|m| AffineMap::try_from(m).ok()).collect::<Option<Vec<AffineMap>>>()?;
    Some((c, maps))
}

fn contraction<'a, O: XegpuConvRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let Some((c, maps)) = contraction_maps(b.ssa(), op) else { return false };
    if c.kind.as_ref().is_some_and(|k| format!("{k}") != "#vector.kind<add>") {
        return false;
    }
    let p = vector::ContractionOp::parts(b.ssa(), op);
    if [&p.lhs_ty, &p.rhs_ty, &p.acc_ty].iter().any(|t| vector_shape(t).map(|s| s.len()) != Some(2)) || !row_major_matmul(&maps) {
        return false;
    }
    b.rw.set_before(op);
    let parts = xegpu::DpasOpParts { lhs: p.lhs, rhs: p.rhs, acc: vec![p.acc], lhs_ty: p.lhs_ty, rhs_ty: p.rhs_ty, acc_ty: vec![p.acc_ty], result: p.result };
    let r = b.rw.put(xegpu::DpasOp::default(), xegpu::DpasOp::state(parts, Vec::new(), None));
    b.rw.replace_op(op, &[r]);
    true
}

/// `PrepareContractToGPUMMA`: a matmul contraction of any operand layout one of row-major
/// `(m, k) x (k, n) -> (m, n)`, its operands transposed and swapped as that needs
fn prepare_contract<'a, O: XegpuConvRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let Some((c, maps)) = contraction_maps(b.ssa(), op) else { return false };
    let Attribute::Array(iters) = &c.iterator_types else { return false };
    let kinds: Vec<String> = iters.iter().map(|a| format!("{a}")).collect();
    if kinds.len() != 3 || !kinds[0].contains("parallel") || !kinds[1].contains("parallel") || !kinds[2].contains("reduction") {
        return false;
    }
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
    let p = vector::ContractionOp::parts(b.ssa(), op);
    let (mut lhs, mut rhs) = (p.lhs, p.rhs);
    b.rw.set_before(op);
    if swap {
        core::mem::swap(&mut lhs, &mut rhs);
    }
    let t2 = |b: &mut B<'_, '_, 'a, O>, v: ValueId| {
        let vt = b.ty(v);
        let (Some(d), Type::Shaped(s)) = (vector_shape(&vt), &vt) else { return v };
        let t = shaped(ShapedKind::Vector, &[d[1], d[0]], (*s.elem).clone());
        b.transpose(v, &[1, 0], t)
    };
    if t_rhs {
        rhs = t2(b, rhs);
    }
    if t_lhs {
        lhs = t2(b, lhs);
    }
    let row = |rs: [u32; 2]| Attribute::from(&AffineMap { dims: 3, syms: 0, results: rs.iter().map(|d| AffineExpr::Dim(*d)).collect() });
    let (lhs_ty, rhs_ty) = (b.ty(lhs), b.ty(rhs));
    let new = vector::ContractionOp { indexing_maps: Attribute::Array(vec![row([m, k]), row([k, n]), row([m, n])]), ..c };
    let parts = vector::ContractionOpParts { lhs, rhs, acc: p.acc, lhs_ty, rhs_ty, acc_ty: p.acc_ty, result: p.result };
    b.rw.replace_with(op, new, vector::ContractionOp::state(parts, Vec::new(), None));
    true
}

/// An extension of a transfer read's elements (`arith.extsi` / `extui` / `extf`)
#[derive(Clone, Copy)]
enum Ext {
    S,
    U,
    F,
}

/// `CombineTransferReadOpTranspose`: a transpose (through an extension) of an in-bounds unmasked
/// read one read of the composed permutation map
fn combine_read_transpose<'a, O: XegpuConvRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = b.ssa();
    let mut source = ssa.operand(op, 0);
    let res_ty = ssa.value_type(ssa.result(op, 0)).clone();
    let ext = ssa.defining_op(source).and_then(|d| {
        let k = if ssa.is::<arith::ExtSI<'a>>(d) { Ext::S } else if ssa.is::<arith::ExtUI<'a>>(d) { Ext::U } else if ssa.is::<arith::ExtF<'a>>(d) { Ext::F } else { return None };
        Some((k, d))
    });
    let mut read_ty = res_ty.clone();
    if let Some((_, d)) = ext {
        source = ssa.operand(d, 0);
        let Type::Shaped(s) = ssa.value_type(source) else { return false };
        read_ty = res_ty.with_element((*s.elem).clone());
    }
    let Some(read) = ssa.defining_op(source).filter(|r| ssa.is::<vector::TransferReadOp<'a>>(*r)) else { return false };
    let Some(x) = Xfer::of(ssa, read) else { return false };
    if x.map.results.is_empty() || x.mask.is_some() || x.out_of_bounds() {
        return false;
    }
    let perm = ssa.get::<vector::TransposeOp<'a>>(op).and_then(|t| t.permutation.dense_values()).unwrap_or_default();
    let pmap = AffineMap { dims: perm.len() as u32, syms: 0, results: perm.iter().map(|p| AffineExpr::Dim(*p as u32)).collect() };
    let new_map = pmap.compose(&x.map);
    let Some(old) = ssa.get::<vector::TransferReadOp<'a>>(read).cloned() else { return false };
    let p = vector::TransferReadOp::parts(ssa, read);
    b.rw.set_before(op);
    let parts = vector::TransferReadOpParts { vector: read_ty.clone(), ..p };
    let mut r = b.rw.put(vector::TransferReadOp { permutation_map: Attribute::from(&new_map), ..old }, vector::TransferReadOp::state(parts, Vec::new(), None));
    if let Some((k, d)) = ext {
        let (in_ty, out) = (read_ty, res_ty);
        let ssa = b.ssa();
        r = match k {
            Ext::S => {
                let e = ssa.get::<arith::ExtSI<'a>>(d).cloned().unwrap_or_default();
                b.rw.put(e, arith::ExtSI::state(arith::ExtSIParts { input: r, in_ty, out }, Vec::new(), None))
            }
            Ext::U => {
                let e = ssa.get::<arith::ExtUI<'a>>(d).cloned().unwrap_or_default();
                b.rw.put(e, arith::ExtUI::state(arith::ExtUIParts { input: r, in_ty, out }, Vec::new(), None))
            }
            Ext::F => {
                let e = ssa.get::<arith::ExtF<'a>>(d).cloned().unwrap_or_default();
                b.rw.put(e, arith::ExtF::state(arith::ExtFParts { input: r, in_ty, out }, Vec::new(), None))
            }
        };
    }
    b.rw.replace_op(op, &[r]);
    true
}

/// The pattern of lowering `L`
pub struct ToXegpu<L>(core::marker::PhantomData<L>);

impl<'a, O: XegpuConvRegistry<'a>, L: Lowering> Pattern<'a, O> for ToXegpu<L> {
    const NAME: &'static str = L::NAME;

    fn matches(op: &O) -> bool {
        match L::KIND {
            Kind::TransferRead => Contains::<vector::TransferReadOp<'a>>::as_op(op).is_some(),
            Kind::TransferWrite => Contains::<vector::TransferWriteOp<'a>>::as_op(op).is_some(),
            Kind::Load => Contains::<vector::LoadOp<'a>>::as_op(op).is_some(),
            Kind::Store => Contains::<vector::StoreOp<'a>>::as_op(op).is_some(),
            Kind::Gather => Contains::<vector::GatherOp<'a>>::as_op(op).is_some(),
            Kind::Scatter => Contains::<vector::ScatterOp<'a>>::as_op(op).is_some(),
            Kind::Contraction | Kind::PrepareContract => Contains::<vector::ContractionOp<'a>>::as_op(op).is_some(),
            Kind::CombineReadTranspose => Contains::<vector::TransposeOp<'a>>::as_op(op).is_some(),
        }
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = &mut B { rw };
        match L::KIND {
            Kind::TransferRead => transfer_read(b, op),
            Kind::TransferWrite => transfer_write(b, op),
            Kind::Load => load(b, op),
            Kind::Store => store(b, op),
            Kind::Gather => gather(b, op),
            Kind::Scatter => scatter(b, op),
            Kind::Contraction => contraction(b, op),
            Kind::PrepareContract => prepare_contract(b, op),
            Kind::CombineReadTranspose => combine_read_transpose(b, op),
        }
    }
}

/// Every pattern of the pass
pub type VectorToXegpuPatterns = (ToXegpu<TransferReadLowering>, (ToXegpu<TransferWriteLowering>, (ToXegpu<LoadLowering>, (ToXegpu<StoreLowering>, (ToXegpu<GatherLowering>, (ToXegpu<ScatterLowering>, (ToXegpu<ContractionLowering>, (ToXegpu<PrepareContractToGPUMMA>, (ToXegpu<CombineTransferReadOpTranspose>, ())))))))));

/// `v`, a memref, and the memrefs the effect-free ops using it make of it, in shared local memory
/// (address space 3)
fn to_slm<'a, O: XegpuConvRegistry<'a>>(ssa: &mut SSA<'a, O>, v: ValueId) {
    let Type::Shaped(mut s) = ssa.value_type(v).clone() else { return };
    if s.kind != ShapedKind::MemRef || shared_memory(ssa.value_type(v)) {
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
    ssa.set_value_type(v, Type::Shaped(s));
    let mut users: Vec<OpId> = ssa.uses(v).iter().map(|u| u.op).collect();
    users.dedup();
    for u in users {
        if !has_no_effect(ssa, u) {
            continue;
        }
        let results: Vec<ValueId> = ssa.results(u).to_vec();
        if results.iter().any(|r| matches!(ssa.value_type(*r), Type::Shaped(s) if s.kind == ShapedKind::MemRef)) {
            for r in results {
                to_slm(ssa, r);
            }
        }
    }
}

/// The ranked allocas not in shared local memory moved there (upstream
/// `promoteAllocasToSLM`)
fn promote_allocas<'a, O: XegpuConvRegistry<'a>>(ssa: &mut SSA<'a, O>, root: OpId) {
    let allocas: Vec<ValueId> = ssa
        .preorder(root)
        .into_iter()
        .filter(|o| ssa.is::<memref::AllocaOp<'a>>(*o))
        .map(|o| ssa.result(o, 0))
        .filter(|r| memref_of(ssa.value_type(*r)).is_some() && !shared_memory(ssa.value_type(*r)))
        .collect();
    for r in allocas {
        to_slm(ssa, r);
    }
}

/// `convert-vector-to-xegpu`
pub struct ConvertVectorToXegpu;

impl<'a, O: Rewrites<'a> + XegpuConvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertVectorToXegpu {
    const NAME: &'static str = "convert-vector-to-xegpu";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        promote_allocas(ssa, op);
        let patterns: Selection<'a, O, VectorToXegpuPatterns> = Selection::all();
        let _ = apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default());
        Ok(())
    }
}
