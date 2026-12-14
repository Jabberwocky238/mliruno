use super::*;

#[mlir::op(
    "llvm.intr.experimental.constrained.fpext",
    format = "$arg_0 $fpExceptionBehavior attr-dict `:` type($arg_0) `to` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_Type(arg_0), LLVM_Type(res))
)]
pub struct ConstrainedFPExtIntr {
    pub arg_0: ValueId,
    #[name = "fpExceptionBehavior"]
    pub fp_exception_behavior: FPExceptionBehavior,
    pub res: Type<'static>,
}
