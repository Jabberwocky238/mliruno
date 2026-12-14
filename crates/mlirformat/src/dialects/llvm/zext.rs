use super::*;

#[mlir::op(
    "llvm.zext",
    format = "(`nneg` $nonNeg^)? $arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<AnySignlessInteger>(arg), LLVM_ScalarOrVectorOf<AnySignlessInteger>(res), ExtOp(arg, res))
)]
pub struct ZExtOp {
    pub arg: ValueId,
    #[name = "nonNeg"]
    pub non_neg: bool,
    pub res: Type<'static>,
}
