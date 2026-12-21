use super::*;

#[mlir::op(
    "vector.type_cast",
    format = "$memref attr-dict `:` type($memref) `to` type($result)",
    traits(Pure, AnyMemRef(result), TypeCast(memref, result))
)]
pub struct TypeCastOp {
    pub memref: ValueId,
    pub result: Ty,
}
