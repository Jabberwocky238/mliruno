use super::*;

use mlircontext::Attr;

#[mlir::op(
    "math.sincos",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)",
    traits(Pure, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct SincosOp {
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    pub sin: Ty,
    #[dtype(eq = sin)]
    pub cos: Ty,
}
