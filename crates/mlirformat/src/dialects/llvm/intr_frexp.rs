use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.frexp",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(val), LLVM_Type(res))
)]
pub struct FractionExpOp {
    pub val: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    pub res: Ty,
}
