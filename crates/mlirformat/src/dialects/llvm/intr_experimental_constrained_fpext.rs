use super::*;

#[mlir::op(
    "llvm.intr.experimental.constrained.fpext",
    format = "$arg_0 $fpExceptionBehavior attr-dict `:` type($arg_0) `to` qualified(type($res))",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ConstrainedFPExtIntr {
    #[slot(arg_0_ty)]
    pub arg_0: ValueId,
    #[attr(name = "fpExceptionBehavior", int = "i64")]
    pub fp_exception_behavior: FPExceptionBehavior,
    pub arg_0_ty: Type<'static>,
    pub res: Type<'static>,
}
