use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.shufflevector",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(v1, v2), NoMemoryEffect)
)]
pub struct ShuffleVectorOp {
    pub v1: ValueId,
    pub v2: ValueId,
    #[attr(dense = "i32")]
    pub mask: Attribute<'static>,
    pub res: Type<'static>,
}
