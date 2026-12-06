use super::*;

#[mlir::op(
    "vector.extract_strided_slice",
    format = "$source attr-dict `:` type($source) `to` qualified(type($result))",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ExtractStridedSliceOp {
    #[slot(source_ty)]
    pub source: ValueId,
    pub offsets: Attribute<'static>,
    pub sizes: Attribute<'static>,
    pub strides: Attribute<'static>,
    pub source_ty: Type<'static>,
    pub result: Type<'static>,
}
