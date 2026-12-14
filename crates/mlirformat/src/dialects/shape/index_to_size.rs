use super::*;

/// Converts a standard index to a shape size
#[mlir::op(
    "shape.index_to_size",
    format = "$arg attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Index(arg), AnyTypeOf<Shape_SizeType>(result))
)]
pub struct IndexToSizeOp {
    #[dtype(is = index)]
    pub arg: ValueId,
    pub result: Type<'static>,
}
