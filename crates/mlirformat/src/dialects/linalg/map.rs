use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "linalg.map",
    asm_name = "mapped",
    results(result),
    traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock)
)]
pub struct Map {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(init_ty)]
    pub init: ValueId,
    pub mapper: RegionId,
    pub inputs_ty: Vec<Type<'static>>,
    pub init_ty: Type<'static>,
    pub result: Vec<Type<'static>>,
}
