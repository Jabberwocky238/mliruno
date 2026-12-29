use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.transpose",
    format = "$vector `,` $permutation attr-dict `:` type($vector) `to` type($result)",
    traits(Pure, Transpose(vector, permutation, result))
)]
pub struct TransposeOp {
    pub vector: ValueId,
    #[attr(dense = "i64")]
    pub permutation: Attr,
    pub result: Ty,
}
