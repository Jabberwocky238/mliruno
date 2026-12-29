use super::*;

use mlircontext::Attr;

#[mlir::op(
    "complex.log1p",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    traits(Pure, Elementwise, SameOperandsAndResultType)
)]
pub struct Log1pOp {
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    pub result: Ty,
}
