use super::*;

#[mlir::op(
    "llvm.intr.llrint",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(val), LLVM_Type(res))
)]
pub struct LlrintOp {
    pub val: ValueId,
    pub res: Type<'static>,
}
