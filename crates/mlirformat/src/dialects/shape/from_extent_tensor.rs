use super::*;

/// Creates a shape from a tensor of extents
#[mlir::op(
    "shape.from_extent_tensor",
    format = "$input attr-dict `:` type($input)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct FromExtentTensorOp {
    pub input: ValueId,
    pub result: Type<'static>,
}
