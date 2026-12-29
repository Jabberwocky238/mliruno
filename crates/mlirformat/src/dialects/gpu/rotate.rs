use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.rotate",
    format = "$value `,` $offset `,` $width attr-dict `:` type($value)",
    traits(Pure, AllTypesMatch(value, rotate_result))
)]
pub struct RotateOp {
    pub value: ValueId,
    #[attr(int = "i32")]
    pub offset: Attr,
    #[attr(int = "i32")]
    pub width: Attr,
    #[name = "rotateResult"]
    pub rotate_result: Ty,
    #[dtype(is = i1)]
    pub valid: Ty,
}
