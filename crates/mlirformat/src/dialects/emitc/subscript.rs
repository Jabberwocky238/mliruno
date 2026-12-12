use super::*;

/// Subscript operation
#[mlir::op(
    "emitc.subscript",
    format = "$value `[` $indices `]` attr-dict `:` functional-type(operands, results)"
)]
pub struct SubscriptOp {
    pub value: ValueId,
    pub indices: Vec<ValueId>,
    pub result: Type<'static>,
}
