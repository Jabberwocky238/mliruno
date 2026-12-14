use super::*;

/// Casts between index types of the shape and standard dialect
#[mlir::op(
    "shape.size_to_index",
    format = "$arg attr-dict `:` type($arg)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<Shape_SizeOrIndexType>(arg), Index(result))
)]
pub struct SizeToIndexOp {
    pub arg: ValueId,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
