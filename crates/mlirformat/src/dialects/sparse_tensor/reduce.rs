use super::*;

#[mlir::op(
    "sparse_tensor.reduce",
    format = "$x `,` $y `,` $identity attr-dict `:` type($output) $region",
    traits(SameOperandsAndResultType),
    verify(Reduce(x, region))
)]
pub struct ReduceOp {
    pub x: ValueId,
    pub y: ValueId,
    pub identity: ValueId,
    pub region: RegionId,
    pub output: Ty,
}
