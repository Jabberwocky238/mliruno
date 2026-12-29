use super::*;

#[mlir::op(
    "sparse_tensor.select",
    format = "$x attr-dict `:` type($x) $region",
    traits(SameOperandsAndResultType),
    verify(Select(x, region))
)]
pub struct SelectOp {
    pub x: ValueId,
    pub region: RegionId,
    pub output: Ty,
}
