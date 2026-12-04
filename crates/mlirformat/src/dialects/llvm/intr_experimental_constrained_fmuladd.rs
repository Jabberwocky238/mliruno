#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.experimental.constrained.fmuladd",
    format = "$arg_0 `,` $arg_1 `,` $arg_2 $roundingmode $fpExceptionBehavior attr-dict `:` type($arg_0)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods("fpExceptionBehavior" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            0,
            1,
            2
        ])
    })
)]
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

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_experimental_constrained_fmuladd_upstream {
            input: r#"llvm.func @experimental_constrained_fmuladd(%s: f32, %v: vector<4 x f32>) {
  %0 = llvm.intr.experimental.constrained.fmuladd %s, %s, %s towardzero ignore : f32
  %1 = llvm.intr.experimental.constrained.fmuladd %v, %v, %v towardzero ignore : vector<4 x f32>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @experimental_constrained_fmuladd(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = llvm.intr.experimental.constrained.fmuladd %arg0, %arg0, %arg0 towardzero ignore : f32
    %1 = llvm.intr.experimental.constrained.fmuladd %arg1, %arg1, %arg1 towardzero ignore : vector<4xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_fmuladd", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: vector<4xf32>):
    %0 = "llvm.intr.experimental.constrained.fmuladd"(%arg0, %arg0, %arg0) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (f32, f32, f32) -> f32
    %1 = "llvm.intr.experimental.constrained.fmuladd"(%arg1, %arg1, %arg1) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
