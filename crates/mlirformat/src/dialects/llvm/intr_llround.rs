use super::*;

#[mlir::op(
    "llvm.intr.llround",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_AnyFloat(val), LLVM_Type(res))
)]
pub struct LlroundOp {
    pub val: ValueId,
    pub res: Type<'static>,
}
