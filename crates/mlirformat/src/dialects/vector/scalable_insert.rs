use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.scalable.insert",
    format = "$valueToStore `,` $dest `[` $pos `]` attr-dict `:` type($valueToStore) `into` type($dest)",
    traits(Pure, AllTypesMatch(dest, result))
)]
pub struct ScalableInsertOp {
    #[name = "valueToStore"]
    pub value_to_store: ValueId,
    pub dest: ValueId,
    #[attr(int = "i64")]
    pub pos: Attr,
    pub result: Ty,
}
