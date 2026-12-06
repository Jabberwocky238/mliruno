use super::*;

#[mlir::op(
    "vector.broadcast",
    format = "$source attr-dict `:` type($source) `to` type($vector)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct BroadcastOp {
    pub source: ValueId,
    pub vector: Type<'static>,
}
