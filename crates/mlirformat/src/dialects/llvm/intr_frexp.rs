use super::*;

#[mlir::op(
    "llvm.intr.frexp",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(val), LLVM_Type(res))
)]
pub struct FractionExpOp {
    pub val: ValueId,
    #[name = "fastmathFlags"]
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
