use super::*;

#[mlir::op(
    "vector.bitcast",
    format = "$source attr-dict `:` type($source) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct BitCastOp {
    pub source: ValueId,
    pub result: Type<'static>,
}
