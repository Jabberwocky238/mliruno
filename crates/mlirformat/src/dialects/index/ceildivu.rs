use super::*;

#[mlir::op("index.ceildivu", format = "$lhs `,` $rhs attr-dict", results(result), traits(NoMemoryEffect))]
pub struct CeilDivUOp {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
