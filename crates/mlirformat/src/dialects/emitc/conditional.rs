use super::*;

/// Conditional (ternary) operation
#[mlir::op(
    "emitc.conditional",
    format = "operands attr-dict `:` type($result)",
    traits(AllTypesMatch(true_value, false_value, result))
)]
pub struct ConditionalOp {
    #[dtype(is = i1)]
    pub condition: ValueId,
    pub true_value: ValueId,
    pub false_value: ValueId,
    pub result: Type<'static>,
}
