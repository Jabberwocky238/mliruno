use super::*;

#[mlir::op(
    "index.divs",
    format = "$lhs `,` $rhs attr-dict",
    traits(NoMemoryEffect, AllTypesMatch(lhs, rhs))
)]
pub struct DivSOp {
    #[dtype(is = index)]
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
