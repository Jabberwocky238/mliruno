use super::*;

use mlircontext::Attr;

#[mlir::op(
    "arith.convertf",
    format = "$in ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), Pure, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, FloatLike(input, out), ConvertFCompatible(input, out), Elementwise)
)]
pub struct ConvertF {
    #[name = "in"]
    pub input: ValueId,
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attr>,
    pub out: Ty,
}
