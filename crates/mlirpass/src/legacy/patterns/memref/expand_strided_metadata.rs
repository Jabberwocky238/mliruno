use crate::patterns::slice::ofr_mixed;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{Attribute, Dim, Shaped, ShapedKind, Type, arith};

use mlirformat::interfaces::types::Ofr;
use crate::{Body, Def, MemrefLayout, OpId, PatternSet, Rewriter, ValueId};
use mlirformat::{AffineExpr, AffineMap};
use mlirformat::memref;

fn memref<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Shaped<'a>> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some() => Some(s),
        _ => None,
    }
}

fn infer_map(e: AffineExpr) -> AffineMap {
    let (mut d, mut s) = (0, 0);
    e.walk(&mut |x| match x {
        AffineExpr::Dim(p) => d = d.max(p + 1),
        AffineExpr::Sym(p) => s = s.max(p + 1),
        _ => {}
    });
    AffineMap { dims: d, syms: s, results: vec![e] }
}

struct Metadata {
    base: ValueId,
    offset: Ofr,
    sizes: Vec<Ofr>,
    strides: Vec<Ofr>,
}

impl<'a> Rewriter<'_, 'a> {
    pub(crate) fn apply_expr(&mut self, e: AffineExpr, operands: &[Ofr]) -> Ofr {
        self.composed_folded_apply(infer_map(e), operands)
    }

    pub(crate) fn extract_metadata(&mut self, src: ValueId) -> OpId {
        let s = memref(&self.body[src].ty).expect("a ranked memref").clone();
        let rank = s.shape.as_ref().map_or(0, Vec::len);
        let space: Vec<Attribute> = s.extras.iter().filter(|a| !a.is_layout()).cloned().collect();
        let base = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(Vec::new()), elem: s.elem.clone(), extras: space }));
        let mut types = vec![base, Type::Index];
        types.extend(vec![Type::Index; 2 * rank]);
        self.emit(memref::ExtractStridedMetadataOp { source: src, source_ty: self.body[src].ty.clone(), base_buffer: types[0].clone(), offset: types[1].clone(), sizes: types[2..2 + (types.len() - 2) / 2].to_vec(), strides: types[2 + (types.len() - 2) / 2..].to_vec(), ..Default::default() })
    }

    /// `src` reinterpreted with `offset`, `sizes` and `strides` as a `ty`
    pub(crate) fn reinterpret_cast(&self, src: ValueId, offset: Ofr, sizes: &[Ofr], strides: &[Ofr], ty: Type<'a>) -> memref::ReinterpretCastOp<'a> {
        let split = |group: &[Ofr]| {
            let mut st = Vec::new();
            let mut dynamic = Vec::new();
            for o in group {
                match o {
                    Ofr::C(c) => st.push(*c),
                    Ofr::V(v) => {
                        st.push(Dim::DYNAMIC);
                        dynamic.push(*v);
                    }
                }
            }
            (dynamic, Attribute::dense_i64(&st))
        };
        let ((o, so), (s, ss), (t, st)) = (split(&[offset]), split(sizes), split(strides));
        let src_ty = self.body[src].ty.clone();
        memref::ReinterpretCastOp { source: src, offsets: o, sizes: s, strides: t, static_offsets: so, static_sizes: ss, static_strides: st, source_ty: src_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: ty, ..Default::default() }
    }

    fn subview_metadata(&mut self, sv: OpId) -> Option<Metadata> {
        let b = &*self.body;
        let src = b[sv].operands()[0];
        let st = memref(&b[src].ty)?.clone();
        let rank = st.shape.as_ref()?.len();
        let (src_strides, src_offset) = st.strides_and_offset()?;
        let [sub_offs, sub_sizes, sub_strides] = b.mixed_osz(sv);
        let dropped = b.subview_dropped_dims(sv);
        let ex = self.extract_metadata(src);
        let er = self.body[ex].results.clone();
        let mut strides = Vec::new();
        let mut values = vec![Ofr::C(0); 2 * rank + 1];
        values[0] = if src_offset == Dim::DYNAMIC { self.constant_ofr(er[1]) } else { Ofr::C(src_offset) };
        let mut expr = AffineExpr::Sym(0);
        for i in 0..rank {
            let orig = if src_strides[i] == Dim::DYNAMIC { self.constant_ofr(er[2 + rank + i]) } else { Ofr::C(src_strides[i]) };
            strides.push(self.apply_expr(AffineExpr::Sym(0).mul(AffineExpr::Sym(1)), &[sub_strides[i], orig]));
            let (o, s) = (1 + 2 * i, 2 + 2 * i);
            expr = expr.add(AffineExpr::Sym(o as u32).mul(AffineExpr::Sym(s as u32)));
            values[o] = sub_offs[i];
            values[s] = orig;
        }
        let offset = self.apply_expr(expr, &values);
        let (mut sizes, mut fs) = (Vec::new(), Vec::new());
        for i in 0..rank {
            if dropped.get(i).copied().unwrap_or(false) {
                continue;
            }
            sizes.push(sub_sizes[i]);
            fs.push(strides[i]);
        }
        Some(Metadata { base: er[0], offset, sizes, strides: fs })
    }

    pub(crate) fn constant_ofr(&self, v: ValueId) -> Ofr {
        let b = &*self.body;
        match b.def_op(v) {
            Some(d) if b.has(d, mlirformat::Trait::ConstantLike) => b.ofr_int(Ofr::V(v)).map_or(Ofr::V(v), Ofr::C),
            _ => Ofr::V(v),
        }
    }

    fn reshape_metadata(&mut self, r: OpId) -> Option<Metadata> {
        let b = &*self.body;
        let expand = b[r].is::<memref::ExpandShapeOp>();
        let src = b[r].operands()[0];
        let st = memref(&b[src].ty)?.clone();
        let rt = memref(&b[b[r].results[0]].ty)?.clone();
        let src_rank = st.shape.as_ref()?.len();
        let res_rank = rt.shape.as_ref()?.len();
        let (strides, offset) = st.strides_and_offset()?;
        let groups = reassociation(b, r);
        let ex = self.extract_metadata(src);
        let er = self.body[ex].results.clone();
        let off = if offset == Dim::DYNAMIC { self.constant_ofr(er[1]) } else { Ofr::C(offset) };
        if src_rank == 0 {
            return Some(Metadata { base: er[0], offset: off, sizes: vec![Ofr::C(1); res_rank], strides: vec![Ofr::C(1); res_rank] });
        }
        let orig_sizes: Vec<Ofr> = (0..src_rank).map(|i| self.constant_ofr(er[2 + i])).collect();
        let orig_strides: Vec<Ofr> = (0..src_rank).map(|i| self.constant_ofr(er[2 + src_rank + i])).collect();
        let src_dims = self.body.dims_of(src)?;
        let res_dims = self.body.dims_of(self.body[r].results[0])?;
        let (mut fs, mut fst) = (Vec::new(), Vec::new());
        for (g, group) in groups.iter().enumerate() {
            if expand {
                let shape = ofr_mixed(&self.body.dense_i64(r, "static_output_shape"), &self.body[r].operands()[1..]);
                let sizes: Vec<Ofr> = group.iter().map(|d| shape[*d]).collect();
                let mut current = if strides[g] == Dim::DYNAMIC { orig_strides[g] } else { Ofr::C(strides[g]) };
                let mut out = vec![Ofr::C(0); group.len()];
                for i in (0..group.len()).rev() {
                    out[i] = current;
                    current = self.apply_expr(AffineExpr::Sym(0).mul(AffineExpr::Sym(1)), &[current, shape[group[i]]]);
                }
                fs.extend(sizes);
                fst.extend(out);
            } else {
                if res_dims[g] != Dim::DYNAMIC {
                    fs.push(Ofr::C(res_dims[g]));
                } else {
                    let mut e = AffineExpr::Const(1);
                    let mut inputs = Vec::new();
                    for (k, d) in group.iter().enumerate() {
                        e = e.mul(AffineExpr::Sym(k as u32));
                        inputs.push(if src_dims[*d] == Dim::DYNAMIC { orig_sizes[*d] } else { Ofr::C(src_dims[*d]) });
                    }
                    fs.push(self.apply_expr(e, &inputs));
                }
                let mut last = None;
                for d in group {
                    if src_dims[*d] == 1 {
                        continue;
                    }
                    last = Some(if strides[*d] == Dim::DYNAMIC { orig_strides[*d] } else { Ofr::C(strides[*d]) });
                }
                let stride = match last {
                    Some(l) => l,
                    None => {
                        let (cs, _) = rt.strides_and_offset()?;
                        if cs[g] == Dim::DYNAMIC {
                            let d = group.iter().find(|d| strides[**d] == Dim::DYNAMIC)?;
                            orig_strides[*d]
                        } else {
                            Ofr::C(cs[g])
                        }
                    }
                };
                fst.push(stride);
            }
        }
        Some(Metadata { base: er[0], offset: off, sizes: fs, strides: fst })
    }

    fn replace_metadata(&mut self, op: OpId, m: Metadata) {
        let mut results = vec![m.base];
        results.push(self.value_of(m.offset));
        for s in m.sizes {
            results.push(self.value_of(s));
        }
        for s in m.strides {
            results.push(self.value_of(s));
        }
        self.replace_op(op, &results);
    }
}

