use super::*;

#[mlir::op(
    "llvm.intr.coro.save",
    format = "$handle attr-dict `:` functional-type($handle, $res)",
    traits(TokenProducerTrait, LLVM_AnyPointer(handle), LLVM_Type(res))
)]
pub struct CoroSaveOp {
    pub handle: ValueId,
    pub res: Type<'static>,
}
