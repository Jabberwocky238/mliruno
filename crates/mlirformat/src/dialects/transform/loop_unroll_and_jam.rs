#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.unroll_and_jam`: Unrolls and jam the given loop with the given unroll factor
///
/// Unrolls & jams each loop associated with the given handle to have up to the given
/// number of loop body copies per iteration. If the unroll factor is larger
/// than the loop trip count, the latter is used as the unroll factor instead.
///
/// #### Return modes
///
/// This operation ignores non-`scf.for`, non-`affine.for` ops and drops them
/// in the return. If all the operations referred to by the `target` operand
/// unroll properly, the transform succeeds. Otherwise the transform produces a
/// silenceable failure.
///
/// Does not return handles as the operation may result in the loop being
/// removed after a full unrolling.
#[mlir::op(
    "transform.loop.unroll_and_jam",
    format = "$target attr-dict `:` type($target)"
)]
pub struct LoopUnrollAndJamOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attribute<'a>,
    pub target_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept loop_unroll_and_jam_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["arith.addi"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {op_name = "scf.for"} : (!transform.any_op) -> !transform.op<"scf.for">
    transform.loop.unroll_and_jam %1 { factor = 4 } : !transform.op<"scf.for">
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["arith.addi"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {op_name = "scf.for"} : (!transform.any_op) -> !transform.op<"scf.for">
    transform.loop.unroll_and_jam %1 {factor = 4 : i64} : !transform.op<"scf.for">
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["arith.addi"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_parent_op"(%0) <{nth_parent = 1 : i64, op_name = "scf.for"}> : (!transform.any_op) -> !transform.op<"scf.for">
    "transform.loop.unroll_and_jam"(%1) <{factor = 4 : i64}> : (!transform.op<"scf.for">) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
