#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Helper transform used to hoist a tensor.pad target operation. This operation
/// creates the packing loop nest required by the hoist_pad operation and makes
/// that functionality available independently.
///
/// TODO: In the future, we should consider rewriting as a linalg.pack after
/// hoisting since this abstraction is now available.
///
/// #### Return modes
///
/// This operation ignores non-tensor.pad ops and drops them in the result.
/// If any non-tensor.pad is passed, the transform emits a silenceable failure.
///
/// The return handle points to only the subset of successfully created packing
/// loop nests, which can be empty.
#[mlir::op(
    "transform.structured.hoist_pad.build_packing_loop_nest",
    format = "$target `above` $loop (`,` `transpose` `by` $transpose^)? attr-dict `:` functional-type($target $loop, $packing_loop)",
    results(packing_loop)
)]
pub struct HoistPadBuildPackingLoopNestOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(loop_ty, name = "loop")]
    pub loop_: ValueId,
    #[attr(dense = "i64", default = "{}")]
    pub transpose: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub loop_ty: Type<'a>,
    pub packing_loop: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_hoist_pad_build_packing_loop_nest_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %matmul = transform.structured.match ops{["linalg.matmul"]} in %arg1
      : (!transform.any_op) -> !transform.any_op

    %matmul_l1, %loops_l1 = transform.structured.tile_using_for %matmul tile_sizes [5] : (!transform.any_op) -> (!transform.any_op, !transform.any_op)

    %matmul_padded, %0, %copy_back = transform.structured.pad %matmul_l1 {
      padding_values=[0.0: f32, 0.0 : f32, 0.0 : f32],
      padding_dimensions=[0, 1, 2]
    } : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)

    %pad = transform.get_producer_of_operand %matmul_padded[0]
      : (!transform.any_op) -> !transform.any_op

    transform.structured.hoist_pad.build_packing_loop_nest %pad above %loops_l1
       : (!transform.any_op, !transform.any_op) -> !transform.any_op
       transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %tiled_linalg_op, %loops = transform.structured.tile_using_for %0 tile_sizes [5] : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %padded, %pad, %copy = transform.structured.pad %tiled_linalg_op {padding_dimensions = [0, 1, 2], padding_values = [0.000000e+00 : f32, 0.000000e+00 : f32, 0.000000e+00 : f32]} : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    %1 = transform.get_producer_of_operand %padded[0] : (!transform.any_op) -> !transform.any_op
    %2 = transform.structured.hoist_pad.build_packing_loop_nest %1 above %loops : (!transform.any_op, !transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.structured.tile_using_for"(%0) <{scalable_sizes = array<i1: false>, static_sizes = array<i64: 5>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %2:3 = "transform.structured.pad"(%1#0) <{copy_back_op = "bufferization.materialize_in_destination", nofold_flags = [], padding_dimensions = [0, 1, 2], padding_values = [0.000000e+00 : f32, 0.000000e+00 : f32, 0.000000e+00 : f32], transpose_paddings = []}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    %3 = "transform.get_producer_of_operand"(%2#0) <{operand_number = 0 : i64}> : (!transform.any_op) -> !transform.any_op
    %4 = "transform.structured.hoist_pad.build_packing_loop_nest"(%3, %1#1) <{transpose = array<i64>}> : (!transform.any_op, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
