use super::*;

#[mlir::op(
    "llvm.intr.experimental.constrained.fdiv",
    format = "$arg_0 `,` $arg_1 $roundingmode $fpExceptionBehavior attr-dict `:` type($arg_0)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct ConstrainedFDivIntr {
    pub arg_0: ValueId,
    pub arg_1: ValueId,
    #[attr(int = "i64")]
    pub roundingmode: RoundingMode,
    #[name = "fpExceptionBehavior"]
    #[attr(int = "i64")]
    pub fp_exception_behavior: FPExceptionBehavior,
    pub res: Type<'static>,
}
