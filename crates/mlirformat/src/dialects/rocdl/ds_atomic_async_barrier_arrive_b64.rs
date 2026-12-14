use super::*;

#[mlir::op(
    "rocdl.ds.atomic.async.barrier.arrive.b64",
    format = "$barrierPtr attr-dict `:` qualified(type($barrierPtr))",
    traits(Writes(barrier_ptr), LLVM_PointerInAddressSpace<3>(barrier_ptr))
)]
pub struct DsAtomicAsyncBarrierArriveOp {
    #[name = "barrierPtr"]
    pub barrier_ptr: ValueId,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
}
