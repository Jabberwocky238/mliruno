use super::*;

#[mlir::op("index.divu", format = "$lhs `,` $rhs attr-dict", results(result), traits(NoMemoryEffect))]
pub struct DivUOp {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
