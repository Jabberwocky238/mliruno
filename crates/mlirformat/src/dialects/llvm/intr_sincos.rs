use super::*;

#[mlir::op(
    "llvm.intr.sincos",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(val), LLVM_Type(res), Sincos(val, res))
)]
pub struct SincosOp {
    pub val: ValueId,
    #[name = "fastmathFlags"]
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
