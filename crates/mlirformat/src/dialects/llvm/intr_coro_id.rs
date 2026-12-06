use super::*;

#[mlir::op(
    "llvm.intr.coro.id",
    format = "$align `,` $promise `,` $coroaddr `,` $fnaddrs attr-dict `:` functional-type($align $promise $coroaddr $fnaddrs, $res)",
    results(res),
    traits(TokenProducerTrait)
)]
pub struct CoroIdOp {
    #[slot(align_ty)]
    pub align: ValueId,
    #[slot(promise_ty)]
    pub promise: ValueId,
    #[slot(coroaddr_ty)]
    pub coroaddr: ValueId,
    #[slot(fnaddrs_ty)]
    pub fnaddrs: ValueId,
    #[dtype(is = i32)]
    pub align_ty: Type<'static>,
    pub promise_ty: Type<'static>,
    pub coroaddr_ty: Type<'static>,
    pub fnaddrs_ty: Type<'static>,
    pub res: Type<'static>,
}
