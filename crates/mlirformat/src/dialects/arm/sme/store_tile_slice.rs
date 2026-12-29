use crate::dialects::arm::TileSliceLayout;
use super::*;

/// `arm.sme.store_tile_slice`（上游 `arm_sme.store_tile_slice`）：把瓦片的一行 / 一列写回内存（按掩码）
#[mlir::op(
    "arm.sme.store_tile_slice",
    format = "$tile `,` $tile_slice_index `,` $mask `,` $base `[` $indices `]` (`layout` `` $layout^)? attr-dict `:` type($base) `,` type($mask) `,` type($tile)",
    traits(AnyTypeOf<SMETile>(tile), Index(tile_slice_index, indices), AnyTypeOf<SmeSvePredicate>(mask), AnyMemRef(base), AllElementTypesMatch(tile, base), StoreSliceMask(tile, mask))
)]
pub struct SmeStoreTileSliceOp {
    pub tile: ValueId,
    #[dtype(is = index)]
    pub tile_slice_index: ValueId,
    pub mask: ValueId,
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[attr(default = "horizontal")]
    pub layout: Option<TileSliceLayout>,
}
