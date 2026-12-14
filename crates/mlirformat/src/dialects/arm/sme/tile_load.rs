use super::*;

/// `arm.sme.tile_load`（上游 `arm_sme.tile_load`）：从内存读整个瓦片（可带填充值与掩码）
#[mlir::op(
    "arm.sme.tile_load",
    format = "$base `[` $indices `]` (`,` $padding `,` $mask^)? (`layout` `` $layout^)? attr-dict `:` type($base) `,` type($result)",
    traits(AttrSizedOperandSegments, MemRefRankOf<AnyType, 2>(base), Index(indices), AnyVectorOfNonZeroRank(mask), AnyTypeOf<SMETile>(result), AllElementTypesMatch(result, base), TileLoad(padding, mask, result))
)]
pub struct SmeTileLoadOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[dtype(el = result)]
    pub padding: Option<ValueId>,
    #[dtype(i1 = result)]
    pub mask: Option<ValueId>,
    #[attr(dialect = "arm.sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
