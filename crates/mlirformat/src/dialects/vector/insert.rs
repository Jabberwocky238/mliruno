use super::*;

#[mlir::op(
    "vector.insert",
    format = "$valueToStore `,` $dest index_list($dynamic_position, $static_position) attr-dict `:` type($valueToStore) `into` type($dest)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct InsertOp {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    #[slot(dynamic_position_ty)]
    pub dynamic_position: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_position: Attribute<'static>,
    pub value_to_store_ty: Type<'static>,
    #[dtype(is = index)]
    pub dynamic_position_ty: Type<'static>,
    pub result: Type<'static>,
}
