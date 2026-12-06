use super::*;

#[mlir::op("index.shru", format = "$lhs `,` $rhs attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect))]
pub struct ShrUOp {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
