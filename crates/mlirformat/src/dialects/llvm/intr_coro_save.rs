use super::*;

#[mlir::op(
    "llvm.intr.coro.save",
    format = "$handle attr-dict `:` functional-type($handle, $res)",
    results(res),
    traits(TokenProducerTrait)
)]
pub struct CoroSaveOp {
    #[slot(handle_ty)]
    pub handle: ValueId,
    pub handle_ty: Type<'static>,
    pub res: Type<'static>,
}
