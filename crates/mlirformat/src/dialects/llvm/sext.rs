use super::*;

#[mlir::op(
    "llvm.sext",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<AnySignlessInteger>(arg), LLVM_ScalarOrVectorOf<AnySignlessInteger>(res))
)]
pub struct SExtOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
