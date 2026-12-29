use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.ds.atomic.async.barrier.arrive.b64",
    format = "$barrierPtr attr-dict `:` qualified(type($barrierPtr))",
    traits(Writes(barrier_ptr), LLVM_PointerInAddressSpace<3>(barrier_ptr))
)]
pub struct DsAtomicAsyncBarrierArriveOp {
    #[name = "barrierPtr"]
    pub barrier_ptr: ValueId,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
}
