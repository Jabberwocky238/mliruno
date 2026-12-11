use super::*;

/// 2D block prefetch
#[mlir::op(
    "xevm.blockprefetch2d",
    format = "operands prop-dict attr-dict `:` `(` type(operands) `)`"
)]
pub struct BlockPrefetch2dOp {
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
    #[attr(int = "i32")]
    pub v_blocks: Attribute<'static>,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attribute<'static>>,
}
