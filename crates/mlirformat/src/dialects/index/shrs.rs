use super::*;

#[mlir::op("index.shrs", format = "$lhs `,` $rhs attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect))]
pub struct ShrSOp {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
