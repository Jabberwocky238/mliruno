use super::*;

#[mlir::op(
    "tensor.bitcast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BitcastOp {
    pub source: ValueId,
    pub dest: Type<'static>,
}
