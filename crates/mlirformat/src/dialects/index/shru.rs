use super::*;

#[mlir::op("index.shru", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Index, K::Index], results = [K::Index]))]
pub struct ShrUOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
