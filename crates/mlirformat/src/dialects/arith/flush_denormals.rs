use super::*;

use mlircontext::Attr;

#[mlir::op(
    "arith.flush_denormals",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, FloatLike(operand, result), Elementwise)
)]
pub struct FlushDenormals {
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    pub result: Ty,
}
