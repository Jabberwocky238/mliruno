use super::*;

#[mlir::op("index.ceildivu", format = "$lhs `,` $rhs attr-dict", results(ty), effects(), kinds(operands = [K::Index, K::Index], results = [K::Index]))]
pub struct CeilDivUOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
