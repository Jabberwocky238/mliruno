use super::*;

#[mlir::op(
    "llvm.intr.experimental.constrained.fptrunc",
    format = "$arg_0 $roundingmode $fpExceptionBehavior attr-dict `:` type($arg_0) `to` qualified(type($res))",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ConstrainedFPTruncIntr {
    #[slot(arg_0_ty)]
    pub arg_0: ValueId,
    #[attr(int = "i64")]
    pub roundingmode: RoundingMode,
    #[attr(name = "fpExceptionBehavior", int = "i64")]
    pub fp_exception_behavior: FPExceptionBehavior,
    pub arg_0_ty: Type<'static>,
    pub res: Type<'static>,
}
