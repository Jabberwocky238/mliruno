use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.shufflevector", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ShuffleVectorOp {
    #[slot(v1_ty)]
    pub v1: ValueId,
    #[slot(v1_ty)]
    pub v2: ValueId,
    #[attr(dense = "i32")]
    pub mask: Attribute<'static>,
    pub v1_ty: Type<'static>,
    pub res: Type<'static>,
}
