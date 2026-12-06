use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "linalg.broadcast",
    asm_name = "broadcasted",
    results(result),
    traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock)
)]
pub struct Broadcast {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(init_ty)]
    pub init: ValueId,
    #[attr(name = "dimensions")]
    pub dimensions: Attribute<'static>,
    pub region: RegionId,
    pub input_ty: Type<'static>,
    pub init_ty: Type<'static>,
    pub result: Vec<Type<'static>>,
}
