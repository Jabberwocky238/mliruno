#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Decompose winograd operations. It will convert filter, input and output
/// transform operations into a combination of scf, tensor, and linalg
/// equivalent operations. Before applying this transform operations, users
/// need to tile winograd transform operations into supported sizes.
///
/// #### Return modes:
///
/// This operation fails if `target` is unsupported. Otherwise, the operation
/// succeeds and returns a handle of the sequence that replaces the original
/// operations.
#[mlir::op(
    "transform.structured.decompose_winograd_op",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed)
)]
pub struct DecomposeWinogradOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_decompose_winograd_op_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.winograd_filter_transform"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %2 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %3, %loop3:2 = transform.structured.tile_using_for %2 tile_sizes [0, 0, 1, 1, 0, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    %4 = transform.structured.match ops{["linalg.winograd_output_transform"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %5, %loop5:2 = transform.structured.tile_using_for %4 tile_sizes [0, 0, 1, 1, 0, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    %7 = transform.structured.decompose_winograd_op %0 : (!transform.any_op) -> (!transform.any_op)
    %8 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %3 : (!transform.any_op) -> !transform.any_op
    %9 = transform.structured.decompose_winograd_op %8 : (!transform.any_op) -> (!transform.any_op)
    %10 = transform.structured.match ops{["linalg.winograd_output_transform"]} in %5 : (!transform.any_op) -> !transform.any_op
    %11 = transform.structured.decompose_winograd_op %10 : (!transform.any_op) -> (!transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.winograd_filter_transform"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %tiled_linalg_op, %loops:2 = transform.structured.tile_using_for %1 tile_sizes [0, 0, 1, 1, 0, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    %2 = transform.structured.match ops{["linalg.winograd_output_transform"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %tiled_linalg_op_0, %loops_1:2 = transform.structured.tile_using_for %2 tile_sizes [0, 0, 1, 1, 0, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    %3 = transform.structured.decompose_winograd_op %0 : (!transform.any_op) -> !transform.any_op
    %4 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %tiled_linalg_op : (!transform.any_op) -> !transform.any_op
    %5 = transform.structured.decompose_winograd_op %4 : (!transform.any_op) -> !transform.any_op
    %6 = transform.structured.match ops{["linalg.winograd_output_transform"]} in %tiled_linalg_op_0 : (!transform.any_op) -> !transform.any_op
    %7 = transform.structured.decompose_winograd_op %6 : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.winograd_filter_transform"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.match"(%arg0) <{ops = ["linalg.winograd_input_transform"]}> : (!transform.any_op) -> !transform.any_op
    %2:3 = "transform.structured.tile_using_for"(%1) <{scalable_sizes = array<i1: false, false, false, false, false, false>, static_sizes = array<i64: 0, 0, 1, 1, 0, 0>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    %3 = "transform.structured.match"(%arg0) <{ops = ["linalg.winograd_output_transform"]}> : (!transform.any_op) -> !transform.any_op
    %4:3 = "transform.structured.tile_using_for"(%3) <{scalable_sizes = array<i1: false, false, false, false, false, false>, static_sizes = array<i64: 0, 0, 1, 1, 0, 0>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    %5 = "transform.structured.decompose_winograd_op"(%0) : (!transform.any_op) -> !transform.any_op
    %6 = "transform.structured.match"(%2#0) <{ops = ["linalg.winograd_input_transform"]}> : (!transform.any_op) -> !transform.any_op
    %7 = "transform.structured.decompose_winograd_op"(%6) : (!transform.any_op) -> !transform.any_op
    %8 = "transform.structured.match"(%4#0) <{ops = ["linalg.winograd_output_transform"]}> : (!transform.any_op) -> !transform.any_op
    %9 = "transform.structured.decompose_winograd_op"(%8) : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
