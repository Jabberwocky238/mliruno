use super::*;

#[mlir::op("index.remu", format = "$lhs `,` $rhs attr-dict", results(result), traits(NoMemoryEffect))]
pub struct RemUOp {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
