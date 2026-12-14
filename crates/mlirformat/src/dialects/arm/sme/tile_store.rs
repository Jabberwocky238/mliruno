use super::*;

/// `arm.sme.tile_store`（上游 `arm_sme.tile_store`）：把整个瓦片写回内存（可带掩码）
#[mlir::op(
    "arm.sme.tile_store",
    format = "$valueToStore `,` $base `[` $indices `]` (`,` $mask^)? (`layout` `` $layout^)? attr-dict `:` type($base) `,` type($valueToStore)",
    traits(AttrSizedOperandSegments, AnyTypeOf<SMETile>(value_to_store), MemRefRankOf<AnyType, 2>(base), Index(indices), AnyVectorOfNonZeroRank(mask), AllElementTypesMatch(value_to_store, base), TileStore(value_to_store, mask))
)]
pub struct SmeTileStoreOp {
    #[name = "valueToStore"]
    pub value_to_store: ValueId,
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[dtype(i1 = value_to_store)]
    pub mask: Option<ValueId>,
    #[attr(dialect = "arm.sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'static>>,
}
