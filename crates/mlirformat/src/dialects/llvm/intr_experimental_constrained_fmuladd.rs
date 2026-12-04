#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.experimental.constrained.fmuladd", format = "$arg_0 `,` $arg_1 `,` $arg_2 $roundingmode $fpExceptionBehavior attr-dict `:` type($arg_0)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("fpExceptionBehavior" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2]) }))]
pub struct ConstrainedFMulAddIntr<'a> {
    #[slot(res)]
    pub arg_0: ValueId,
    #[slot(res)]
    pub arg_1: ValueId,
    #[slot(res)]
    pub arg_2: ValueId,
    #[attr(int = "i64")]
    pub roundingmode: RoundingMode,
    #[attr(name = "fpExceptionBehavior", int = "i64")]
    pub fp_exception_behavior: FPExceptionBehavior,
    pub res: Type<'a>,
}
