use super::*;

/// `arm.sme.copy_tile`（上游 `arm_sme.copy_tile`）：复制一个 ZA 瓦片的值
#[mlir::op(
    "arm.sme.copy_tile",
    format = "$tile attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(tile, result), AnyTypeOf<SMETile>(tile, result))
)]
pub struct SmeCopyTileOp {
    pub tile: ValueId,
    pub result: Type<'static>,
}
