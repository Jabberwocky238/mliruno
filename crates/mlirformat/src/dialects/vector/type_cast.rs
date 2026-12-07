use super::*;

#[mlir::op(
    "vector.type_cast",
    format = "$memref attr-dict `:` type($memref) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct TypeCastOp {
    pub memref: ValueId,
    pub result: Type<'static>,
}
