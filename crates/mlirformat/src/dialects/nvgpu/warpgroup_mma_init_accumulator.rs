#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.warpgroup.mma.init.accumulator`: Initializes the accumulator matrix
///
/// This Op generates and initializes the accumulator matrix for
/// `nvgpu.warpgroup.mma` op to perform matrix-multiply-and-accumulate.
#[mlir::op(
    "nvgpu.warpgroup.mma.init.accumulator",
    format = "attr-dict `->` type($matrixC)",
    results(matrix_c),
    types("matrixC" = Tp::Dialect("nvgpu.warpgroup.accumulator"))
)]
pub struct WarpgroupMmaInitAccumulatorOp<'a> {
    #[dtype(name = "matrixC", strip = "nvgpu.warpgroup.accumulator")]
    pub matrix_c: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept warpgroup_mma_init_accumulator_upstream {
            input: r#"func.func @warpgroup_mma_init_accumulator() {
  %acc = nvgpu.warpgroup.mma.init.accumulator
      -> !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>
  return
}
"#,
            custom: r#"module {
  func.func @warpgroup_mma_init_accumulator() {
    %0 = nvgpu.warpgroup.mma.init.accumulator -> <fragmented = vector<64x128xf32>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "warpgroup_mma_init_accumulator"}> ({
    %0 = "nvgpu.warpgroup.mma.init.accumulator"() : () -> !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
