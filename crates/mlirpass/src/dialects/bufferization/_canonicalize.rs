use alloc::vec::Vec;

use mlirformat::{arith, bufferization, memref, tensor, Dim, Shaped, Type};

use mlirformat::interfaces::view_like_interface::ViewLikeOpInterface;

use crate::{Body, Def, Fold, Folded, OpId, Rewriter, ValueId};
use mlirformat::EffectKind;

pub struct BufferizationCanon;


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

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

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
