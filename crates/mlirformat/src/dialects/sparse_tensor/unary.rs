use super::*;

#[mlir::op(
    "sparse_tensor.unary",
    format = "$x attr-dict `:` type($x) `to` type($output) `\\n` `present` `=` $presentRegion `\\n` `absent` `=` $absentRegion",
    traits(Unary(x, present_region, absent_region, output))
)]
pub struct UnaryOp {
    pub x: ValueId,
    #[name = "presentRegion"]
    pub present_region: RegionId,
    #[name = "absentRegion"]
    pub absent_region: RegionId,
    pub output: Type<'static>,
}
