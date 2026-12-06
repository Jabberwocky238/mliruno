use super::*;

#[mlir::op(
    "vector.type_cast",
    format = "$memref attr-dict `:` type($memref) `to` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct TypeCastOp {
    #[slot(memref_ty)]
    pub memref: ValueId,
    pub memref_ty: Type<'static>,
    pub result: Type<'static>,
}
