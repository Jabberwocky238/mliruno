use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.powi",
    format = "`(` $val `,` $power `)` attr-dict `:` functional-type($val $power, $res)",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(val), AnySignlessInteger(power), LLVM_Type(res))
)]
pub struct PowIOp {
    pub val: ValueId,
    pub power: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    pub res: Ty,
}