fn reassociation(b: &Body<'_>, op: OpId) -> Vec<Vec<usize>> {
    match b[op].get("reassociation") {
        Some(Attribute::Array(groups)) => groups
            .iter()
            .map(|g| match g {
                Attribute::Array(i) => i.iter().filter_map(|x| if let Attribute::Int { lit, .. } = x { lit.parse().ok() } else { None }).collect(),
                _ => Vec::new(),
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Folds the metadata of a `memref.alloca` (`stack`) or `memref.alloc`
fn alloc_folder(rw: &mut Rewriter<'_, '_>, op: OpId, stack: bool) -> bool {
    let b = &*rw.body;
    let src = b[op].operands()[0];
    let Some(a) = (if stack { b.def_of::<memref::AllocaOp>(src) } else { b.def_of::<memref::AllocOp>(src) }) else { return false };
    let av = b[a].results[0];
    let Some(mt) = memref(&b[av].ty) else { return false };
    if mt.extras.iter().any(|x| x.is_layout()) {
        return false;
    }
    let dims = b.dims_of(av).unwrap_or_default();
    let rank = dims.len();
    let dynamic = b[a].operands();
    let mut d = dynamic.iter();
    let sizes: Vec<Ofr> = dims.iter().map(|s| if *s == Dim::DYNAMIC { Ofr::V(*d.next().expect("size")) } else { Ofr::C(*s) }).collect();
    let mut strides = vec![Ofr::C(1); rank];
    let mut expr = AffineExpr::Const(1);
    rw.set_before(op);
    let mut sym = 0u32;
    for i in (0..rank.saturating_sub(1)).rev() {
        expr = expr.mul(AffineExpr::Sym(sym));
        sym += 1;
        let involved = sizes[i + 1..i + 1 + sym as usize].to_vec();
        strides[i] = rw.apply_expr(expr.clone(), &involved);
    }
    let b = &*rw.body;
    let base_v = b[op].results[0];
    let base_ty = b[base_v].ty.clone();
    let base = if b[base_v].uses.is_empty() {
        None
    } else if b[av].ty == base_ty {
        Some(av)
    } else {
        let cast = rw.reinterpret_cast(av, Ofr::C(0), &[], &[], base_ty);
        Some(rw.put(cast))
    };
    let mut results = vec![base.unwrap_or(base_v)];
    results.push(rw.value_of(Ofr::C(0)));
    for s in sizes {
        results.push(rw.value_of(s));
    }
    for s in strides {
        results.push(rw.value_of(s));
    }
    rw.replace_op(op, &results);
    true
}

pub struct StridedMetadata;

impl StridedMetadata {
    pub fn patterns() -> PatternSet {
        let mut set = PatternSet::default();
        set.add(SubviewFolder);
        set.add(ExpandShapeFolder);
        set.add(CollapseShapeFolder);
        set.add(ExtractStridedMetadataOpAllocFolder);
        set.add(ExtractStridedMetadataOpAllocaFolder);
        set.add(ExtractStridedMetadataOpCollapseShapeFolder);
        set.add(ExtractStridedMetadataOpExpandShapeFolder);
        set.add(ExtractStridedMetadataOpGetGlobalFolder);
        set.add(RewriteExtractAlignedPointerAsIndexOfViewLikeOp);
        set.add(ExtractStridedMetadataOpReinterpretCastFolder);
        set.add(ExtractStridedMetadataOpSubviewFolder);
        set.add(ExtractStridedMetadataOpMemorySpaceCastFolder);
        set.add(ExtractStridedMetadataOpAssumeAlignmentFolder);
        set.add(ExtractStridedMetadataOpExtractStridedMetadataFolder);
        set
    }
}

pub struct Rules;

#[crate::patterns]
impl Rules {
    #[rewrite(memref::SubViewOp)]
    fn subview_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::SubViewOp<'a>) -> bool {
        rw.set_before(op);
        let Some(m) = rw.subview_metadata(op) else { return false };
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        let cast = rw.reinterpret_cast(m.base, m.offset, &m.sizes, &m.strides, ty);
        rw.replace_by(op, cast);
        true
    }

    #[rewrite(memref::ExpandShapeOp)]
    fn expand_shape_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExpandShapeOp<'a>) -> bool {
        rw.set_before(op);
        let Some(m) = rw.reshape_metadata(op) else { return false };
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        let cast = rw.reinterpret_cast(m.base, m.offset, &m.sizes, &m.strides, ty);
        rw.replace_by(op, cast);
        true
    }

    #[rewrite(memref::CollapseShapeOp)]
    fn collapse_shape_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::CollapseShapeOp<'a>) -> bool {
        rw.set_before(op);
        let Some(m) = rw.reshape_metadata(op) else { return false };
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        let cast = rw.reinterpret_cast(m.base, m.offset, &m.sizes, &m.strides, ty);
        rw.replace_by(op, cast);
        true
    }

    #[rewrite(memref::ExtractStridedMetadataOp)]
    fn extract_strided_metadata_op_alloc_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExtractStridedMetadataOp<'a>) -> bool { alloc_folder(rw, op, false) }

    #[rewrite(memref::ExtractStridedMetadataOp)]
    fn extract_strided_metadata_op_alloca_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExtractStridedMetadataOp<'a>) -> bool { alloc_folder(rw, op, true) }

    #[rewrite(memref::ExtractStridedMetadataOp)]
    fn extract_strided_metadata_op_collapse_shape_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExtractStridedMetadataOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(r) = b.def_of::<memref::CollapseShapeOp>(b[op].operands()[0]) else { return false };
        rw.set_before(op);
        let Some(m) = rw.reshape_metadata(r) else { return false };
        rw.replace_metadata(op, m);
        true
    }

    #[rewrite(memref::ExtractStridedMetadataOp)]
    fn extract_strided_metadata_op_expand_shape_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExtractStridedMetadataOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(r) = b.def_of::<memref::ExpandShapeOp>(b[op].operands()[0]) else { return false };
        rw.set_before(op);
        let Some(m) = rw.reshape_metadata(r) else { return false };
        rw.replace_metadata(op, m);
        true
    }

    #[rewrite(memref::ExtractStridedMetadataOp)]
    fn extract_strided_metadata_op_get_global_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExtractStridedMetadataOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(g) = b.def_of::<memref::GetGlobalOp>(b[op].operands()[0]) else { return false };
        let gv = b[g].results[0];
        let Some(mt) = memref(&b[gv].ty) else { return false };
        if mt.extras.iter().any(|x| x.is_layout()) {
            return false;
        }
        let dims = b.dims_of(gv).unwrap_or_default();
        let mut strides = vec![1i64; dims.len()];
        for i in (0..dims.len().saturating_sub(1)).rev() {
            strides[i] = strides[i + 1] * dims[i + 1];
        }
        let base_ty = b[b[op].results[0]].ty.clone();
        let same = b[gv].ty == base_ty;
        rw.set_before(op);
        let base = if same {
            gv
        } else {
            let cast = rw.reinterpret_cast(gv, Ofr::C(0), &[], &[], base_ty);
            rw.put(cast)
        };
        let mut results = vec![base];
        for v in core::iter::once(0).chain(dims).chain(strides) {
            let k = rw.emit(arith::Constant { value: Attribute::index(v), result: Type::Index, ..Default::default() });
            results.push(rw.body[k].results[0]);
        }
        rw.replace_op(op, &results);
        true
    }

    #[rewrite(memref::ExtractStridedMetadataOp)]
    fn extract_strided_metadata_op_assume_alignment_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExtractStridedMetadataOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(a) = b.def_of::<memref::AssumeAlignmentOp>(b[op].operands()[0]) else { return false };
        let src = b[a].operands()[0];
        let types = b.types(&b[op].results.clone());
        rw.replace_by(op, memref::ExtractStridedMetadataOp { source: src, source_ty: rw.body[src].ty.clone(), base_buffer: types[0].clone(), offset: types[1].clone(), sizes: types[2..2 + (types.len() - 2) / 2].to_vec(), strides: types[2 + (types.len() - 2) / 2..].to_vec(), ..Default::default() });
        true
    }

    #[rewrite(memref::ExtractAlignedPointerAsIndexOp)]
    fn rewrite_extract_aligned_pointer_as_index_of_view_like_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExtractAlignedPointerAsIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let Def::Result(v, _) = b[src].def else { return false };
        if !(b[v].is::<memref::SubViewOp>() || b[v].is::<memref::ReinterpretCastOp>()) {
            return false;
        }
        let s = b[v].operands()[0];
        rw.modify(op, |b| b.set_operand(op, 0, s));
        true
    }

    #[rewrite(memref::ExtractStridedMetadataOp)]
    fn extract_strided_metadata_op_reinterpret_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExtractStridedMetadataOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(rc) = b.def_of::<memref::ReinterpretCastOp>(b[op].operands()[0]) else { return false };
        let src = b[rc].operands()[0];
        if memref(&b[src].ty).is_none() {
            return false;
        }
        let [offs, sizes, strides] = b.mixed_osz(rc);
        rw.set_before(op);
        let ex = rw.extract_metadata(src);
        let base = rw.body[ex].results[0];
        let mut results = vec![base, rw.value_of(offs[0])];
        for s in sizes.into_iter().chain(strides) {
            results.push(rw.value_of(s));
        }
        rw.replace_op(op, &results);
        true
    }

    #[rewrite(memref::ExtractStridedMetadataOp)]
    fn extract_strided_metadata_op_subview_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExtractStridedMetadataOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(sv) = b.def_of::<memref::SubViewOp>(b[op].operands()[0]) else { return false };
        rw.set_before(op);
        let Some(m) = rw.subview_metadata(sv) else { return false };
        rw.replace_metadata(op, m);
        true
    }

    #[rewrite(memref::ExtractStridedMetadataOp)]
    fn extract_strided_metadata_op_memory_space_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExtractStridedMetadataOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(c) = b.def_of::<memref::MemorySpaceCastOp>(b[op].operands()[0]) else { return false };
        let src = b[c].operands()[0];
        let cast_ty = b[b[c].results[0]].ty.clone();
        let base_used = !b[b[op].results[0]].uses.is_empty();
        rw.set_before(op);
        let ex = rw.extract_metadata(src);
        let mut results = rw.body[ex].results.clone();
        if base_used {
            let Type::Shaped(bt) = rw.body[results[0]].ty.clone() else { return false };
            let space: Vec<Attribute> = memref(&cast_ty).map_or(Vec::new(), |s| s.extras.iter().filter(|a| !a.is_layout()).cloned().collect());
            let nt = Type::Shaped(alloc::boxed::Box::new(Shaped { extras: space, ..*bt }));
            let o = rw.emit(memref::MemorySpaceCastOp { source: results[0], source_ty: rw.body[results[0]].ty.clone(), dest: nt, ..Default::default() });
            results[0] = rw.body[o].results[0];
        } else {
            results[0] = rw.body[op].results[0];
        }
        rw.replace_op(op, &results);
        true
    }

    #[rewrite(memref::ExtractStridedMetadataOp)]
    fn extract_strided_metadata_op_extract_strided_metadata_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExtractStridedMetadataOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(s) = b.def_of::<memref::ExtractStridedMetadataOp>(b[op].operands()[0]) else { return false };
        let base = b[s].results[0];
        rw.set_before(op);
        let zero = rw.value_of(Ofr::C(0));
        rw.replace_op(op, &[base, zero]);
        true
    }
}
