use super::*;

use mlircontext::Attr;

/// 2D block load
#[mlir::op(
    "xevm.blockload2d",
    format = "operands prop-dict attr-dict `:` functional-type(operands, results)",
    traits(LLVM_AnyPointer(ptr), I32(base_width), I32(base_height), I32(base_pitch), I32(x), I32(y), Reads(ptr)),
    verify(BlockLoad2d(base_width, base_pitch, elem_size_in_bits, tile_width, tile_height, v_blocks, transpose, pack_register, res))
)]
pub struct BlockLoad2dOp {
    pub ptr: ValueId,
    pub base_width: ValueId,
    pub base_height: ValueId,
    pub base_pitch: ValueId,
    pub x: ValueId,
    pub y: ValueId,
    #[attr(int = "i32")]
    pub elem_size_in_bits: Attr,
    #[attr(int = "i32")]
    pub tile_width: Attr,
    #[attr(int = "i32")]
    pub tile_height: Attr,
    #[attr(int = "i32")]
    pub v_blocks: Attr,
    #[attr(int = "i1")]
    pub transpose: Attr,
    #[attr(int = "i1")]
    pub pack_register: Attr,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attr>,
    pub res: Ty,
}
