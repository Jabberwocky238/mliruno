#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.experimental.constrained.fptrunc",
    format = "$arg_0 $roundingmode $fpExceptionBehavior attr-dict `:` type($arg_0) `to` qualified(type($res))",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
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
pub struct ConstrainedFPTruncIntr<'a> {
    #[slot(arg_0_ty)]
    pub arg_0: ValueId,
    #[attr(int = "i64")]
    pub roundingmode: RoundingMode,
    #[attr(name = "fpExceptionBehavior", int = "i64")]
    pub fp_exception_behavior: FPExceptionBehavior,
    pub arg_0_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_experimental_constrained_fptrunc_upstream {
            input: r#"llvm.func @experimental_constrained_fptrunc(%s: f64, %v: vector<4xf32>) {
  %0 = llvm.intr.experimental.constrained.fptrunc %s towardzero ignore : f64 to f32
  %1 = llvm.intr.experimental.constrained.fptrunc %s tonearest maytrap : f64 to f32
  %2 = llvm.intr.experimental.constrained.fptrunc %s upward strict : f64 to f32
  %3 = llvm.intr.experimental.constrained.fptrunc %s downward ignore : f64 to f32
  %4 = llvm.intr.experimental.constrained.fptrunc %s tonearestaway ignore : f64 to f32
  %5 = llvm.intr.experimental.constrained.fptrunc %v upward strict : vector<4xf32> to vector<4xf16>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @experimental_constrained_fptrunc(%arg0: f64, %arg1: vector<4xf32>) {
    %0 = llvm.intr.experimental.constrained.fptrunc %arg0 towardzero ignore : f64 to f32
    %1 = llvm.intr.experimental.constrained.fptrunc %arg0 tonearest maytrap : f64 to f32
    %2 = llvm.intr.experimental.constrained.fptrunc %arg0 upward strict : f64 to f32
    %3 = llvm.intr.experimental.constrained.fptrunc %arg0 downward ignore : f64 to f32
    %4 = llvm.intr.experimental.constrained.fptrunc %arg0 tonearestaway ignore : f64 to f32
    %5 = llvm.intr.experimental.constrained.fptrunc %arg1 upward strict : vector<4xf32> to vector<4xf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f64, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_fptrunc", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: vector<4xf32>):
    %0 = "llvm.intr.experimental.constrained.fptrunc"(%arg0) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (f64) -> f32
    %1 = "llvm.intr.experimental.constrained.fptrunc"(%arg0) <{fpExceptionBehavior = 1 : i64, roundingmode = 1 : i64}> : (f64) -> f32
    %2 = "llvm.intr.experimental.constrained.fptrunc"(%arg0) <{fpExceptionBehavior = 2 : i64, roundingmode = 2 : i64}> : (f64) -> f32
    %3 = "llvm.intr.experimental.constrained.fptrunc"(%arg0) <{fpExceptionBehavior = 0 : i64, roundingmode = 3 : i64}> : (f64) -> f32
    %4 = "llvm.intr.experimental.constrained.fptrunc"(%arg0) <{fpExceptionBehavior = 0 : i64, roundingmode = 4 : i64}> : (f64) -> f32
    %5 = "llvm.intr.experimental.constrained.fptrunc"(%arg1) <{fpExceptionBehavior = 2 : i64, roundingmode = 2 : i64}> : (vector<4xf32>) -> vector<4xf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
