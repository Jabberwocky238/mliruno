use super::*;

#[mlir::op(
    "llvm.intr.coro.save",
    format = "$handle attr-dict `:` functional-type($handle, $res)",
    traits(TokenProducerTrait)
)]
pub struct CoroSaveOp {
    pub handle: ValueId,
    pub res: Type<'static>,
}
