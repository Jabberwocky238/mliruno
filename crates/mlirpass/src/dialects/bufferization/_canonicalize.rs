//! What bufferization's folds and canonicalization patterns share (upstream
//! `BufferizationOps.cpp`): reading constants and effects around an op, the patterns rooted at
//! other dialects' ops (`tensor.dim`, `memref.dim`, `memref.load`), and making ops through each
//! op's `state`

use alloc::vec::Vec;
use mlircontext::{Const, Contains, EffectKind, EffectOn, OpId, Registry, SSA, Type, ValueId};
use mlirformat::{arith, bufferization, memref, tensor};

use crate::analysis::effects;
use crate::rewrite::{Pattern, Rewriter};

/// mlirformat's registry with the ops bufferization's folds and patterns look at or make
pub(super) trait BufferizationRegistry<'a>: mlirformat::Registry<'a> + mlirformat::ViewLikeOpInterfaceOps<'a> + Contains<bufferization::ToBufferOp<'a>> + Contains<bufferization::ToTensorOp<'a>> + Contains<bufferization::AllocTensorOp<'a>> + Contains<bufferization::DeallocOp<'a>> + Contains<bufferization::CloneOp<'a>> + Contains<tensor::DimOp<'a>> + Contains<tensor::ExtractOp<'a>> + Contains<tensor::CastOp<'a>> + Contains<memref::DimOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::CastOp<'a>> + Contains<memref::ExtractStridedMetadataOp<'a>> + Contains<memref::ReallocOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::OrI<'a>> {}

impl<'a, O> BufferizationRegistry<'a> for O where O: mlirformat::Registry<'a> + mlirformat::ViewLikeOpInterfaceOps<'a> + Contains<bufferization::ToBufferOp<'a>> + Contains<bufferization::ToTensorOp<'a>> + Contains<bufferization::AllocTensorOp<'a>> + Contains<bufferization::DeallocOp<'a>> + Contains<bufferization::CloneOp<'a>> + Contains<tensor::DimOp<'a>> + Contains<tensor::ExtractOp<'a>> + Contains<tensor::CastOp<'a>> + Contains<memref::DimOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::CastOp<'a>> + Contains<memref::ExtractStridedMetadataOp<'a>> + Contains<memref::ReallocOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::OrI<'a>> {}

/// The op defining `v`, if it is a `T`
pub(super) fn def_of<O: Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

/// The integer (index or other) an `arith.constant` defining `v` holds
pub(super) fn const_int<'a, O: BufferizationRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<i64> {
    let d = def_of::<O, arith::Constant<'a>>(ssa, v)?;
    let c = Const::try_from(&ssa.get::<arith::Constant<'a>>(d)?.value).ok()?;
    i64::try_from(c.as_int()?.signed()).ok()
}

/// Whether `op` has an effect of kind `kind` on `v`
pub(super) fn effect_on<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, kind: EffectKind, v: ValueId) -> bool {
    effects(ssa, op).is_some_and(|es| es.iter().any(|e| e.kind == kind && on(ssa, op, e.on, v)))
}

/// Whether every effect of `op` (there is one at least) is of kind `kind` on `v`
pub(super) fn single_effect_on<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, kind: EffectKind, v: ValueId) -> bool {
    effects(ssa, op).is_some_and(|es| !es.is_empty() && es.iter().all(|e| e.kind == kind && on(ssa, op, e.on, v)))
}

fn on<O: Registry>(ssa: &SSA<'_, O>, op: OpId, at: EffectOn, v: ValueId) -> bool {
    match at {
        EffectOn::Op => false,
        EffectOn::Operand(i) => ssa.operands(op).get(i as usize) == Some(&v),
        EffectOn::Result(i) => ssa.results(op).get(i as usize) == Some(&v),
    }
}

/// `memref.dim` / `tensor.dim` of `source` at `index` made at the insertion point
fn dim<'a, O: BufferizationRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tensor_dim: bool, source: ValueId, index: ValueId) -> ValueId {
    let source_ty = rw.ssa().value_type(source).clone();
    if tensor_dim {
        let parts = tensor::DimOpParts { source, index, source_ty, index_ty: Type::Index, result: Type::Index };
        rw.put(tensor::DimOp::default(), tensor::DimOp::state(parts, Vec::new(), None))
    } else {
        let parts = memref::DimOpParts { source, index, source_ty, index_ty: Type::Index, result: Type::Index };
        rw.put(memref::DimOp::default(), memref::DimOp::state(parts, Vec::new(), None))
    }
}

/// `DimOfToTensorFolder`: a `tensor.dim` of a `bufferization.to_tensor` the `memref.dim` of its
/// buffer
pub struct DimOfToTensorFolder;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for DimOfToTensorFolder {
    const NAME: &'static str = "DimOfToTensorFolder";

    fn matches(op: &O) -> bool {
        Contains::<tensor::DimOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (source, index) = (b.operand(op, 0), b.operand(op, 1));
        let Some(t) = def_of::<O, bufferization::ToTensorOp<'a>>(b, source) else { return false };
        let buffer = b.operand(t, 0);
        rw.set_before(op);
        let v = dim(rw, false, buffer, index);
        rw.replace_op(op, &[v]);
        true
    }
}

/// `DimOfCastOp`: a `memref.dim` of a `bufferization.to_buffer` the `tensor.dim` of its tensor
pub struct DimOfCastOp;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for DimOfCastOp {
    const NAME: &'static str = "DimOfCastOp";

    fn matches(op: &O) -> bool {
        Contains::<memref::DimOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (source, index) = (b.operand(op, 0), b.operand(op, 1));
        let Some(t) = def_of::<O, bufferization::ToBufferOp<'a>>(b, source) else { return false };
        let tensor_v = b.operand(t, 0);
        rw.set_before(op);
        let v = dim(rw, true, tensor_v, index);
        rw.replace_op(op, &[v]);
        true
    }
}

/// `LoadOfToBuffer`: a `memref.load` of a read-only `bufferization.to_buffer` a `tensor.extract`
/// of its tensor
pub struct LoadOfToBuffer;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for LoadOfToBuffer {
    const NAME: &'static str = "LoadOfToBuffer";

    fn matches(op: &O) -> bool {
        Contains::<memref::LoadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let load = memref::LoadOp::parts(b, op);
        let Some(t) = def_of::<O, bufferization::ToBufferOp<'a>>(b, load.memref) else { return false };
        if !b.get::<bufferization::ToBufferOp<'a>>(t).is_some_and(|t| t.read_only) {
            return false;
        }
        let tensor_v = b.operand(t, 0);
        let parts = tensor::ExtractOpParts { tensor: tensor_v, indices: load.indices, tensor_ty: b.value_type(tensor_v).clone(), indices_ty: Type::Index, result: load.result };
        rw.set_before(op);
        let v = rw.put(tensor::ExtractOp::default(), tensor::ExtractOp::state(parts, Vec::new(), None));
        rw.replace_op(op, &[v]);
        true
    }
}
