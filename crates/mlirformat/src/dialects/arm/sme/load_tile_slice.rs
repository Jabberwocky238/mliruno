use super::*;

use mlircontext::Attr;

/// `arm.sme.load_tile_slice`（上游 `arm_sme.load_tile_slice`）：从内存读一行 / 一列进瓦片（按掩码）
#[mlir::op(
    "arm.sme.load_tile_slice",
    format = "$base `[` $indices `]` `,` $mask `,` $tile `,` $tile_slice_index (`layout` `` $layout^)? attr-dict `:` type($base) `,` type($mask) `,` type($result)",
    traits(AllTypesMatch(tile, result), AnyMemRef(base), AnyTypeOf<SmeSvePredicate>(mask), AnyTypeOf<SMETile>(tile, result), Index(indices, tile_slice_index), AllElementTypesMatch(tile, base), LoadSliceMask(tile, mask))
)]
pub struct SmeLoadTileSliceOp {
    pub base: ValueId,
    pub mask: ValueId,
    pub tile: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[dtype(is = index)]
    pub tile_slice_index: ValueId,
    #[attr(dialect = "arm.sme.layout", default = "<horizontal>")]
    pub layout: Option<Attr>,
    pub result: Ty,
}
