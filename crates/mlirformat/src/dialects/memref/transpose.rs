use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "memref.transpose",
    asm_name = "transpose",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct TransposeOp {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    pub permutation: Attribute<'static>,
    pub in_ty: Type<'static>,
    pub result: Type<'static>,
}
