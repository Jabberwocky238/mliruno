use super::*;

#[mlir::op(
    "nvgpu.ldmatrix",
    format = "$srcMemref`[` $indices `]` attr-dict `:` type($srcMemref) `->` type($res)",
    traits(LdMatrix(src_memref, transpose, num_tiles, res), Reads(src_memref), ReadsAny)
)]
pub struct LdMatrixOp {
    #[name = "srcMemref"]
    pub src_memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub transpose: Attribute<'static>,
    #[name = "numTiles"]
    #[attr(int = "i32")]
    pub num_tiles: Attribute<'static>,
    pub res: Type<'static>,
}
