use super::*;

use mlircontext::Attr;

#[mlir::op(
    "complex.angle",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    traits(Pure, Elementwise)
)]
pub struct AngleOp {
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    #[dtype(map(complex, part_type))]
    pub result: Ty,
}
