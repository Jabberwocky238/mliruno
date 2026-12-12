use super::*;

/// Dereference operation
#[mlir::op(
    "emitc.dereference",
    format = "$pointer `:` qualified(type($pointer)) attr-dict"
)]
pub struct DereferenceOp {
    pub pointer: ValueId,
    pub result: Type<'static>,
}
