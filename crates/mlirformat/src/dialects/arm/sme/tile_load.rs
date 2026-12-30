use crate::dialects::arm::TileSliceLayout;
use super::*;

/// `arm.sme.tile_load`（上游 `arm_sme.tile_load`）：从内存读整个瓦片（可带填充值与掩码）
#[mlir::op(
    "arm.sme.tile_load",
    format = "$base `[` $indices `]` (`,` $padding `,` $mask^)? (`layout` `` $layout^)? attr-dict `:` type($base) `,` type($result)",
    traits(MemRefRankOf<AnyType, 2>(base), Index(indices), AnyVectorOfNonZeroRank(mask), AnyTypeOf<SMETile>(result), AllElementTypesMatch(result, base), TileLoad(padding, mask, result))
)]
pub struct SmeTileLoadOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[dtype(map(result, crate::Shaped::elem_of))]
    pub padding: Option<ValueId>,
    #[dtype(map(result, crate::Shaped::i1_like))]
    pub mask: Option<ValueId>,
    #[attr(default = "horizontal")]
    pub layout: Option<TileSliceLayout>,
    pub result: Ty,
}
