use super::*;

#[mlir::op(
    "vector.scalable.extract",
    format = "$source `[` $pos `]` attr-dict `:` type($result) `from` type($source)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ScalableExtractOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'static>,
    pub source_ty: Type<'static>,
    pub result: Type<'static>,
}
