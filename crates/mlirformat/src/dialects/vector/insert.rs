use super::*;

#[mlir::op(
    "vector.insert",
    format = "$valueToStore `,` $dest index_list($dynamic_position, $static_position) attr-dict `:` type($valueToStore) `into` type($dest)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(dest, result), NoMemoryEffect, InsertPosition(value_to_store, dest, static_position))
)]
pub struct InsertOp {
    #[name = "valueToStore"]
    pub value_to_store: ValueId,
    pub dest: ValueId,
    #[dtype(is = index)]
    pub dynamic_position: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_position: Attribute<'static>,
    pub result: Type<'static>,
}
