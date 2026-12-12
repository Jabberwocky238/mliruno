use super::*;

#[mlir::op(
    "memref.expand_shape",
    asm_name = "expand_shape",
    format = "$src $reassociation `output_shape` index_list($output_shape, $static_output_shape) attr-dict `:` type($src) `into` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ExpandShape(src, output_shape, reassociation, static_output_shape, result))
)]
pub struct ExpandShapeOp {
    pub src: ValueId,
    #[dtype(is = index)]
    pub output_shape: Vec<ValueId>,
    pub reassociation: Attribute<'static>,
    #[attr(dense = "i64")]
    pub static_output_shape: Attribute<'static>,
    pub result: Type<'static>,
}
