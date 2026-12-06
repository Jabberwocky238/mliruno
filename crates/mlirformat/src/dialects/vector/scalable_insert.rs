use super::*;

#[mlir::op(
    "vector.scalable.insert",
    format = "$valueToStore `,` $dest `[` $pos `]` attr-dict `:` type($valueToStore) `into` type($dest)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ScalableInsertOp {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'static>,
    pub value_to_store_ty: Type<'static>,
    pub result: Type<'static>,
}
