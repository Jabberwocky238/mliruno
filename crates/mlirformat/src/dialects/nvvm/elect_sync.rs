#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.elect.sync`: Elect one leader thread
///
/// The `elect.sync` instruction elects one predicated active leader
/// thread from among a set of threads specified in the `membermask`.
/// When the `membermask` is not provided explicitly, a default value
/// of `0xFFFFFFFF` is used. The predicate result is set to `True` for
/// the leader thread, and `False` for all other threads.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-elect-sync)
#[mlir::op("nvvm.elect.sync", format = "($membermask^)? attr-dict `->` qualified(type($pred))", results(pred), kinds(results = [K::Integer]))]
pub struct ElectSyncOp<'a> {
    #[slot(membermask_ty)]
    pub membermask: Vec<ValueId>,
    #[dtype(is = i32)]
    pub membermask_ty: Type<'a>,
    #[dtype(is = i1)]
    pub pred: Type<'a>,
}
