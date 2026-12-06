use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "linalg.generic",
    results(result_tensors),
    traits(AttrSizedOperandSegments, ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock)
)]
pub struct Generic {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub indexing_maps: Attribute<'static>,
    pub iterator_types: Attribute<'static>,
    pub doc: Option<Attribute<'static>>,
    pub library_call: Option<Attribute<'static>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'static>>,
    pub outputs_ty: Vec<Type<'static>>,
    pub result_tensors: Vec<Type<'static>>,
}
