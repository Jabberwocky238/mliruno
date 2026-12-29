use crate::dialects::arm::TileSliceLayout;
use super::*;

/// `arm.sme.insert_tile_slice`（上游 `arm_sme.insert_tile_slice`）：把向量写进瓦片的一行 / 一列
#[mlir::op(
    "arm.sme.insert_tile_slice",
    format = "$vector `,` $tile `[` $tile_slice_index `]` (`layout` `` $layout^)? attr-dict `:` type($vector) `into` type($result)",
    traits(Pure, AllTypesMatch(tile, result), AnyTypeOf<SmeSveVector>(vector), AnyTypeOf<SMETile>(tile, result), Index(tile_slice_index), SmeInsertSlice(tile, vector))
)]
pub struct SmeInsertTileSliceOp {
    pub vector: ValueId,
    pub tile: ValueId,
    #[dtype(is = index)]
    pub tile_slice_index: ValueId,
    #[attr(default = "horizontal")]
    pub layout: Option<TileSliceLayout>,
    pub result: Ty,
}
