use super::*;

#[mlir::op(
    "vector.extract_strided_slice",
    format = "$source attr-dict `:` type($source) `to` qualified(type($result))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ExtractStridedSlice(source, offsets, sizes, strides, result))
)]
pub struct ExtractStridedSliceOp {
    pub source: ValueId,
    pub offsets: Attribute<'static>,
    pub sizes: Attribute<'static>,
    pub strides: Attribute<'static>,
    pub result: Type<'static>,
}
