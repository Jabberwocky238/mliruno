#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_mma_compute`: GPU warp synchronous matrix multiply accumulate
///
/// The `gpu.subgroup_mma_compute` operation performs a matrix-multiply accumulate (mma)
/// operation using all the threads in a subgroup.
///
/// This operation takes three `!gpu.mma_matrix`s as arguments: these hold `A`,
/// `B` and `C`operands for the mma operation. The operation performed is represented
/// as `C += A * B`. The op returns a `!gpu.mma_matrix` which contains the result of
/// the operation held by all threads in a subgroup. `a_transpose` or
/// `b_transpose` if present, signify that the respective operand was loaded in a
/// transposed manner. The transpose operands are required to map to correct
/// underlying intrisics but they currently do not seem to affect correctness
/// even if they are absent given that the operands were loaded correctly using
/// the `transpose` attribute in `gpu.subgroup_mma_load_matrix` op.
///
/// For integer types, the `A` and `B` matrices carry their signedness with their
/// types. The accumulator type is expected to be signless and imply a signed integer
/// with a greater width than the other two operands.
///
/// This op is meant to be used along with `gpu.subgroup_mma_store_matrix` and
/// `gpu.subgroup_mma_load_matrix` ops.
///
/// Example:
///
/// ```mlir
/// %D = gpu.subgroup_mma_compute_matrix %A, %B, %C :
///   !gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp">>
///   -> !gpu.mma_matrix<16x16xf16, "COp">
/// ```
#[mlir::op(
    "gpu.subgroup_mma_compute",
    format = "$opA`,` $opB`,` $opC attr-dict `:` type($opA)`,` type($opB) `->` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "a_transpose" = C::Unit,
        "b_transpose" = C::Unit
    ),
    matches("all of {opC, res} have same type" = Same(
        What::Type,
        &[
            "opC",
            "res"
        ]
    ))
)]
pub struct SubgroupMmaComputeOp<'a> {
    #[slot(op_a_ty, name = "opA")]
    pub op_a: ValueId,
    #[slot(op_b_ty, name = "opB")]
    pub op_b: ValueId,
    #[slot(res, name = "opC")]
    pub op_c: ValueId,
    pub a_transpose: bool,
    pub b_transpose: bool,
    pub op_a_ty: Type<'a>,
    pub op_b_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_mma_compute_accept_0 {
            input: r#"gpu.module @test_module {

  func.func @gpu_wmma_mma_int8_op(%A : !gpu.mma_matrix<32x16xsi8, "AOp">, %B : !gpu.mma_matrix<16x8xsi8, "BOp">, %C : !gpu.mma_matrix<32x8xi32, "COp">) -> (!gpu.mma_matrix<32x8xi32, "COp">) {
    %D = gpu.subgroup_mma_compute %A, %B, %C {a_transpose} : !gpu.mma_matrix<32x16xsi8, "AOp">, !gpu.mma_matrix<16x8xsi8, "BOp"> -> !gpu.mma_matrix<32x8xi32, "COp">
    return %D : !gpu.mma_matrix<32x8xi32, "COp">
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_mma_int8_op(%arg0: !gpu.mma_matrix<32x16xsi8, "AOp">, %arg1: !gpu.mma_matrix<16x8xsi8, "BOp">, %arg2: !gpu.mma_matrix<32x8xi32, "COp">) -> !gpu.mma_matrix<32x8xi32, "COp"> {
      %0 = gpu.subgroup_mma_compute %arg0, %arg1, %arg2 {a_transpose} : !gpu.mma_matrix<32x16xsi8, "AOp">, !gpu.mma_matrix<16x8xsi8, "BOp"> -> !gpu.mma_matrix<32x8xi32, "COp">
      return %0 : !gpu.mma_matrix<32x8xi32, "COp">
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (!gpu.mma_matrix<32x16xsi8, "AOp">, !gpu.mma_matrix<16x8xsi8, "BOp">, !gpu.mma_matrix<32x8xi32, "COp">) -> !gpu.mma_matrix<32x8xi32, "COp">, sym_name = "gpu_wmma_mma_int8_op"}> ({
    ^bb0(%arg0: !gpu.mma_matrix<32x16xsi8, "AOp">, %arg1: !gpu.mma_matrix<16x8xsi8, "BOp">, %arg2: !gpu.mma_matrix<32x8xi32, "COp">):
      %0 = "gpu.subgroup_mma_compute"(%arg0, %arg1, %arg2) <{a_transpose}> : (!gpu.mma_matrix<32x16xsi8, "AOp">, !gpu.mma_matrix<16x8xsi8, "BOp">, !gpu.mma_matrix<32x8xi32, "COp">) -> !gpu.mma_matrix<32x8xi32, "COp">
      "func.return"(%0) : (!gpu.mma_matrix<32x8xi32, "COp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_compute_accept_1 {
            input: r#"gpu.module @test_module {

  func.func @gpu_wmma_mma_op(%A : !gpu.mma_matrix<16x16xf16, "AOp">, %B : !gpu.mma_matrix<16x16xf16, "BOp">, %C : !gpu.mma_matrix<16x16xf16, "COp">) -> (!gpu.mma_matrix<16x16xf16, "COp">) {
    %D = gpu.subgroup_mma_compute %A, %B, %C {a_transpose} : !gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp"> -> !gpu.mma_matrix<16x16xf16, "COp">
    return %D : !gpu.mma_matrix<16x16xf16, "COp">
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_mma_op(%arg0: !gpu.mma_matrix<16x16xf16, "AOp">, %arg1: !gpu.mma_matrix<16x16xf16, "BOp">, %arg2: !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp"> {
      %0 = gpu.subgroup_mma_compute %arg0, %arg1, %arg2 {a_transpose} : !gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp"> -> !gpu.mma_matrix<16x16xf16, "COp">
      return %0 : !gpu.mma_matrix<16x16xf16, "COp">
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (!gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">, sym_name = "gpu_wmma_mma_op"}> ({
    ^bb0(%arg0: !gpu.mma_matrix<16x16xf16, "AOp">, %arg1: !gpu.mma_matrix<16x16xf16, "BOp">, %arg2: !gpu.mma_matrix<16x16xf16, "COp">):
      %0 = "gpu.subgroup_mma_compute"(%arg0, %arg1, %arg2) <{a_transpose}> : (!gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      "func.return"(%0) : (!gpu.mma_matrix<16x16xf16, "COp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_compute_accept_2 {
            input: r#"gpu.module @test_module {


  func.func @gpu_wmma_mma_loop_op(%arg0: memref<128x128xf16>, %arg1: memref<128x128xf16>, %arg2: memref<128x128xf16>) {
      %c0 = arith.constant 0 : index
      %c128 = arith.constant 128 : index
      %c32 = arith.constant 32 : index
      %0 = gpu.subgroup_mma_load_matrix %arg2[%c0, %c0] {leadDimension = 128 : index} : memref<128x128xf16> -> !gpu.mma_matrix<16x16xf16, "COp">
      cf.br ^bb1(%c0, %0 : index, !gpu.mma_matrix<16x16xf16, "COp">)
    ^bb1(%1: index, %2: !gpu.mma_matrix<16x16xf16, "COp">):  // 2 preds: ^bb0, ^bb2
      %3 = arith.cmpi slt, %1, %c128 : index
      cf.cond_br %3, ^bb2, ^bb3
    ^bb2:  // pred: ^bb1
      %4 = gpu.subgroup_mma_load_matrix %arg0[%c0, %1] {leadDimension = 128 : index} : memref<128x128xf16> -> !gpu.mma_matrix<16x16xf16, "AOp">
      %5 = gpu.subgroup_mma_load_matrix %arg1[%1, %c0] {leadDimension = 128 : index} : memref<128x128xf16> -> !gpu.mma_matrix<16x16xf16, "BOp">
      %6 = gpu.subgroup_mma_compute %4, %5, %2 : !gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp"> -> !gpu.mma_matrix<16x16xf16, "COp">
      %7 = arith.addi %1, %c32 : index
      cf.br ^bb1(%7, %6 : index, !gpu.mma_matrix<16x16xf16, "COp">)
    ^bb3:  // pred: ^bb1
      gpu.subgroup_mma_store_matrix %2, %arg2[%c0, %c0] {leadDimension = 128 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<128x128xf16>
      return
    }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_mma_loop_op(%arg0: memref<128x128xf16>, %arg1: memref<128x128xf16>, %arg2: memref<128x128xf16>) {
      %c0 = arith.constant 0 : index
      %c128 = arith.constant 128 : index
      %c32 = arith.constant 32 : index
      %0 = gpu.subgroup_mma_load_matrix %arg2[%c0, %c0] {leadDimension = 128 : index} : memref<128x128xf16> -> !gpu.mma_matrix<16x16xf16, "COp">
      cf.br ^bb1(%c0, %0 : index, !gpu.mma_matrix<16x16xf16, "COp">)
    ^bb1(%1: index, %2: !gpu.mma_matrix<16x16xf16, "COp">):  // 2 preds: ^bb0, ^bb2
      %3 = arith.cmpi slt, %1, %c128 : index
      cf.cond_br %3, ^bb2, ^bb3
    ^bb2:  // pred: ^bb1
      %4 = gpu.subgroup_mma_load_matrix %arg0[%c0, %1] {leadDimension = 128 : index} : memref<128x128xf16> -> !gpu.mma_matrix<16x16xf16, "AOp">
      %5 = gpu.subgroup_mma_load_matrix %arg1[%1, %c0] {leadDimension = 128 : index} : memref<128x128xf16> -> !gpu.mma_matrix<16x16xf16, "BOp">
      %6 = gpu.subgroup_mma_compute %4, %5, %2 : !gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp"> -> !gpu.mma_matrix<16x16xf16, "COp">
      %7 = arith.addi %1, %c32 : index
      cf.br ^bb1(%7, %6 : index, !gpu.mma_matrix<16x16xf16, "COp">)
    ^bb3:  // pred: ^bb1
      gpu.subgroup_mma_store_matrix %2, %arg2[%c0, %c0] {leadDimension = 128 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<128x128xf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (memref<128x128xf16>, memref<128x128xf16>, memref<128x128xf16>) -> (), sym_name = "gpu_wmma_mma_loop_op"}> ({
    ^bb0(%arg0: memref<128x128xf16>, %arg1: memref<128x128xf16>, %arg2: memref<128x128xf16>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = 128 : index}> : () -> index
      %2 = "arith.constant"() <{value = 32 : index}> : () -> index
      %3 = "gpu.subgroup_mma_load_matrix"(%arg2, %0, %0) <{leadDimension = 128 : index}> : (memref<128x128xf16>, index, index) -> !gpu.mma_matrix<16x16xf16, "COp">
      "cf.br"(%0, %3)[^bb1] : (index, !gpu.mma_matrix<16x16xf16, "COp">) -> ()
    ^bb1(%4: index, %5: !gpu.mma_matrix<16x16xf16, "COp">):  // 2 preds: ^bb0, ^bb2
      %6 = "arith.cmpi"(%4, %1) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%6)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      %7 = "gpu.subgroup_mma_load_matrix"(%arg0, %0, %4) <{leadDimension = 128 : index}> : (memref<128x128xf16>, index, index) -> !gpu.mma_matrix<16x16xf16, "AOp">
      %8 = "gpu.subgroup_mma_load_matrix"(%arg1, %4, %0) <{leadDimension = 128 : index}> : (memref<128x128xf16>, index, index) -> !gpu.mma_matrix<16x16xf16, "BOp">
      %9 = "gpu.subgroup_mma_compute"(%7, %8, %5) : (!gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %10 = "arith.addi"(%4, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "cf.br"(%10, %9)[^bb1] : (index, !gpu.mma_matrix<16x16xf16, "COp">) -> ()
    ^bb3:  // pred: ^bb1
      "gpu.subgroup_mma_store_matrix"(%5, %arg2, %0, %0) <{leadDimension = 128 : index}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<128x128xf16>, index, index) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_compute_cover_0 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (!gpu.mma_matrix<32x16xsi8, "AOp">, !gpu.mma_matrix<16x8xsi8, "BOp">, !gpu.mma_matrix<32x8xi32, "COp">) -> !gpu.mma_matrix<32x8xi32, "COp">, sym_name = "gpu_wmma_mma_int8_op"}> ({
    ^bb0(%arg0: !gpu.mma_matrix<32x16xsi8, "AOp">, %arg1: !gpu.mma_matrix<16x8xsi8, "BOp">, %arg2: !gpu.mma_matrix<32x8xi32, "COp">):
      %0 = "gpu.subgroup_mma_compute"(%arg0, %arg1, %arg2) <{a_transpose, b_transpose = unit}> : (!gpu.mma_matrix<32x16xsi8, "AOp">, !gpu.mma_matrix<16x8xsi8, "BOp">, !gpu.mma_matrix<32x8xi32, "COp">) -> !gpu.mma_matrix<32x8xi32, "COp">
      "func.return"(%0) : (!gpu.mma_matrix<32x8xi32, "COp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_mma_int8_op(%arg0: !gpu.mma_matrix<32x16xsi8, "AOp">, %arg1: !gpu.mma_matrix<16x8xsi8, "BOp">, %arg2: !gpu.mma_matrix<32x8xi32, "COp">) -> !gpu.mma_matrix<32x8xi32, "COp"> {
      %0 = gpu.subgroup_mma_compute %arg0, %arg1, %arg2 {a_transpose, b_transpose} : !gpu.mma_matrix<32x16xsi8, "AOp">, !gpu.mma_matrix<16x8xsi8, "BOp"> -> !gpu.mma_matrix<32x8xi32, "COp">
      return %0 : !gpu.mma_matrix<32x8xi32, "COp">
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (!gpu.mma_matrix<32x16xsi8, "AOp">, !gpu.mma_matrix<16x8xsi8, "BOp">, !gpu.mma_matrix<32x8xi32, "COp">) -> !gpu.mma_matrix<32x8xi32, "COp">, sym_name = "gpu_wmma_mma_int8_op"}> ({
    ^bb0(%arg0: !gpu.mma_matrix<32x16xsi8, "AOp">, %arg1: !gpu.mma_matrix<16x8xsi8, "BOp">, %arg2: !gpu.mma_matrix<32x8xi32, "COp">):
      %0 = "gpu.subgroup_mma_compute"(%arg0, %arg1, %arg2) <{a_transpose, b_transpose}> : (!gpu.mma_matrix<32x16xsi8, "AOp">, !gpu.mma_matrix<16x8xsi8, "BOp">, !gpu.mma_matrix<32x8xi32, "COp">) -> !gpu.mma_matrix<32x8xi32, "COp">
      "func.return"(%0) : (!gpu.mma_matrix<32x8xi32, "COp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
