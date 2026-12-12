use super::*;

/// Comparison operation
#[mlir::op(
    "emitc.cmp",
    format = "$predicate `,` operands attr-dict `:` functional-type(operands, results)"
)]
pub struct CmpOp {
    pub predicate: CmpPredicate,
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
