use super::*;

/// 2D block store
#[mlir::op(
    "xevm.blockstore2d",
    format = "operands prop-dict attr-dict `:` `(` type(operands) `)`",
    traits(LLVM_AnyPointer(ptr), I32(base_width), I32(base_height), I32(base_pitch), I32(x), I32(y), AnyTypeOf<XeVM_MatrixElemVector>(stored_val), Writes(ptr)),
    verify(BlockStore2d(base_width, base_pitch, elem_size_in_bits, tile_width, tile_height))
)]
pub struct BlockStore2dOp {
    pub ptr: ValueId,
    pub base_width: ValueId,
    pub base_height: ValueId,
    pub base_pitch: ValueId,
    pub x: ValueId,
    pub y: ValueId,
    #[attr(int = "i32")]
    pub elem_size_in_bits: Attribute<'static>,
    #[attr(int = "i32")]
    pub tile_width: Attribute<'static>,
    #[attr(int = "i32")]
    pub tile_height: Attribute<'static>,
    pub stored_val: ValueId,
    #[attr(dialect = "xevm.store_cache_control")]
    pub cache_control: Option<Attribute<'static>>,
}
