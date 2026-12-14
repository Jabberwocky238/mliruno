use super::*;

#[mlir::op(
    "llvm.intr.coro.id",
    format = "$align `,` $promise `,` $coroaddr `,` $fnaddrs attr-dict `:` functional-type($align $promise $coroaddr $fnaddrs, $res)",
    traits(TokenProducerTrait, I32(align), LLVM_AnyPointer(promise), LLVM_AnyPointer(coroaddr), LLVM_AnyPointer(fnaddrs), LLVM_Type(res))
)]
pub struct CoroIdOp {
    #[dtype(is = i32)]
    pub align: ValueId,
    pub promise: ValueId,
    pub coroaddr: ValueId,
    pub fnaddrs: ValueId,
    pub res: Type<'static>,
}
