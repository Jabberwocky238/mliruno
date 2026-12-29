use super::*;

use mlircontext::Attr;

#[mlir::op(
    "complex.re",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    traits(Pure, Elementwise)
)]
pub struct ReOp {
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    #[dtype(map(complex, part_type))]
    pub real: Ty,
}
