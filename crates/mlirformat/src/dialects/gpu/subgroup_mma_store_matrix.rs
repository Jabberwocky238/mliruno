#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_mma_store_matrix`: GPU warp synchronous matrix store
///
/// The `gpu.subgroup_mma_store_matrix` operation stores a matrix collectively
/// using all the threads in a subgroup.
///
/// This operation takes a `!gpu.mma_matrix` and a memref as operands.
/// `!gpu.mma_matrix` is the source value containing the data to be stored into the
/// destination memref which can be in global or shared memory.  The store address
/// is determined using the indices provided. The `leadDimension` attribute
/// specifies the leading dimension of the destination matrix. If the
/// `transpose` attribute is present then the op does a transposed store.
///
/// This op is often meant to be used along with `gpu.subgroup_mma_load_matrix` and
/// `gpu.subgroup_mma_compute`.
///
/// The memory indices along each dimension must be in-bounds for that dimension
/// as with an ordinary `memref.load`.
///
/// Example:
///
/// ```mlir
/// gpu.subgroup_mma_store_matrix %D, %sg[%i,%j] : { leadDimension = 32 : i32}
///                 : !gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, 3>
/// ```
#[mlir::op(
    "gpu.subgroup_mma_store_matrix",
    format = "$src`,` $dstMemref`[`$indices`]` attr-dict `:` type($src)`,` type($dstMemref)",
    effects(
        write(op),
        write(operand = 1)
    ),
    ods(
        "leadDimension" = C::Index,
        "transpose" = C::Unit
    ),
    types(
        "dstMemref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64),
                Tp::And(&[
                    Tp::Vector,
                    Tp::Rank(
                        Cmp::Ge,
                        1
                    ),
                    Tp::Elem(&Tp::Or(&[
                        Tp::Int(
                            Some(8),
                            Some(Sign::Signless)
                        ),
                        Tp::Int(
                            Some(32),
                            Some(Sign::Signless)
                        ),
                        Tp::Float(FloatKind::F16),
                        Tp::Float(FloatKind::F32),
                        Tp::Float(FloatKind::F64)
                    ])),
                    Tp::Rank(
                        Cmp::Eq,
                        1
                    )
                ])
            ]))
        ]),
        "indices" = Tp::Index
    )
)]
pub struct SubgroupMmaStoreMatrixOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(dst_memref_ty, name = "dstMemref")]
    pub dst_memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "leadDimension", int = "index")]
    pub lead_dimension: Attribute<'a>,
    pub transpose: bool,
    pub src_ty: Type<'a>,
    pub dst_memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_mma_store_matrix_accept_0 {
            input: r#"gpu.module @test_module {

  func.func @gpu_wmma_store_op(%arg0 : !gpu.mma_matrix<16x16xf16, "COp">) -> () {
    %sg = memref.alloca(){alignment = 32} : memref<32x32xf16, 3>
    %i = arith.constant 16 : index
    %j = arith.constant 16 : index
    gpu.subgroup_mma_store_matrix %arg0, %sg[%i,%j] {leadDimension= 32 : index, transpose} : !gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, 3>

    return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_store_op(%arg0: !gpu.mma_matrix<16x16xf16, "COp">) {
      %alloca = memref.alloca() {alignment = 32 : i64} : memref<32x32xf16, 3>
      %c16 = arith.constant 16 : index
      %c16_0 = arith.constant 16 : index
      gpu.subgroup_mma_store_matrix %arg0, %alloca[%c16, %c16_0] {leadDimension = 32 : index, transpose} : !gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, 3>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (!gpu.mma_matrix<16x16xf16, "COp">) -> (), sym_name = "gpu_wmma_store_op"}> ({
    ^bb0(%arg0: !gpu.mma_matrix<16x16xf16, "COp">):
      %0 = "memref.alloca"() <{alignment = 32 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x32xf16, 3>
      %1 = "arith.constant"() <{value = 16 : index}> : () -> index
      %2 = "arith.constant"() <{value = 16 : index}> : () -> index
      "gpu.subgroup_mma_store_matrix"(%arg0, %0, %1, %2) <{leadDimension = 32 : index, transpose}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, 3>, index, index) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_store_matrix_accept_1 {
            input: r#"func.func @fold_gpu_subgroup_mma_store_matrix_expand_shape(%dst: memref<4096xf32>, %i: index, %j: index, %matrix: !gpu.mma_matrix<16x16xf16, "COp">) {
  %expand = memref.expand_shape %dst [[0, 1]] output_shape [64, 64] : memref<4096xf32> into memref<64x64xf32>
  gpu.subgroup_mma_store_matrix %matrix, %expand[%i, %j] {leadDimension = 64 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<64x64xf32>
  return
}
"#,
            custom: r#"module {
  func.func @fold_gpu_subgroup_mma_store_matrix_expand_shape(%arg0: memref<4096xf32>, %arg1: index, %arg2: index, %arg3: !gpu.mma_matrix<16x16xf16, "COp">) {
    %expand_shape = memref.expand_shape %arg0 [[0, 1]] output_shape [64, 64] : memref<4096xf32> into memref<64x64xf32>
    gpu.subgroup_mma_store_matrix %arg3, %expand_shape[%arg1, %arg2] {leadDimension = 64 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<64x64xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4096xf32>, index, index, !gpu.mma_matrix<16x16xf16, "COp">) -> (), sym_name = "fold_gpu_subgroup_mma_store_matrix_expand_shape"}> ({
  ^bb0(%arg0: memref<4096xf32>, %arg1: index, %arg2: index, %arg3: !gpu.mma_matrix<16x16xf16, "COp">):
    %0 = "memref.expand_shape"(%arg0) <{reassociation = [[0, 1]], static_output_shape = array<i64: 64, 64>}> : (memref<4096xf32>) -> memref<64x64xf32>
    "gpu.subgroup_mma_store_matrix"(%arg3, %0, %arg1, %arg2) <{leadDimension = 64 : index}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<64x64xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_store_matrix_accept_2 {
            input: r#"func.func @fold_gpu_subgroup_mma_store_matrix_1d(%dst: memref<?xvector<4xf32>>, %offset: index, %i: index, %matrix: !gpu.mma_matrix<16x16xf16, "COp">) {
  %subview = memref.subview %dst[%offset] [81920] [1] : memref<?xvector<4xf32>> to memref<81920xvector<4xf32>, strided<[1], offset: ?>>
  gpu.subgroup_mma_store_matrix %matrix, %subview[%i] {leadDimension = 160 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<81920xvector<4xf32>, strided<[1], offset: ?>>
  return
}
"#,
            custom: r#"module {
  func.func @fold_gpu_subgroup_mma_store_matrix_1d(%arg0: memref<?xvector<4xf32>>, %arg1: index, %arg2: index, %arg3: !gpu.mma_matrix<16x16xf16, "COp">) {
    %subview = memref.subview %arg0[%arg1] [81920] [1] : memref<?xvector<4xf32>> to memref<81920xvector<4xf32>, strided<[1], offset: ?>>
    gpu.subgroup_mma_store_matrix %arg3, %subview[%arg2] {leadDimension = 160 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<81920xvector<4xf32>, strided<[1], offset: ?>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xvector<4xf32>>, index, index, !gpu.mma_matrix<16x16xf16, "COp">) -> (), sym_name = "fold_gpu_subgroup_mma_store_matrix_1d"}> ({
  ^bb0(%arg0: memref<?xvector<4xf32>>, %arg1: index, %arg2: index, %arg3: !gpu.mma_matrix<16x16xf16, "COp">):
    %0 = "memref.subview"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 81920>, static_strides = array<i64: 1>}> : (memref<?xvector<4xf32>>, index) -> memref<81920xvector<4xf32>, strided<[1], offset: ?>>
    "gpu.subgroup_mma_store_matrix"(%arg3, %0, %arg2) <{leadDimension = 160 : index}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<81920xvector<4xf32>, strided<[1], offset: ?>>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_store_matrix_cover_0 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (!gpu.mma_matrix<16x16xf16, "COp">) -> (), sym_name = "gpu_wmma_store_op"}> ({
    ^bb0(%arg0: !gpu.mma_matrix<16x16xf16, "COp">):
      %0 = "memref.alloca"() <{alignment = 32 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x32xf16, 3>
      %1 = "arith.constant"() <{value = 16 : index}> : () -> index
      %2 = "arith.constant"() <{value = 16 : index}> : () -> index
      "gpu.subgroup_mma_store_matrix"(%arg0, %0) <{leadDimension = 32 : index, transpose}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, 3>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_store_op(%arg0: !gpu.mma_matrix<16x16xf16, "COp">) {
      %alloca = memref.alloca() {alignment = 32 : i64} : memref<32x32xf16, 3>
      %c16 = arith.constant 16 : index
      %c16_0 = arith.constant 16 : index
      gpu.subgroup_mma_store_matrix %arg0, %alloca[] {leadDimension = 32 : index, transpose} : !gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, 3>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (!gpu.mma_matrix<16x16xf16, "COp">) -> (), sym_name = "gpu_wmma_store_op"}> ({
    ^bb0(%arg0: !gpu.mma_matrix<16x16xf16, "COp">):
      %0 = "memref.alloca"() <{alignment = 32 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x32xf16, 3>
      %1 = "arith.constant"() <{value = 16 : index}> : () -> index
      %2 = "arith.constant"() <{value = 16 : index}> : () -> index
      "gpu.subgroup_mma_store_matrix"(%arg0, %0) <{leadDimension = 32 : index, transpose}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, 3>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
