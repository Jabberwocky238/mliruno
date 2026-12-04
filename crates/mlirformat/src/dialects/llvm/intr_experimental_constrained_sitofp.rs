#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.experimental.constrained.sitofp",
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
pub struct ConstrainedSIToFP<'a> {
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
        accept intr_experimental_constrained_sitofp_upstream {
            input: r#"llvm.func @experimental_constrained_sitofp(%s: i32, %v: vector<4 x i32>) {
  %0 = llvm.intr.experimental.constrained.sitofp %s towardzero ignore : i32 to f32
  %1 = llvm.intr.experimental.constrained.sitofp %s tonearest maytrap : i32 to f32
  %2 = llvm.intr.experimental.constrained.sitofp %s upward strict : i32 to f32
  %3 = llvm.intr.experimental.constrained.sitofp %s downward ignore : i32 to f32
  %4 = llvm.intr.experimental.constrained.sitofp %s tonearestaway ignore : i32 to f32
  %5 = llvm.intr.experimental.constrained.sitofp %v upward strict : vector<4 x i32> to vector<4 x f32>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @experimental_constrained_sitofp(%arg0: i32, %arg1: vector<4xi32>) {
    %0 = llvm.intr.experimental.constrained.sitofp %arg0 towardzero ignore : i32 to f32
    %1 = llvm.intr.experimental.constrained.sitofp %arg0 tonearest maytrap : i32 to f32
    %2 = llvm.intr.experimental.constrained.sitofp %arg0 upward strict : i32 to f32
    %3 = llvm.intr.experimental.constrained.sitofp %arg0 downward ignore : i32 to f32
    %4 = llvm.intr.experimental.constrained.sitofp %arg0 tonearestaway ignore : i32 to f32
    %5 = llvm.intr.experimental.constrained.sitofp %arg1 upward strict : vector<4xi32> to vector<4xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_sitofp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<4xi32>):
    %0 = "llvm.intr.experimental.constrained.sitofp"(%arg0) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (i32) -> f32
    %1 = "llvm.intr.experimental.constrained.sitofp"(%arg0) <{fpExceptionBehavior = 1 : i64, roundingmode = 1 : i64}> : (i32) -> f32
    %2 = "llvm.intr.experimental.constrained.sitofp"(%arg0) <{fpExceptionBehavior = 2 : i64, roundingmode = 2 : i64}> : (i32) -> f32
    %3 = "llvm.intr.experimental.constrained.sitofp"(%arg0) <{fpExceptionBehavior = 0 : i64, roundingmode = 3 : i64}> : (i32) -> f32
    %4 = "llvm.intr.experimental.constrained.sitofp"(%arg0) <{fpExceptionBehavior = 0 : i64, roundingmode = 4 : i64}> : (i32) -> f32
    %5 = "llvm.intr.experimental.constrained.sitofp"(%arg1) <{fpExceptionBehavior = 2 : i64, roundingmode = 2 : i64}> : (vector<4xi32>) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
