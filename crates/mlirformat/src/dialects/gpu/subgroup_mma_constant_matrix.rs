#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_mma_constant_matrix`: GPU warp synchronous constant matrix
///
/// The `gpu.subgroup_mma_constant_matrix` creates a `!gpu.mma_matrix` with
/// constant elements.
///
/// The operation takes a scalar input and return a `!gpu.mma_matrix` where
/// each element of is equal to the operand constant. The destination
/// mma_matrix type must have elememt type equal to the constant type. Since
/// the layout of `!gpu.mma_matrix` is opaque this only support setting all the
/// elements to the same value.
///
/// This op is meant to be used along with `gpu.subgroup_mma_compute`.
///
/// Example:
///
/// ```mlir
///  %0 = gpu.subgroup_mma_constant_matrix %a :
///    !gpu.mma_matrix<16x16xf16, "AOp">
///  %1 = gpu.subgroup_mma_constant_matrix %b :
///    !gpu.mma_matrix<16x16xf32, "COp">
/// ```
#[mlir::op(
    "gpu.subgroup_mma_constant_matrix",
    format = "$value attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("value" = Tp::Or(&[
        Tp::Int(
            Some(8),
            Some(Sign::Signed)
        ),
        Tp::Int(
            Some(8),
            Some(Sign::Unsigned)
        ),
        Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        Tp::Float(FloatKind::F16),
        Tp::Float(FloatKind::F32)
    ]))
)]
pub struct SubgroupMmaConstantMatrixOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(el = res)]
    pub value_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_mma_constant_matrix_accept_0 {
            input: r#"gpu.module @test_module {

  func.func @gpu_wmma_constant_op()  ->(!gpu.mma_matrix<16x16xf16, "COp">) {
    %cst = arith.constant 1.0 : f16
    %C = gpu.subgroup_mma_constant_matrix %cst : !gpu.mma_matrix<16x16xf16, "COp">
    return %C : !gpu.mma_matrix<16x16xf16, "COp">
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_constant_op() -> !gpu.mma_matrix<16x16xf16, "COp"> {
      %cst = arith.constant 1.000000e+00 : f16
      %0 = gpu.subgroup_mma_constant_matrix %cst : !gpu.mma_matrix<16x16xf16, "COp">
      return %0 : !gpu.mma_matrix<16x16xf16, "COp">
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = () -> !gpu.mma_matrix<16x16xf16, "COp">, sym_name = "gpu_wmma_constant_op"}> ({
      %0 = "arith.constant"() <{value = 1.000000e+00 : f16}> : () -> f16
      %1 = "gpu.subgroup_mma_constant_matrix"(%0) : (f16) -> !gpu.mma_matrix<16x16xf16, "COp">
      "func.return"(%1) : (!gpu.mma_matrix<16x16xf16, "COp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
