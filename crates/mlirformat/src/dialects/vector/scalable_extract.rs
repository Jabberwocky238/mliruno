use super::*;

#[mlir::op(
    "vector.scalable.extract",
    format = "$source `[` $pos `]` attr-dict `:` type($result) `from` type($source)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllElementTypesMatch(source, result), ScalableExtract(pos, result))
)]
pub struct ScalableExtractOp {
    pub source: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'static>,
    pub result: Ty,
}
