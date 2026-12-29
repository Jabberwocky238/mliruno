use mlircontext::Ty;

use crate::mlir;

#[mlir::op(
    "t.arg",
    format = "attr-dict `:` type($result)"
)]
pub struct Arg {
    pub result: Ty,
}
