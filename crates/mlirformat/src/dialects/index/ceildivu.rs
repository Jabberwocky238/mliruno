use super::*;

#[mlir::op(
    "index.ceildivu",
    format = "$lhs `,` $rhs attr-dict",
    traits(NoMemoryEffect, AllTypesMatch(lhs, rhs))
)]
pub struct CeilDivUOp {
    #[dtype(is = index)]
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
