use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "memref.generic_atomic_rmw",
    results(result),
    traits(SingleBlock)
)]
pub struct GenericAtomicRMWOp {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub atomic_body: RegionId,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    pub result: Type<'static>,
}
