use super::*;

#[mlir::op(
    "llvm.intr.experimental.constrained.frem",
    format = "$arg_0 `,` $arg_1 $roundingmode $fpExceptionBehavior attr-dict `:` type($arg_0)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct ConstrainedFRemIntr {
    pub arg_0: ValueId,
    pub arg_1: ValueId,
    pub roundingmode: RoundingMode,
    #[name = "fpExceptionBehavior"]
    pub fp_exception_behavior: FPExceptionBehavior,
    pub res: Type<'static>,
}
