use super::*;

use mlircontext::Attr;

#[mlir::op(
    "math.isfinite",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)",
    traits(Pure, Elementwise, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct IsFiniteOp {
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    #[dtype(i1 = operand)]
    pub result: Ty,
}
