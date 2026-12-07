use super::*;

#[mlir::op(
    "llvm.intr.experimental.constrained.fptrunc",
    format = "$arg_0 $roundingmode $fpExceptionBehavior attr-dict `:` type($arg_0) `to` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ConstrainedFPTruncIntr {
    pub arg_0: ValueId,
    pub roundingmode: RoundingMode,
    #[name = "fpExceptionBehavior"]
    pub fp_exception_behavior: FPExceptionBehavior,
    pub res: Type<'static>,
}
