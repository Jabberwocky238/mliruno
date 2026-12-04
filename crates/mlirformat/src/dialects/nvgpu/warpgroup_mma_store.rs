#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `nvgpu.warpgroup.mma.store` op performs the store of fragmented result
/// in $matrixD to given memref.
///
/// [See the details of register fragment layout for accumulator matrix D]
/// (https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#wgmma-64n16-d)
///
/// Note that, the op must be run with warp group.
#[mlir::op(
    "nvgpu.warpgroup.mma.store",
    format = "$matrixD `,` $dstMemref attr-dict `:` type($matrixD) `to` type($dstMemref)",
    effects(write(operand = 1)),
    kinds(operands = [
        K::Any,
        K::MemRef
    ]),
    types(
        "matrixD" = Tp::Dialect("nvgpu.warpgroup.accumulator"),
        "dstMemref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct WarpgroupMmaStoreOp<'a> {
    #[slot(matrix_d_ty, name = "matrixD")]
    pub matrix_d: ValueId,
    #[slot(dst_memref_ty, name = "dstMemref")]
    pub dst_memref: ValueId,
    #[dtype(strip = "nvgpu.warpgroup.accumulator")]
    pub matrix_d_ty: Type<'a>,
    pub dst_memref_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept warpgroup_mma_store_upstream {
            input: r#"func.func @warpgroup_mma_store(
    %acc: !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>,
    %dst: memref<64x128xf32, 3>) {
  nvgpu.warpgroup.mma.store %acc, %dst :
      !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>
      to memref<64x128xf32, 3>
  return
}
"#,
            custom: r#"module {
  func.func @warpgroup_mma_store(%arg0: !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>, %arg1: memref<64x128xf32, 3>) {
    nvgpu.warpgroup.mma.store %arg0, %arg1 : <fragmented = vector<64x128xf32>> to memref<64x128xf32, 3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>, memref<64x128xf32, 3>) -> (), sym_name = "warpgroup_mma_store"}> ({
  ^bb0(%arg0: !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>, %arg1: memref<64x128xf32, 3>):
    "nvgpu.warpgroup.mma.store"(%arg0, %arg1) : (!nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>, memref<64x128xf32, 3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
