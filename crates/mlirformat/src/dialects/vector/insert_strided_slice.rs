use super::*;

#[mlir::op(
    "vector.insert_strided_slice",
    format = "$valueToStore `,` $dest attr-dict `:` type($valueToStore) `into` type($dest)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct InsertStridedSliceOp {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    pub offsets: Attribute<'static>,
    pub strides: Attribute<'static>,
    pub value_to_store_ty: Type<'static>,
    pub result: Type<'static>,
}
