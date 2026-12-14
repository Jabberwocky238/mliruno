use super::*;

/// `arm.sme.get_tile`（上游 `arm_sme.get_tile`）：取一个未定值的 ZA 瓦片（瓦片分配时定下编号）
#[mlir::op(
    "arm.sme.get_tile",
    format = "attr-dict `:` type($tile)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<SMETile>(tile))
)]
pub struct SmeGetTileOp {
    pub tile: Type<'static>,
}
