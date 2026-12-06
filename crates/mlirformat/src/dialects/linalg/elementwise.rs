use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "linalg.elementwise",
    traits(AttrSizedOperandSegments, ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock)
)]
pub struct Elementwise {
    pub inputs: Vec<ValueId>,
    pub outputs: Vec<ValueId>,
    pub kind: Attribute<'static>,
    pub indexing_maps: Option<Attribute<'static>>,
    pub region: RegionId,
    pub result_tensors: Vec<Type<'static>>,
}
