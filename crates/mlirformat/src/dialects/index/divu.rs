use super::*;

#[mlir::op(
    "index.divu",
    format = "$lhs `,` $rhs attr-dict",
    traits(NoMemoryEffect, AllTypesMatch(lhs, rhs))
)]
pub struct DivUOp {
    #[dtype(is = index)]
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
