use super::*;

#[mlir::op("index.ceildivs", format = "$lhs `,` $rhs attr-dict", results(ty), effects())]
pub struct CeilDivSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
