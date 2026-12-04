#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_mma_insert_thread_local`: Insert a value into GPU warp by invocation and indices
///
/// The `gpu.subgroup_mma_insert_thread_local` operation inserts a value to `!gpu.mma_matrix`
/// that is stored at subgroup level.
///
/// This operation takes scalar value as its first operand and `!gpu.mma_matrix`
/// as its second operand. The op inserts the scalar value to the matrix.
///
/// Since `matrix` is packed into the the threads within a subgroup, `indices` are
/// the indices into the values stored by each thread. That is, an index of 0 (or [0, 0])
/// does not necessarily refer to the first element of the matrix, but the first element
/// that a particular thread holds.
///
/// The mapping of matrix elements to threads is not defined by this operation and may
/// not be defined by some lowerings (such as the lowering to SPIR-V). However, if the
/// size of the subgroup is S, then `subgroup_mma_insert_thread_local` at each index in
/// `[0, (M * N) / S)` will have the entire matrix inserted across the subgroup.
///
/// The op returns `!gpu.mma_matrix` with the updated value.
///
/// Example:
///
/// ```mlir
/// %c0 = arith.constant 0 : index
/// %s0 = gpu.subgroup_mma_insert_thread_local %val, %m[%c0] : f16, !gpu.mma_matrix<16x16xf16, "COp">
///         -> !gpu.mma_matrix<16x16xf16, "COp">
/// ```
#[mlir::op(
    "gpu.subgroup_mma_insert_thread_local",
    format = "$value`,` $matrix`[`$indices`]` attr-dict `:` type($value)`,` type($matrix) `->` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "value" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat
        ]),
        "indices" = Tp::Index
    )
)]
pub struct SubgroupMmaInsertThreadLocalOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[dtype(el = matrix_ty)]
    pub value_ty: Type<'a>,
    pub matrix_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_mma_insert_thread_local_doc {
            input: r#"func.func @f(%val: f16, %m: !gpu.mma_matrix<16x16xf16, "COp">) {
  %c0 = arith.constant 0 : index
  %s0 = gpu.subgroup_mma_insert_thread_local %val, %m[%c0] : f16, !gpu.mma_matrix<16x16xf16, "COp">
          -> !gpu.mma_matrix<16x16xf16, "COp">
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f16, %arg1: !gpu.mma_matrix<16x16xf16, "COp">) {
    %c0 = arith.constant 0 : index
    %0 = gpu.subgroup_mma_insert_thread_local %arg0, %arg1[%c0] : f16, !gpu.mma_matrix<16x16xf16, "COp"> -> !gpu.mma_matrix<16x16xf16, "COp">
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f16, !gpu.mma_matrix<16x16xf16, "COp">) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f16, %arg1: !gpu.mma_matrix<16x16xf16, "COp">):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "gpu.subgroup_mma_insert_thread_local"(%arg0, %arg1, %0) : (f16, !gpu.mma_matrix<16x16xf16, "COp">, index) -> !gpu.mma_matrix<16x16xf16, "COp">
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_insert_thread_local_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f16, !gpu.mma_matrix<16x16xf16, "COp">) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f16, %arg1: !gpu.mma_matrix<16x16xf16, "COp">):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "gpu.subgroup_mma_insert_thread_local"(%arg0, %arg1) : (f16, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: f16, %arg1: !gpu.mma_matrix<16x16xf16, "COp">) {
    %c0 = arith.constant 0 : index
    %0 = gpu.subgroup_mma_insert_thread_local %arg0, %arg1[] : f16, !gpu.mma_matrix<16x16xf16, "COp"> -> !gpu.mma_matrix<16x16xf16, "COp">
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f16, !gpu.mma_matrix<16x16xf16, "COp">) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f16, %arg1: !gpu.mma_matrix<16x16xf16, "COp">):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "gpu.subgroup_mma_insert_thread_local"(%arg0, %arg1) : (f16, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
