use super::*;

#[mlir::op(
    "vector.scalable.insert",
    format = "$valueToStore `,` $dest `[` $pos `]` attr-dict `:` type($valueToStore) `into` type($dest)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(dest, result), NoMemoryEffect)
)]
pub struct ScalableInsertOp {
    #[name = "valueToStore"]
    pub value_to_store: ValueId,
    pub dest: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'static>,
    pub result: Type<'static>,
}
