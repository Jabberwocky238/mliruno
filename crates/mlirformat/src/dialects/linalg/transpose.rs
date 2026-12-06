use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "linalg.transpose",
    asm_name = "transposed",
    results(result),
    traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock)
)]
pub struct Transpose {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(init_ty)]
    pub init: ValueId,
    #[attr(name = "permutation")]
    pub permutation: Attribute<'static>,
    pub region: RegionId,
    pub input_ty: Type<'static>,
    pub init_ty: Type<'static>,
    pub result: Vec<Type<'static>>,
}
