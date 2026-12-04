#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx.cvt.packed.even.indexed_to_f32`: AVX: Convert packed BF16/F16 even-indexed elements into packed F32 Data.
///
/// #### From the Intel Intrinsics Guide:
///
/// Convert packed BF16 or F16 (16-bit) floating-point even-indexed elements stored at
/// memory locations starting at location `__A` to packed single-precision
/// (32-bit) floating-point elements, and store the results in `dst`.
///
/// Example:
/// ```mlir
/// %dst = x86.avx.cvt.packed.even.indexed_to_f32 %a : memref<16xbf16> -> vector<8xf32>
/// %dst = x86.avx.cvt.packed.even.indexed_to_f32 %a : memref<16xf16> -> vector<8xf32>
/// ```
#[mlir::op(
    "x86.avx.cvt.packed.even.indexed_to_f32",
    format = "$a attr-dict`:` type($a)`->` type($dst)",
    results(dst),
    traits(X86IntrinsicOp),
    effects(read(op)),
    kinds(
        operands = [K::MemRef],
        results = [K::Vector]
    ),
    types(
        "a" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F16)
            ]))
        ]),
        "dst" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ])
    )
)]
pub struct CvtPackedEvenIndexedToF32Op<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    pub a_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept avx_cvt_packed_even_indexed_to_f32_accept_0 {
            input: r#"!vec = vector<8xf32>
!memrefA = memref<1x1x1xbf16>
!memrefB = memref<1x8x2xbf16>

func.func @negative_fma_operand_has_multiple_consumer(
  %arg0: !memrefA, %arg1: !memrefA, %arg2: !memrefB,
  %arg3: !memrefA, %arg4: !memrefB, %arg5: !vec) -> !vec
{
  %0 = x86.avx.bcst_to_f32.packed %arg0 : !memrefA -> !vec
  %1 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg2 : !memrefB -> !vec
  %2 = vector.fma %0, %1, %arg5 : !vec
  %3 = x86.avx.bcst_to_f32.packed %arg1 : !memrefA -> !vec
  %4 = x86.avx.cvt.packed.even.indexed_to_f32 %arg2 : !memrefB -> !vec
  %5 = vector.fma %3, %4, %2 : !vec
  %7 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg4 : !memrefB -> !vec
  %8 = vector.fma %3, %7, %arg5 : !vec
  %9 = x86.avx.bcst_to_f32.packed %arg3 : !memrefA -> !vec
  %10 = x86.avx.cvt.packed.even.indexed_to_f32 %arg4 : !memrefB -> !vec
  %11 = vector.fma %9, %10, %8 : !vec
  %12 = vector.fma %5, %11, %arg5 : !vec
  return %12 : !vec
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.x86.shuffle_vector_fma_ops
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @negative_fma_operand_has_multiple_consumer(%arg0: memref<1x1x1xbf16>, %arg1: memref<1x1x1xbf16>, %arg2: memref<1x8x2xbf16>, %arg3: memref<1x1x1xbf16>, %arg4: memref<1x8x2xbf16>, %arg5: vector<8xf32>) -> vector<8xf32> {
    %0 = x86.avx.bcst_to_f32.packed %arg0 : memref<1x1x1xbf16> -> vector<8xf32>
    %1 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg2 : memref<1x8x2xbf16> -> vector<8xf32>
    %2 = vector.fma %0, %1, %arg5 : vector<8xf32>
    %3 = x86.avx.bcst_to_f32.packed %arg1 : memref<1x1x1xbf16> -> vector<8xf32>
    %4 = x86.avx.cvt.packed.even.indexed_to_f32 %arg2 : memref<1x8x2xbf16> -> vector<8xf32>
    %5 = vector.fma %3, %4, %2 : vector<8xf32>
    %6 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg4 : memref<1x8x2xbf16> -> vector<8xf32>
    %7 = vector.fma %3, %6, %arg5 : vector<8xf32>
    %8 = x86.avx.bcst_to_f32.packed %arg3 : memref<1x1x1xbf16> -> vector<8xf32>
    %9 = x86.avx.cvt.packed.even.indexed_to_f32 %arg4 : memref<1x8x2xbf16> -> vector<8xf32>
    %10 = vector.fma %8, %9, %7 : vector<8xf32>
    %11 = vector.fma %5, %10, %arg5 : vector<8xf32>
    return %11 : vector<8xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.x86.shuffle_vector_fma_ops
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1x1x1xbf16>, memref<1x1x1xbf16>, memref<1x8x2xbf16>, memref<1x1x1xbf16>, memref<1x8x2xbf16>, vector<8xf32>) -> vector<8xf32>, sym_name = "negative_fma_operand_has_multiple_consumer"}> ({
  ^bb0(%arg1: memref<1x1x1xbf16>, %arg2: memref<1x1x1xbf16>, %arg3: memref<1x8x2xbf16>, %arg4: memref<1x1x1xbf16>, %arg5: memref<1x8x2xbf16>, %arg6: vector<8xf32>):
    %1 = "x86.avx.bcst_to_f32.packed"(%arg1) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %2 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg3) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %3 = "vector.fma"(%1, %2, %arg6) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %4 = "x86.avx.bcst_to_f32.packed"(%arg2) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %5 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg3) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %6 = "vector.fma"(%4, %5, %3) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %7 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg5) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %8 = "vector.fma"(%4, %7, %arg6) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %9 = "x86.avx.bcst_to_f32.packed"(%arg4) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %10 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg5) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %11 = "vector.fma"(%9, %10, %8) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %12 = "vector.fma"(%6, %11, %arg6) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "func.return"(%12) : (vector<8xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.x86.shuffle_vector_fma_ops"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept avx_cvt_packed_even_indexed_to_f32_accept_1 {
            input: r#"!vec = vector<8xf32>
!memrefA = memref<1x1x1xbf16>
!memrefB = memref<1x8x2xbf16>

func.func @negative_fma_has_multiple_consumer(
  %arg0: !memrefA, %arg1: !memrefA, %arg2: !memrefB, %arg3: !memrefA,
  %arg4: !memrefA, %arg5: !memrefB, %arg6: !vec) -> !vec
{
  %0 = x86.avx.bcst_to_f32.packed %arg0 : !memrefA -> !vec
  %1 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg2 : !memrefB -> !vec
  %2 = vector.fma %0, %1, %arg6 : !vec
  %3 = x86.avx.bcst_to_f32.packed %arg1 : !memrefA -> !vec
  %4 = x86.avx.cvt.packed.even.indexed_to_f32 %arg2 : !memrefB -> !vec
  %5 = vector.fma %3, %4, %2 : !vec
  %6 = x86.avx.bcst_to_f32.packed %arg3 : !memrefA -> !vec
  %7 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg5 : !memrefB -> !vec
  %8 = vector.fma %6, %7, %5 : !vec
  %9 = x86.avx.bcst_to_f32.packed %arg4 : !memrefA -> !vec
  %10 = x86.avx.cvt.packed.even.indexed_to_f32 %arg5 : !memrefB -> !vec
  %11 = vector.fma %9, %10, %8 : !vec
  %12 = vector.fma %5, %11, %arg6 : !vec
  return %12 : !vec
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.x86.shuffle_vector_fma_ops
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @negative_fma_has_multiple_consumer(%arg0: memref<1x1x1xbf16>, %arg1: memref<1x1x1xbf16>, %arg2: memref<1x8x2xbf16>, %arg3: memref<1x1x1xbf16>, %arg4: memref<1x1x1xbf16>, %arg5: memref<1x8x2xbf16>, %arg6: vector<8xf32>) -> vector<8xf32> {
    %0 = x86.avx.bcst_to_f32.packed %arg0 : memref<1x1x1xbf16> -> vector<8xf32>
    %1 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg2 : memref<1x8x2xbf16> -> vector<8xf32>
    %2 = vector.fma %0, %1, %arg6 : vector<8xf32>
    %3 = x86.avx.bcst_to_f32.packed %arg1 : memref<1x1x1xbf16> -> vector<8xf32>
    %4 = x86.avx.cvt.packed.even.indexed_to_f32 %arg2 : memref<1x8x2xbf16> -> vector<8xf32>
    %5 = vector.fma %3, %4, %2 : vector<8xf32>
    %6 = x86.avx.bcst_to_f32.packed %arg3 : memref<1x1x1xbf16> -> vector<8xf32>
    %7 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg5 : memref<1x8x2xbf16> -> vector<8xf32>
    %8 = vector.fma %6, %7, %5 : vector<8xf32>
    %9 = x86.avx.bcst_to_f32.packed %arg4 : memref<1x1x1xbf16> -> vector<8xf32>
    %10 = x86.avx.cvt.packed.even.indexed_to_f32 %arg5 : memref<1x8x2xbf16> -> vector<8xf32>
    %11 = vector.fma %9, %10, %8 : vector<8xf32>
    %12 = vector.fma %5, %11, %arg6 : vector<8xf32>
    return %12 : vector<8xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.x86.shuffle_vector_fma_ops
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1x1x1xbf16>, memref<1x1x1xbf16>, memref<1x8x2xbf16>, memref<1x1x1xbf16>, memref<1x1x1xbf16>, memref<1x8x2xbf16>, vector<8xf32>) -> vector<8xf32>, sym_name = "negative_fma_has_multiple_consumer"}> ({
  ^bb0(%arg1: memref<1x1x1xbf16>, %arg2: memref<1x1x1xbf16>, %arg3: memref<1x8x2xbf16>, %arg4: memref<1x1x1xbf16>, %arg5: memref<1x1x1xbf16>, %arg6: memref<1x8x2xbf16>, %arg7: vector<8xf32>):
    %1 = "x86.avx.bcst_to_f32.packed"(%arg1) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %2 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg3) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %3 = "vector.fma"(%1, %2, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %4 = "x86.avx.bcst_to_f32.packed"(%arg2) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %5 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg3) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %6 = "vector.fma"(%4, %5, %3) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %7 = "x86.avx.bcst_to_f32.packed"(%arg4) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %8 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg6) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %9 = "vector.fma"(%7, %8, %6) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %10 = "x86.avx.bcst_to_f32.packed"(%arg5) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %11 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg6) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %12 = "vector.fma"(%10, %11, %9) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %13 = "vector.fma"(%6, %12, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "func.return"(%13) : (vector<8xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.x86.shuffle_vector_fma_ops"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept avx_cvt_packed_even_indexed_to_f32_accept_2 {
            input: r#"!vec = vector<8xf32>
!memrefA = memref<1x1x1xbf16>
!memrefB = memref<1x8x2xbf16>

func.func @shuffle_fma_with_rhs_as_even.index_to_f32(
  %arg0: !memrefA, %arg1: !memrefA, %arg2: !memrefB, %arg3: !memrefA,
  %arg4: !memrefA, %arg5: !memrefB, %arg6: !vec) -> !vec
{
  %0 = x86.avx.bcst_to_f32.packed %arg0 : !memrefA -> !vec
  %1 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg2 : !memrefB -> !vec
  %2 = vector.fma %0, %1, %arg6 : !vec
  %3 = x86.avx.bcst_to_f32.packed %arg1 : !memrefA -> !vec
  %4 = x86.avx.cvt.packed.even.indexed_to_f32 %arg2 : !memrefB -> !vec
  %5 = vector.fma %3, %4, %2 : !vec
  %6 = x86.avx.bcst_to_f32.packed %arg3 : !memrefA -> !vec
  %7 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg5 : !memrefB -> !vec
  %8 = vector.fma %6, %7, %arg6 : !vec
  %9 = x86.avx.bcst_to_f32.packed %arg4 : !memrefA -> !vec
  %10 = x86.avx.cvt.packed.even.indexed_to_f32 %arg5 : !memrefB -> !vec
  %11 = vector.fma %9, %10, %8 : !vec
  %12 = vector.fma %5, %11, %arg6 : !vec
  return %12 : !vec
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.x86.shuffle_vector_fma_ops
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @shuffle_fma_with_rhs_as_even.index_to_f32(%arg0: memref<1x1x1xbf16>, %arg1: memref<1x1x1xbf16>, %arg2: memref<1x8x2xbf16>, %arg3: memref<1x1x1xbf16>, %arg4: memref<1x1x1xbf16>, %arg5: memref<1x8x2xbf16>, %arg6: vector<8xf32>) -> vector<8xf32> {
    %0 = x86.avx.bcst_to_f32.packed %arg0 : memref<1x1x1xbf16> -> vector<8xf32>
    %1 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg2 : memref<1x8x2xbf16> -> vector<8xf32>
    %2 = vector.fma %0, %1, %arg6 : vector<8xf32>
    %3 = x86.avx.bcst_to_f32.packed %arg1 : memref<1x1x1xbf16> -> vector<8xf32>
    %4 = x86.avx.cvt.packed.even.indexed_to_f32 %arg2 : memref<1x8x2xbf16> -> vector<8xf32>
    %5 = vector.fma %3, %4, %2 : vector<8xf32>
    %6 = x86.avx.bcst_to_f32.packed %arg3 : memref<1x1x1xbf16> -> vector<8xf32>
    %7 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg5 : memref<1x8x2xbf16> -> vector<8xf32>
    %8 = vector.fma %6, %7, %arg6 : vector<8xf32>
    %9 = x86.avx.bcst_to_f32.packed %arg4 : memref<1x1x1xbf16> -> vector<8xf32>
    %10 = x86.avx.cvt.packed.even.indexed_to_f32 %arg5 : memref<1x8x2xbf16> -> vector<8xf32>
    %11 = vector.fma %9, %10, %8 : vector<8xf32>
    %12 = vector.fma %5, %11, %arg6 : vector<8xf32>
    return %12 : vector<8xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.x86.shuffle_vector_fma_ops
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1x1x1xbf16>, memref<1x1x1xbf16>, memref<1x8x2xbf16>, memref<1x1x1xbf16>, memref<1x1x1xbf16>, memref<1x8x2xbf16>, vector<8xf32>) -> vector<8xf32>, sym_name = "shuffle_fma_with_rhs_as_even.index_to_f32"}> ({
  ^bb0(%arg1: memref<1x1x1xbf16>, %arg2: memref<1x1x1xbf16>, %arg3: memref<1x8x2xbf16>, %arg4: memref<1x1x1xbf16>, %arg5: memref<1x1x1xbf16>, %arg6: memref<1x8x2xbf16>, %arg7: vector<8xf32>):
    %1 = "x86.avx.bcst_to_f32.packed"(%arg1) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %2 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg3) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %3 = "vector.fma"(%1, %2, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %4 = "x86.avx.bcst_to_f32.packed"(%arg2) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %5 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg3) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %6 = "vector.fma"(%4, %5, %3) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %7 = "x86.avx.bcst_to_f32.packed"(%arg4) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %8 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg6) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %9 = "vector.fma"(%7, %8, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %10 = "x86.avx.bcst_to_f32.packed"(%arg5) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %11 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg6) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %12 = "vector.fma"(%10, %11, %9) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %13 = "vector.fma"(%6, %12, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "func.return"(%13) : (vector<8xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.x86.shuffle_vector_fma_ops"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
