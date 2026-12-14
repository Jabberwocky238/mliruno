use super::*;

#[mlir::op(
    "llvm.ptrtoint",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<LLVM_AnyPointer>(arg), LLVM_ScalarOrVectorOf<AnySignlessInteger>(res))
)]
pub struct PtrToIntOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
