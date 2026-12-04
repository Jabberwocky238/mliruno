use super::*;

#[mlir::op("index.ceildivu", format = "$lhs `,` $rhs attr-dict", results(ty), effects())]
pub struct CeilDivUOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
