use super::*;

#[mlir::op(
    "vector.insert_strided_slice",
    format = "$valueToStore `,` $dest attr-dict `:` type($valueToStore) `into` type($dest)",
    traits(Pure, AllTypesMatch(dest, result), InsertStridedSlice(value_to_store, dest, offsets, strides))
)]
pub struct InsertStridedSliceOp {
    #[name = "valueToStore"]
    pub value_to_store: ValueId,
    pub dest: ValueId,
    pub offsets: Attribute<'static>,
    pub strides: Attribute<'static>,
    pub result: Ty,
}
