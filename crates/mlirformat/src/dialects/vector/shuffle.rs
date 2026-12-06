use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "vector.shuffle",
    results(vector),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct Shuffle {
    #[slot(v1_ty)]
    pub v1: ValueId,
    #[slot(v2_ty)]
    pub v2: ValueId,
    #[attr(dense = "i64")]
    pub mask: Attribute<'static>,
    pub v1_ty: Type<'static>,
    pub v2_ty: Type<'static>,
    pub vector: Type<'static>,
}
