use super::*;

#[mlir::op(
    "llvm.intr.llrint",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(val), LLVM_Type(res))
)]
pub struct LlrintOp {
    pub val: ValueId,
    pub res: Ty,
}
