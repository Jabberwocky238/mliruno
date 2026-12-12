use super::*;

/// Address operation
#[mlir::op(
    "emitc.address_of",
    format = "$reference `:` qualified(type($reference)) attr-dict"
)]
pub struct AddressOfOp {
    pub reference: ValueId,
    pub result: Type<'static>,
}
