#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Targeted mapping of a linalg.copy / tensor.pad operation on tensors to a GPU
/// thread mapping.
///
/// This operation implements a greedy heuristic that determines a good
/// distribution of threads to break down the copy/pad operation into.
/// The heuristic is driven by considerations related to the underlying
/// architecture for which good high-level decisions are needed assuming certain
/// hardware features. Relevant features are exposed via first-class attributes
/// to control the behavior of the transformation at a high level.
///
/// For now, a single heuristic is implemented and can be extended on a per-need
/// basis.
///
/// #### Return modes
///
/// This operation fails definitely if there is an unsupported op (i.e., not
/// linalg.copy / tensor.pad) among the targeted op. Otherwise, the operation
/// always succeeds and returns a handle to the relevant tiled linalg.copy /
/// tensor.pad op and the enclosing scf.forall op.
#[mlir::op(
    "transform.structured.gpu.map_copy_to_threads",
    format = "$target `total_num_threads` `=` $total_num_threads `desired_bit_alignment` `=` $desired_bit_alignment attr-dict `:` functional-type($target, $forall_op $tiled_op)",
    results(
        forall_op,
        tiled_op
    )
)]
pub struct MapCopyToThreadsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub total_num_threads: Attribute<'a>,
    #[attr(int = "i64")]
    pub desired_bit_alignment: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub forall_op: Type<'a>,
    pub tiled_op: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_gpu_map_copy_to_threads_upstream {
            input: r#"!tt = tensor<8xf16>
module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.copy"]} in %arg1
      : (!transform.any_op) -> !transform.any_op
    transform.structured.gpu.map_copy_to_threads %0
      total_num_threads = 32 desired_bit_alignment = 128
        : (!transform.any_op) -> (!transform.op<"scf.forall">, !transform.op<"linalg.copy">)
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.copy"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %forall_op, %tiled_op = transform.structured.gpu.map_copy_to_threads %0 total_num_threads = 32 desired_bit_alignment = 128 : (!transform.any_op) -> (!transform.op<"scf.forall">, !transform.op<"linalg.copy">)
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.copy"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.structured.gpu.map_copy_to_threads"(%0) <{desired_bit_alignment = 128 : i64, total_num_threads = 32 : i64}> : (!transform.any_op) -> (!transform.op<"scf.forall">, !transform.op<"linalg.copy">)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
