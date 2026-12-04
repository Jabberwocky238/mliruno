#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_mma_extract_thread_local`: Extract a value from GPU warp by invocation and indices
///
/// The `gpu.subgroup_mma_extract_thread_local` operation extracts a value from `!gpu.mma_matrix`
/// that is stored at subgroup level.
///
/// This operation takes `!gpu.mma_matrix` as its first operand. It is the source
/// matrix across a subgroup. The op returns a scalar value stored in the invocation
/// in the subgroup.
///
/// Since `matrix` is packed into the the threads within a subgroup, `indices` are
/// the indices into the values stored by each thread. That is, an index of 0 (or [0, 0])
/// does not necessarily refer to the first element of the matrix, but the first element
/// that a particular thread holds.
///
/// The mapping of matrix elements to threads is not defined by this operation and may
/// not be defined by some lowerings (such as the lowering to SPIR-V). However, if the
/// size of the subgroup is S, then `subgroup_mma_extract_thread_local` at each index in
/// `[0, (M * N) / S)` will have the entire matrix extracted across the subgroup.
///
/// Example:
///
/// ```mlir
/// %c0 = arith.constant 0 : index
/// %val = gpu.subgroup_mma_extract_thread_local %m[%c0] : !gpu.mma_matrix<16x16xf32, "AOp"> -> f32
/// ```
#[mlir::op(
    "gpu.subgroup_mma_extract_thread_local",
    format = "$matrix`[`$indices`]` attr-dict `:` type($matrix) `->` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "indices" = Tp::Index,
        "res" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat
        ])
    )
)]
pub struct SubgroupMmaExtractThreadLocalOp<'a> {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub matrix_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(el = matrix_ty)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_mma_extract_thread_local_doc {
            input: r#"func.func @f(%m: !gpu.mma_matrix<16x16xf32, "AOp">) {
  %c0 = arith.constant 0 : index
  %val = gpu.subgroup_mma_extract_thread_local %m[%c0] : !gpu.mma_matrix<16x16xf32, "AOp"> -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.mma_matrix<16x16xf32, "AOp">) {
    %c0 = arith.constant 0 : index
    %0 = gpu.subgroup_mma_extract_thread_local %arg0[%c0] : !gpu.mma_matrix<16x16xf32, "AOp"> -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.mma_matrix<16x16xf32, "AOp">) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.mma_matrix<16x16xf32, "AOp">):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "gpu.subgroup_mma_extract_thread_local"(%arg0, %0) : (!gpu.mma_matrix<16x16xf32, "AOp">, index) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_extract_thread_local_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.mma_matrix<16x16xf32, "AOp">) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.mma_matrix<16x16xf32, "AOp">):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "gpu.subgroup_mma_extract_thread_local"(%arg0) : (!gpu.mma_matrix<16x16xf32, "AOp">) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !gpu.mma_matrix<16x16xf32, "AOp">) {
    %c0 = arith.constant 0 : index
    %0 = gpu.subgroup_mma_extract_thread_local %arg0[] : !gpu.mma_matrix<16x16xf32, "AOp"> -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!gpu.mma_matrix<16x16xf32, "AOp">) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.mma_matrix<16x16xf32, "AOp">):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "gpu.subgroup_mma_extract_thread_local"(%arg0) : (!gpu.mma_matrix<16x16xf32, "AOp">) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
