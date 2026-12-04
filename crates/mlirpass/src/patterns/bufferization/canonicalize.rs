use alloc::vec::Vec;

use mlirformat::{arith, bufferization, memref, tensor, Dim, Shaped, Type};

use mlirformat::interfaces::view_like_interface::ViewLikeOpInterface;

use crate::{Body, Def, Fold, Folded, OpId, Rewriter, ValueId};
use mlirformat::EffectKind;

pub struct BufferizationCanon;

#[crate::patterns]
impl BufferizationCanon {
    #[rewrite(tensor::DimOp)]
    fn fold_dim_of_alloc_tensor_op<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, dim: tensor::DimOp<'a>) -> bool {
        let b = &*rw.body;
        let Some((_, a)) = b.def_as::<bufferization::AllocTensorOp>(dim.source) else { return false };
        let Some(i) = b.const_index(dim.index) else { return false };
        let dims = a.result.dims().unwrap_or_default();
        let Some(d) = usize::try_from(i).ok().filter(|i| *i < dims.len()) else { return false };
        if dims[d] != Dim::DYNAMIC {
            return false;
        }
        let (copy, sizes) = (a.copy.first().copied(), a.dynamic_sizes.clone());
        rw.set_before(op);
        let v = match copy {
            Some(copy) => rw.fold_dim(copy, d),
            None => sizes[dims[..d].iter().filter(|x| **x == Dim::DYNAMIC).count()],
        };
        rw.replace_op(op, &[v]);
        true
    }

    #[rewrite(bufferization::AllocTensorOp)]
    fn replace_static_shape_dims<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, a: bufferization::AllocTensorOp<'a>) -> bool {
        let b = &*rw.body;
        if !a.copy.is_empty() {
            return false;
        }
        let ty = a.result.clone();
        let Type::Shaped(t) = &ty else { return false };
        let mut shape = t.dims().unwrap_or_default();
        let mut dynamic: Vec<ValueId> = Vec::new();
        let mut sizes = a.dynamic_sizes.iter();
        for d in shape.iter_mut() {
            if *d != Dim::DYNAMIC {
                continue;
            }
            let Some(&v) = sizes.next() else { return false };
            match b.const_index(v).or_else(|| b.int_constant(v).map(|c| c as i64)) {
                Some(c) if c >= 0 => *d = c,
                _ => dynamic.push(v),
            }
        }
        let new_ty = Type::Shaped(alloc::boxed::Box::new(Shaped { shape: Some(shape.iter().map(|d| Dim::from(*d)).collect()), ..*t.clone() }));
        if new_ty == ty {
            return false;
        }
        rw.set_before(op);
        let new = bufferization::AllocTensorOp { dynamic_sizes: dynamic, size_hint: a.size_hint.clone(), result: new_ty.clone(), ..a };
        let n = rw.emit(new);
        let nv = rw.body[n].results[0];
        let c = rw.emit(tensor::CastOp { source: nv, source_ty: new_ty, dest: ty, ..Default::default() });
        let cv = rw.body[c].results[0];
        rw.replace_op(op, &[cv]);
        true
    }

    #[rewrite(tensor::DimOp)]
    fn dim_of_to_tensor_folder<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, dim: tensor::DimOp<'a>) -> bool {
        let Some((_, t)) = rw.body.def_as::<bufferization::ToTensorOp>(dim.source) else { return false };
        let (buffer, buffer_ty) = (t.buffer, t.buffer_ty.clone());
        rw.set_before(op);
        let d = rw.emit(memref::DimOp { source: buffer, index: dim.index, source_ty: buffer_ty, index_ty: Type::Index, result: Type::Index, ..Default::default() });
        let v = rw.body[d].results[0];
        rw.replace_op(op, &[v]);
        true
    }

    #[rewrite(memref::DimOp)]
    fn dim_of_cast_op<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, dim: memref::DimOp<'a>) -> bool {
        let Some((_, t)) = rw.body.def_as::<bufferization::ToBufferOp>(dim.source) else { return false };
        let (tensor_v, tensor_ty) = (t.tensor, t.tensor_ty.clone());
        rw.set_before(op);
        let d = rw.emit(tensor::DimOp { source: tensor_v, index: dim.index, source_ty: tensor_ty, index_ty: Type::Index, result: Type::Index, ..Default::default() });
        let v = rw.body[d].results[0];
        rw.replace_op(op, &[v]);
        true
    }

    #[rewrite(memref::LoadOp)]
    fn load_of_to_buffer<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, load: memref::LoadOp<'a>) -> bool {
        let Some((_, t)) = rw.body.def_as::<bufferization::ToBufferOp>(load.memref) else { return false };
        if !t.read_only {
            return false;
        }
        let (tensor_v, tensor_ty) = (t.tensor, t.tensor_ty.clone());
        rw.set_before(op);
        let e = rw.emit(tensor::ExtractOp { tensor: tensor_v, indices: load.indices, tensor_ty, indices_ty: Type::Index, result: load.result, ..Default::default() });
        let v = rw.body[e].results[0];
        rw.replace_op(op, &[v]);
        true
    }

    #[rewrite(bufferization::ToBufferOp)]
    fn to_buffer_of_cast<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, to: bufferization::ToBufferOp<'a>) -> bool {
        let b = &*rw.body;
        let Some((_, c)) = b.def_as::<tensor::CastOp>(to.tensor) else { return false };
        let (src, src_ty) = (c.source, c.source_ty.clone());
        let Type::Shaped(st) = &src_ty else { return false };
        if st.shape.is_none() {
            return false;
        }
        let out = to.buffer.clone();
        let Type::Shaped(m) = &out else { return false };
        let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { shape: st.shape.clone(), elem: st.elem.clone(), ..*m.clone() }));
        rw.set_before(op);
        let n = rw.emit(bufferization::ToBufferOp { tensor: src, read_only: to.read_only, tensor_ty: src_ty.clone(), buffer: ty.clone(), ..Default::default() });
        let nv = rw.body[n].results[0];
        let c = rw.emit(memref::CastOp { source: nv, source_ty: ty, dest: out, ..Default::default() });
        let cv = rw.body[c].results[0];
        rw.replace_op(op, &[cv]);
        true
    }

    #[rewrite(bufferization::ToBufferOp)]
    fn to_buffer_to_tensor_folding<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, to: bufferization::ToBufferOp<'a>) -> bool {
        if rw.body.def_as::<bufferization::ToTensorOp>(to.tensor).is_none() {
            return false;
        }
        let o = crate::BufferizationOptions { buffer_alignment: 0, ..crate::BufferizationOptions::default() };
        rw.set_before(op);
        crate::fold_to_buffer_to_tensor(rw, &o, op)
    }

    #[rewrite(bufferization::CloneOp)]
    fn simplify_clones<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, clone: bufferization::CloneOp<'a>) -> bool {
        let b = &*rw.body;
        let out = b[op].results[0];
        if b[out].uses.is_empty() {
            rw.erase_op(op);
            return true;
        }
        let source = clone.input;
        let (sty, cty) = (clone.input_ty.clone(), clone.output.clone());
        if sty != cty && !crate::memref_cast_compatible(&sty, &cty) {
            return false;
        }
        let mut canonical = source;
        while let Def::Result(d, 0) = b[canonical].def
            && let Some(view) = b.iface::<dyn ViewLikeOpInterface<'static, crate::BodyCx>>(d)
        {
            canonical = view.get_view_source(b, d);
        }
        let (Some(clone_dealloc), Some(source_dealloc)) = (b.find_dealloc(out), b.find_dealloc(canonical)) else { return false };
        if let (Some(c), Some(s)) = (clone_dealloc, source_dealloc)
            && b[c].parent == b[s].parent
        {
            return false;
        }
        let block = b[op].parent;
        let Some(redundant) = clone_dealloc.filter(|c| b[*c].parent == block).or(source_dealloc.filter(|s| b[*s].parent == block)) else { return false };
        let ops = &b.block_ops(block.expect("placed"));
        let Some(at) = ops.iter().position(|o| *o == op) else { return false };
        let Some(end) = ops.iter().position(|o| *o == redundant).filter(|e| *e > at) else { return false };
        if ops[at + 1..end].iter().any(|o| b.has_effect(*o, EffectKind::Free)) {
            return false;
        }
        rw.set_before(op);
        let v = if sty == cty {
            source
        } else {
            let c = rw.emit(memref::CastOp { source, source_ty: sty, dest: cty, ..Default::default() });
            rw.body[c].results[0]
        };
        rw.replace_op(op, &[v]);
        rw.erase_op(redundant);
        true
    }

    #[rewrite(bufferization::DeallocOp)]
    fn dealloc_remove_duplicate_dealloc_memrefs<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        let (mut memrefs, mut conditions): (Vec<ValueId>, Vec<ValueId>) = (Vec::new(), Vec::new());
        rw.set_before(op);
        for (m, c) in d.memrefs.iter().zip(&d.conditions) {
            match memrefs.iter().position(|x| x == m) {
                Some(k) if conditions[k] != *c => {
                    let ty = rw.body[*c].ty.clone();
                    let o = rw.emit(arith::OrI { lhs: conditions[k], rhs: *c, result: ty, ..Default::default() });
                    conditions[k] = rw.body[o].results[0];
                }
                Some(_) => {}
                None => {
                    memrefs.push(*m);
                    conditions.push(*c);
                }
            }
        }
        Dealloc::update(rw, op, memrefs, conditions)
    }

    #[rewrite(bufferization::DeallocOp)]
    fn dealloc_remove_duplicate_retained_memrefs<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        let mut retained: Vec<ValueId> = Vec::new();
        let mut index = Vec::new();
        for r in &d.retained {
            match retained.iter().position(|x| x == r) {
                Some(k) => index.push(k),
                None => {
                    index.push(retained.len());
                    retained.push(*r);
                }
            }
        }
        if retained.len() == d.retained.len() {
            return false;
        }
        let retained_ty = retained.iter().map(|v| rw.body[*v].ty.clone()).collect();
        let updated_conditions = alloc::vec![Type::int(1); retained.len()];
        let new = bufferization::DeallocOp { retained, retained_ty, updated_conditions, ..d };
        rw.set_before(op);
        let n = rw.emit(new);
        let results: Vec<ValueId> = index.iter().map(|k| rw.body[n].results[*k]).collect();
        rw.replace_op(op, &results);
        true
    }

    #[rewrite(bufferization::DeallocOp)]
    fn erase_empty_dealloc<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        if !d.memrefs.is_empty() {
            return false;
        }
        let n = rw.body[op].results.len();
        rw.set_before(op);
        let f = rw.emit(arith::Constant { value: mlirformat::Attribute::Bool(false), result: Type::int(1), ..Default::default() });
        let v = rw.body[f].results[0];
        rw.replace_op(op, &alloc::vec![v; n]);
        true
    }

    #[rewrite(bufferization::DeallocOp)]
    fn erase_always_false_dealloc<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        let (memrefs, conditions): (Vec<ValueId>, Vec<ValueId>) = d.memrefs.iter().zip(&d.conditions).filter(|(_, c)| rw.body.int_constant(**c) != Some(0)).map(|(m, c)| (*m, *c)).unzip();
        Dealloc::update(rw, op, memrefs, conditions)
    }

    #[rewrite(bufferization::DeallocOp)]
    fn skip_extract_metadata_of_alloc<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        let b = &*rw.body;
        let memrefs = d
            .memrefs
            .iter()
            .map(|m| match b.def_as::<memref::ExtractStridedMetadataOp>(*m) {
                Some((_, e)) => {
                    let a = e.source;
                    match b[a].def {
                        Def::Result(alloc, _) if b.effect_on(alloc, EffectKind::Allocate, a) => a,
                        _ => *m,
                    }
                }
                None => *m,
            })
            .collect();
        Dealloc::update(rw, op, memrefs, d.conditions)
    }

    #[rewrite(bufferization::DeallocOp)]
    fn remove_alloc_dealloc_pair_when_no_other_users<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        let b = &*rw.body;
        let (mut memrefs, mut conditions, mut erase) = (Vec::new(), Vec::new(), Vec::new());
        for (m, c) in d.memrefs.iter().zip(&d.conditions) {
            if let Def::Result(alloc, _) = b[*m].def
                && b.effect_on(alloc, EffectKind::Allocate, *m)
                && b.single_effect_on(alloc, EffectKind::Allocate, *m)
                && b[*m].uses.len() == 1
            {
                erase.push(alloc);
                continue;
            }
            memrefs.push(*m);
            conditions.push(*c);
        }
        if !Dealloc::update(rw, op, memrefs, conditions) {
            return false;
        }
        for a in erase {
            rw.erase_op(a);
        }
        true
    }
}

