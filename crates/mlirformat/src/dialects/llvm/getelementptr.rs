use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.getelementptr",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct GEPOp {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(dynamic_indices_ty, name = "dynamicIndices")]
    pub dynamic_indices: Vec<ValueId>,
    #[attr(name = "rawConstantIndices", dense = "i32")]
    pub raw_constant_indices: Attribute<'static>,
    pub elem_type: Attribute<'static>,
    #[attr(name = "noWrapFlags", int = "i32", default = "0", bits = "/|/none=0;inbounds_flag=1;nusw=2;nuw=4;inbounds=3")]
    pub no_wrap_flags: Option<Attribute<'static>>,
    pub base_ty: Type<'static>,
    pub dynamic_indices_ty: Vec<Type<'static>>,
    pub res: Type<'static>,
}
