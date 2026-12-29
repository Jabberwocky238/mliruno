use super::*;

use mlircontext::Attr;

#[mlir::op(
    "math.log1p",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct Log1pOp {
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    pub result: Ty,
}
