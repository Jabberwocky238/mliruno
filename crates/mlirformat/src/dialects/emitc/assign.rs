use super::*;

/// Assign operation
#[mlir::op(
    "emitc.assign",
    format = "$value `:` type($value) `to` $var `:` type($var) attr-dict"
)]
pub struct AssignOp {
    #[dtype(stripped = LValueType)]
    pub var: ValueId,
    pub value: ValueId,
}
