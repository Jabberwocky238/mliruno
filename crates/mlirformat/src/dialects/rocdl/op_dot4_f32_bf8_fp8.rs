#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Packed intra-lane dot-product with no clamp control.
/// Computes `res = sum_i a[i]*b[i] + c`. Covers the full-f16/bf16
/// accumulator forms (`fdot2.f16.f16`, `fdot2.bf16.bf16`) and the
/// FP8/BF8 `dot4.f32.*` variants, whose hardware instructions have no
/// CLAMP bit in their modifier word.
///
/// Example:
/// ```mlir
/// %r = rocdl.dot4.f32.bf8.fp8 %a, %b, %c : (i32, i32, f32) -> f32
/// ```
#[mlir::op(
    "rocdl.dot4.f32.bf8.fp8",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "a" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "b" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "c" = Tp::Float(FloatKind::F32),
        "res" = Tp::Float(FloatKind::F32)
    )
)]
pub struct dot4_f32_bf8_fp8<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[dtype(is = i32)]
    pub a_ty: Type<'a>,
    #[dtype(is = i32)]
    pub b_ty: Type<'a>,
    #[dtype(is = f32)]
    pub c_ty: Type<'a>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dot4_f32_bf8_fp8_accept_0 {
            input: r#"llvm.func @rocdl_dot_fp8_family(%i32: i32, %f32: f32) -> f32 {
  %r0 = rocdl.dot4.f32.fp8.fp8 %i32, %i32, %f32 : (i32, i32, f32) -> f32
  %r1 = rocdl.dot4.f32.fp8.bf8 %i32, %i32, %f32 : (i32, i32, f32) -> f32
  %r2 = rocdl.dot4.f32.bf8.fp8 %i32, %i32, %f32 : (i32, i32, f32) -> f32
  %r3 = rocdl.dot4.f32.bf8.bf8 %i32, %i32, %f32 : (i32, i32, f32) -> f32

  llvm.return %r0 : f32
}
"#,
            custom: r#"module {
  llvm.func @rocdl_dot_fp8_family(%arg0: i32, %arg1: f32) -> f32 {
    %0 = rocdl.dot4.f32.fp8.fp8 %arg0, %arg0, %arg1 : (i32, i32, f32) -> f32
    %1 = rocdl.dot4.f32.fp8.bf8 %arg0, %arg0, %arg1 : (i32, i32, f32) -> f32
    %2 = rocdl.dot4.f32.bf8.fp8 %arg0, %arg0, %arg1 : (i32, i32, f32) -> f32
    %3 = rocdl.dot4.f32.bf8.bf8 %arg0, %arg0, %arg1 : (i32, i32, f32) -> f32
    llvm.return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_dot_fp8_family", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: f32):
    %0 = "rocdl.dot4.f32.fp8.fp8"(%arg0, %arg0, %arg1) : (i32, i32, f32) -> f32
    %1 = "rocdl.dot4.f32.fp8.bf8"(%arg0, %arg0, %arg1) : (i32, i32, f32) -> f32
    %2 = "rocdl.dot4.f32.bf8.fp8"(%arg0, %arg0, %arg1) : (i32, i32, f32) -> f32
    %3 = "rocdl.dot4.f32.bf8.bf8"(%arg0, %arg0, %arg1) : (i32, i32, f32) -> f32
    "llvm.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