/// Changes to a `bufferization.dealloc`
struct Dealloc;

impl Dealloc {
    /// Gives dealloc `op` the memrefs `memrefs` with conditions `conditions`; `false` if it has them
    fn update(rw: &mut Rewriter<'_, '_>, op: OpId, memrefs: Vec<ValueId>, conditions: Vec<ValueId>) -> bool {
        let Some(old) = rw.body[op].typed::<bufferization::DeallocOp>() else { return false };
        if old.memrefs == memrefs && old.conditions == conditions {
            return false;
        }
        let memrefs_ty: Vec<_> = memrefs.iter().map(|v| rw.body[*v].ty.clone()).collect();
        rw.update::<bufferization::DeallocOp>(op, |d| {
            (d.memrefs, d.memrefs_ty, d.conditions) = (memrefs, memrefs_ty, conditions);
        })
    }
}

impl Body<'_> {
    fn effect_on(&self, op: OpId, kind: EffectKind, v: ValueId) -> bool {
        self.effects_of(op).is_some_and(|e| e.iter().any(|x| x.kind == kind && x.value == Some(v)))
    }

    fn single_effect_on(&self, op: OpId, kind: EffectKind, v: ValueId) -> bool {
        self.effects_of(op).is_some_and(|e| !e.is_empty() && e.iter().all(|x| x.kind == kind && x.value == Some(v)))
    }

    pub(crate) fn find_dealloc(&self, v: ValueId) -> Option<Option<OpId>> {
        let mut found = None;
        for u in self[v].uses.iter() {
            if !self.effect_on(u.op, EffectKind::Free, v) {
                continue;
            }
            if self[u.op].is::<memref::ReallocOp>() || found.is_some_and(|f| f != u.op) {
                return None;
            }
            found = Some(u.op);
        }
        Some(found)
    }
}

