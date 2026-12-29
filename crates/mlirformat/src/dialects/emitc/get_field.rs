use super::*;

use mlircontext::Attr;

/// Obtain access to a field within a class instance
#[mlir::op(
    "emitc.get_field",
    format = "$field_name `:` type($result) attr-dict",
    traits(Pure)
)]
pub struct GetFieldOp {
    pub field_name: Attr,
    pub result: Ty,
}
