use super::*;

#[mlir::op(
    "llvm.intr.powi",
    format = "`(` $val `,` $power `)` attr-dict `:` functional-type($val $power, $res)",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(val), AnySignlessInteger(power), LLVM_Type(res))
)]
pub struct PowIOp {
    pub val: ValueId,
    pub power: ValueId,
    #[name = "fastmathFlags"]
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
