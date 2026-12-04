#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.fmed3`: Median of three float/half values
///
/// Computes the median of three floating-point values using the AMDGPU fmed3 intrinsic.
/// This operation is equivalent to `max(min(a, b), min(max(a, b), c))` but uses the
/// hardware-accelerated V_MED3_F16/V_MED3_F32 instruction for better performance.
///
/// The operation supports both scalar and vector floating-point types (f16, f32).
///
/// Example:
/// ```mlir
/// // Scalar f32 median
/// %result = rocdl.fmed3 %a, %b, %c : f32
///
/// // Vector f16 median
/// %result = rocdl.fmed3 %va, %vb, %vc : vector<4xf16>
/// ```
#[mlir::op(
    "rocdl.fmed3",
    format = "$src0 `,` $src1 `,` $src2 attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    matches("all of {res, src0, src1, src2} have same type" = Same(
        What::Type,
        &[
            "res",
            "src0",
            "src1",
            "src2"
        ]
    ))
)]
pub struct FMed3Op<'a> {
    #[slot(res)]
    pub src0: ValueId,
    #[slot(res)]
    pub src1: ValueId,
    #[slot(res)]
    pub src2: ValueId,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fmed3_written {
            input: r#"func.func @f(%a0: f32, %a1: f32, %a2: f32) {
  %r = "rocdl.fmed3"(%a0, %a1, %a2) : (f32, f32, f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32, %arg2: f32) {
    %0 = rocdl.fmed3 %arg0, %arg1, %arg2 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: f32):
    %0 = "rocdl.fmed3"(%arg0, %arg1, %arg2) : (f32, f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
