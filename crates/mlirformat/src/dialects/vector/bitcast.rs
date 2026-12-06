use super::*;

#[mlir::op(
    "vector.bitcast",
    format = "$source attr-dict `:` type($source) `to` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct BitCastOp {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'static>,
    pub result: Type<'static>,
}
