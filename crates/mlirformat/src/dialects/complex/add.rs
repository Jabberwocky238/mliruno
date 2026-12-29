use super::*;

use mlircontext::Attr;

#[mlir::op(
    "complex.add",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, Elementwise, SameOperandsAndResultType)
)]
pub struct AddOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    pub result: Ty,
}
