use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "linalg.reduce",
    asm_name = "reduced",
    results(result),
    traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock)
)]
pub struct Reduce {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub dimensions: Attribute<'static>,
    pub combiner: RegionId,
    pub operands_ty: Vec<Type<'static>>,
    pub result: Vec<Type<'static>>,
}
