use super::*;

/// `arm.sme.extract_tile_slice`（上游 `arm_sme.extract_tile_slice`）：取出瓦片的一行（水平）或一列（垂直）
#[mlir::op(
    "arm.sme.extract_tile_slice",
    format = "$tile `[` $tile_slice_index `]` (`layout` `` $layout^)? attr-dict `:` type($result) `from` type($tile)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<SMETile>(tile), Index(tile_slice_index), AnyTypeOf<SVEVector>(result), ExtractSlice(tile, result))
)]
pub struct SmeExtractTileSliceOp {
    pub tile: ValueId,
    #[dtype(is = index)]
    pub tile_slice_index: ValueId,
    #[attr(dialect = "arm.sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
