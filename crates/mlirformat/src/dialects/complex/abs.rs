use super::*;

use mlircontext::Attr;

#[mlir::op(
    "complex.abs",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    traits(Pure, Elementwise)
)]
pub struct AbsOp {
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    #[dtype(map(complex, part_type))]
    pub result: Ty,
}
