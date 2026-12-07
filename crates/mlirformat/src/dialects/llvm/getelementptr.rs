use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.getelementptr",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct GEPOp {
    pub base: ValueId,
    #[name = "dynamicIndices"]
    pub dynamic_indices: Vec<ValueId>,
    #[name = "rawConstantIndices"]
    #[attr(dense = "i32")]
    pub raw_constant_indices: Attribute<'static>,
    pub elem_type: Attribute<'static>,
    #[name = "noWrapFlags"]
    #[attr(int = "i32", default = "0")]
    pub no_wrap_flags: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
