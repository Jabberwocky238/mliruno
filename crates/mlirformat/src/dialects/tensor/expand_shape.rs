use super::*;

#[mlir::op(
    "tensor.expand_shape",
    asm_name = "expanded",
    format = "$src $reassociation `output_shape` index_list($output_shape, $static_output_shape) attr-dict `:` type($src) `into` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ExpandShapeOp {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(output_shape_ty)]
    pub output_shape: Vec<ValueId>,
    pub reassociation: Attribute<'static>,
    #[attr(dense = "i64")]
    pub static_output_shape: Attribute<'static>,
    pub src_ty: Type<'static>,
    #[dtype(is = index)]
    pub output_shape_ty: Type<'static>,
    pub result: Type<'static>,
}
