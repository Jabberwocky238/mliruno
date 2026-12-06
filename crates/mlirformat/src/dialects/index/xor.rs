use super::*;

#[mlir::op("index.xor", format = "$lhs `,` $rhs attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect))]
pub struct XOrOp {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