impl BufferizationCanon {
    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(FoldDimOfAllocTensorOp).add(ReplaceStaticShapeDims);
        set.add(SimplifyClones);
        set.add(DimOfToTensorFolder);
        set.add(DimOfCastOp).add(LoadOfToBuffer).add(ToBufferOfCast).add(ToBufferToTensorFolding);
        set.add(DeallocRemoveDuplicateDeallocMemrefs).add(DeallocRemoveDuplicateRetainedMemrefs).add(EraseEmptyDealloc);
        set.add(EraseAlwaysFalseDealloc).add(SkipExtractMetadataOfAlloc).add(RemoveAllocDeallocPairWhenNoOtherUsers);
    }

    fn fold<'a>(b: &mut Body<'a>, op: OpId, _: &[Option<mlirformat::Attribute<'a>>], kind: BufferizationFold) -> Fold<'a> {
        match kind {
            BufferizationFold::Clone => {
                if b.fold_memref_cast(op, None) { Fold::InPlace } else { Fold::Failed }
            }
            BufferizationFold::ToTensor => match b[b[op].operands()[0]].def {
                Def::Result(m, _) if b[m].is::<bufferization::ToBufferOp>() && b[m].parent.is_some() && b[m].parent == b[op].parent && { let ops = &b.block_ops(b[m].parent.expect("placed")); ops.iter().position(|o| *o == m).map(|i| i + 1) == ops.iter().position(|o| *o == op) } => Folded::Value(b[m].operands()[0]).into(),
                _ => Fold::Failed,
            },
            BufferizationFold::ToBuffer => match b.def_of::<bufferization::ToTensorOp>(b[op].operands()[0]) {
                Some(t) if b[b[t].operands()[0]].ty == b[b[op].results[0]].ty => Folded::Value(b[t].operands()[0]).into(),
                _ => Fold::Failed,
            },
        }
    }
}

/// The bufferization ops with a folder
#[derive(Clone, Copy)]
enum BufferizationFold {
    Clone,
    ToTensor,
    ToBuffer,
}

crate::patterns::canonicalize::op_folds!(implement_folds, BufferizationCanon::fold;
    bufferization::CloneOp => BufferizationFold::Clone,
    bufferization::ToTensorOp => BufferizationFold::ToTensor,
    bufferization::ToBufferOp => BufferizationFold::ToBuffer,
);
