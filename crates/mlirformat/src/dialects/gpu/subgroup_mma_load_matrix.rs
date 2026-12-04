#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_mma_load_matrix`: GPU warp synchronous matrix load
///
/// The `gpu.subgroup_mma_load_matrix` operation loads a matrix collectively
/// using all the threads in a subgroup.
///
/// This operation takes a memref as its first operand: it is the source matrix
/// from which data is to be loaded. The op returns a `!gpu.mma_matrix`. The
/// source memref can be in global memory or shared memory. The load address is
/// determined using `indices`. The matrix being loaded into is the result.  The
/// `leadDimension` attribute specifies the leading dimension size of the source
/// matrix which eventually allows the lowering to determine the size of each
/// row.  If the `transpose` attribute is present then the op does a transposed load.
///
/// The memory indices along each dimension must be in-bounds for that dimension
/// as with an ordinary `memref.load`.
///
/// For integer types, the resulting `!gpu.mma_matrix` type needs to specify the
/// signedness of the data if the matrix type is an `A` or `B` operand for
/// `gpu.subgroup_mma_compute`.
///
/// This op is often meant to be used along with `gpu.subgroup_mma_store_matrix` and
/// `gpu.subgroup_mma_compute`.
///
/// Example:
///
/// ```mlir
///  %0 = gpu.subgroup_mma_load_matrix src[%i,%j] : {leadDimension = 32 : i32}
///       : memref<32x32xf16, 3>, !gpu.mma_matrix<16x16xf16, "AOp">
/// ```
#[mlir::op(
    "gpu.subgroup_mma_load_matrix",
    format = "$srcMemref`[`$indices`]` attr-dict `:` type($srcMemref) `->` type($res)",
    results(res),
    effects(
        read(op),
        read(operand = 0)
    ),
    ods(
        "leadDimension" = C::Index,
        "transpose" = C::Unit
    ),
    types(
        "srcMemref" = Tp::And(&[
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
pub struct SubgroupMmaLoadMatrixOp<'a> {
    #[slot(src_memref_ty, name = "srcMemref")]
    pub src_memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "leadDimension", int = "index")]
    pub lead_dimension: Attribute<'a>,
    pub transpose: bool,
    pub src_memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_mma_load_matrix_accept_0 {
            input: r#"gpu.module @test_module {

  func.func @gpu_wmma_f64_load_op() -> (!gpu.mma_matrix<8x4xf64, "AOp">) {
    %wg = memref.alloca() {alignment = 32} : memref<32x32xf64, 3>
    %i = arith.constant 16 : index
    %j = arith.constant 16 : index
    %0 = gpu.subgroup_mma_load_matrix %wg[%i, %j] {leadDimension = 32 : index} : memref<32x32xf64, 3> -> !gpu.mma_matrix<8x4xf64, "AOp">
    return %0 : !gpu.mma_matrix<8x4xf64, "AOp">
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_f64_load_op() -> !gpu.mma_matrix<8x4xf64, "AOp"> {
      %alloca = memref.alloca() {alignment = 32 : i64} : memref<32x32xf64, 3>
      %c16 = arith.constant 16 : index
      %c16_0 = arith.constant 16 : index
      %0 = gpu.subgroup_mma_load_matrix %alloca[%c16, %c16_0] {leadDimension = 32 : index} : memref<32x32xf64, 3> -> !gpu.mma_matrix<8x4xf64, "AOp">
      return %0 : !gpu.mma_matrix<8x4xf64, "AOp">
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = () -> !gpu.mma_matrix<8x4xf64, "AOp">, sym_name = "gpu_wmma_f64_load_op"}> ({
      %0 = "memref.alloca"() <{alignment = 32 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x32xf64, 3>
      %1 = "arith.constant"() <{value = 16 : index}> : () -> index
      %2 = "arith.constant"() <{value = 16 : index}> : () -> index
      %3 = "gpu.subgroup_mma_load_matrix"(%0, %1, %2) <{leadDimension = 32 : index}> : (memref<32x32xf64, 3>, index, index) -> !gpu.mma_matrix<8x4xf64, "AOp">
      "func.return"(%3) : (!gpu.mma_matrix<8x4xf64, "AOp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_load_matrix_accept_1 {
            input: r#"gpu.module @test_module {

  func.func @gpu_wmma_load_op() -> (!gpu.mma_matrix<16x16xf16, "AOp">) {
    %wg = memref.alloca() {alignment = 32} : memref<32x32xf16, 3>
    %i = arith.constant 16 : index
    %j = arith.constant 16 : index
    %0 = gpu.subgroup_mma_load_matrix %wg[%i, %j] {leadDimension = 32 : index, transpose} : memref<32x32xf16, 3> -> !gpu.mma_matrix<16x16xf16, "AOp">

    return %0 : !gpu.mma_matrix<16x16xf16, "AOp">
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_load_op() -> !gpu.mma_matrix<16x16xf16, "AOp"> {
      %alloca = memref.alloca() {alignment = 32 : i64} : memref<32x32xf16, 3>
      %c16 = arith.constant 16 : index
      %c16_0 = arith.constant 16 : index
      %0 = gpu.subgroup_mma_load_matrix %alloca[%c16, %c16_0] {leadDimension = 32 : index, transpose} : memref<32x32xf16, 3> -> !gpu.mma_matrix<16x16xf16, "AOp">
      return %0 : !gpu.mma_matrix<16x16xf16, "AOp">
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = () -> !gpu.mma_matrix<16x16xf16, "AOp">, sym_name = "gpu_wmma_load_op"}> ({
      %0 = "memref.alloca"() <{alignment = 32 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x32xf16, 3>
      %1 = "arith.constant"() <{value = 16 : index}> : () -> index
      %2 = "arith.constant"() <{value = 16 : index}> : () -> index
      %3 = "gpu.subgroup_mma_load_matrix"(%0, %1, %2) <{leadDimension = 32 : index, transpose}> : (memref<32x32xf16, 3>, index, index) -> !gpu.mma_matrix<16x16xf16, "AOp">
      "func.return"(%3) : (!gpu.mma_matrix<16x16xf16, "AOp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_load_matrix_accept_2 {
            input: r#"gpu.module @test_module {

  func.func @gpu_wmma_int8_load_op() -> (!gpu.mma_matrix<16x16xsi8, "AOp">) {
    %wg = memref.alloca() {alignment = 32} : memref<32x32xi8, 3>
    %i = arith.constant 16 : index
    %j = arith.constant 16 : index
    %0 = gpu.subgroup_mma_load_matrix %wg[%i, %j] {leadDimension = 32 : index, transpose} : memref<32x32xi8, 3> -> !gpu.mma_matrix<16x16xsi8, "AOp">

    return %0 : !gpu.mma_matrix<16x16xsi8, "AOp">
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_int8_load_op() -> !gpu.mma_matrix<16x16xsi8, "AOp"> {
      %alloca = memref.alloca() {alignment = 32 : i64} : memref<32x32xi8, 3>
      %c16 = arith.constant 16 : index
      %c16_0 = arith.constant 16 : index
      %0 = gpu.subgroup_mma_load_matrix %alloca[%c16, %c16_0] {leadDimension = 32 : index, transpose} : memref<32x32xi8, 3> -> !gpu.mma_matrix<16x16xsi8, "AOp">
      return %0 : !gpu.mma_matrix<16x16xsi8, "AOp">
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = () -> !gpu.mma_matrix<16x16xsi8, "AOp">, sym_name = "gpu_wmma_int8_load_op"}> ({
      %0 = "memref.alloca"() <{alignment = 32 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x32xi8, 3>
      %1 = "arith.constant"() <{value = 16 : index}> : () -> index
      %2 = "arith.constant"() <{value = 16 : index}> : () -> index
      %3 = "gpu.subgroup_mma_load_matrix"(%0, %1, %2) <{leadDimension = 32 : index, transpose}> : (memref<32x32xi8, 3>, index, index) -> !gpu.mma_matrix<16x16xsi8, "AOp">
      "func.return"(%3) : (!gpu.mma_matrix<16x16xsi8, "AOp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_load_matrix_cover_0 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = () -> !gpu.mma_matrix<8x4xf64, "AOp">, sym_name = "gpu_wmma_f64_load_op"}> ({
      %0 = "memref.alloca"() <{alignment = 32 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x32xf64, 3>
      %1 = "arith.constant"() <{value = 16 : index}> : () -> index
      %2 = "arith.constant"() <{value = 16 : index}> : () -> index
      %3 = "gpu.subgroup_mma_load_matrix"(%0) <{leadDimension = 32 : index}> : (memref<32x32xf64, 3>) -> !gpu.mma_matrix<8x4xf64, "AOp">
      "func.return"(%3) : (!gpu.mma_matrix<8x4xf64, "AOp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_f64_load_op() -> !gpu.mma_matrix<8x4xf64, "AOp"> {
      %alloca = memref.alloca() {alignment = 32 : i64} : memref<32x32xf64, 3>
      %c16 = arith.constant 16 : index
      %c16_0 = arith.constant 16 : index
      %0 = gpu.subgroup_mma_load_matrix %alloca[] {leadDimension = 32 : index} : memref<32x32xf64, 3> -> !gpu.mma_matrix<8x4xf64, "AOp">
      return %0 : !gpu.mma_matrix<8x4xf64, "AOp">
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = () -> !gpu.mma_matrix<8x4xf64, "AOp">, sym_name = "gpu_wmma_f64_load_op"}> ({
      %0 = "memref.alloca"() <{alignment = 32 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x32xf64, 3>
      %1 = "arith.constant"() <{value = 16 : index}> : () -> index
      %2 = "arith.constant"() <{value = 16 : index}> : () -> index
      %3 = "gpu.subgroup_mma_load_matrix"(%0) <{leadDimension = 32 : index}> : (memref<32x32xf64, 3>) -> !gpu.mma_matrix<8x4xf64, "AOp">
      "func.return"(%3) : (!gpu.mma_matrix<8x4xf64, "AOp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
