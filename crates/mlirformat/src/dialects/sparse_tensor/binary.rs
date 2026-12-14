use super::*;

#[mlir::op(
    "sparse_tensor.binary",
    format = "$x `,` $y `:` attr-dict type($x) `,` type($y) `to` type($output) `\\n` `overlap` `=` $overlapRegion `\\n` `left` `=` (`identity` $left_identity^):($leftRegion)? `\\n` `right` `=` (`identity` $right_identity^):($rightRegion)?",
    traits(Binary(x, y, left_identity, right_identity, overlap_region, left_region, right_region, output))
)]
pub struct BinaryOp {
    pub x: ValueId,
    pub y: ValueId,
    pub left_identity: bool,
    pub right_identity: bool,
    #[name = "overlapRegion"]
    pub overlap_region: RegionId,
    #[name = "leftRegion"]
    pub left_region: RegionId,
    #[name = "rightRegion"]
    pub right_region: RegionId,
    pub output: Type<'static>,
}
