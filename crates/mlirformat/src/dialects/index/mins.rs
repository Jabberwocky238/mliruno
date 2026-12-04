use super::*;

#[mlir::op("index.mins", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects(), kinds(operands = [K::Index, K::Index], results = [K::Index]))]
pub struct MinSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
