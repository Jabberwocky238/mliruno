use super::*;

#[mlir::op(
    "llvm.intr.lround",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(val), LLVM_Type(res))
)]
pub struct LroundOp {
    pub val: ValueId,
    pub res: Ty,
}
