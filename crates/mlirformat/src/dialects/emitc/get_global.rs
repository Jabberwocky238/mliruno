use super::*;

use mlircontext::Attr;

/// Obtain access to a global variable
#[mlir::op(
    "emitc.get_global",
    format = "$name `:` type($result) attr-dict",
    traits(Pure)
)]
pub struct GetGlobalOp {
    pub name: Attr,
    pub result: Ty,
}
