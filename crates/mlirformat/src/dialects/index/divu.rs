use super::*;

#[mlir::op("index.divu", format = "$lhs `,` $rhs attr-dict", results(ty), effects())]
pub struct DivUOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
