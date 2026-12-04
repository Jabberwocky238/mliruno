use super::*;

#[mlir::op("index.rems", format = "$lhs `,` $rhs attr-dict", results(ty), effects(), kinds(operands = [K::Index, K::Index], results = [K::Index]))]
pub struct RemSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
