use super::*;

#[mlir::op("index.add", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct AddOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
