use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.tanh",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct TanhOp {
    #[name = "in"]
    pub in_: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    pub res: Ty,
}
