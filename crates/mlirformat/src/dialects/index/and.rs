use super::*;

#[mlir::op("index.and", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct AndOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
