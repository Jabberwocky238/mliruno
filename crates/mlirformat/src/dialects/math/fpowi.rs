use super::*;

use mlircontext::Attr;

#[mlir::op(
    "math.fpowi",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs) `,` type($rhs)",
    traits(Pure, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, AllTypesMatch(lhs, result))
)]
pub struct FPowIOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    pub result: Ty,
}
