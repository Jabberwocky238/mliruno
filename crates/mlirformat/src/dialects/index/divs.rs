use super::*;

#[mlir::op("index.divs", format = "$lhs `,` $rhs attr-dict", results(ty), effects())]
pub struct DivSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
