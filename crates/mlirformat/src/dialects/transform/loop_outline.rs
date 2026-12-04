#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.outline`: Outlines a loop into a named function
///
/// Moves the loop into a separate function with the specified name and replaces
/// the loop in the Payload IR with a call to that function. Takes care of
/// forwarding values that are used in the loop as function arguments. If the
/// operand is associated with more than one loop, each loop will be outlined
/// into a separate function. The provided name is used as a _base_ for forming
/// actual function names following `SymbolTable` auto-renaming scheme to avoid
/// duplicate symbols. Expects that all ops in the Payload IR have a
/// `SymbolTable` ancestor (typically true because of the top-level module).
///
/// #### Return Modes
///
/// Returns a handle to the list of outlined functions and a handle to the
/// corresponding function call operations in the same order as the operand
/// handle.
///
/// Produces a definite failure if outlining failed for any of the targets.
#[mlir::op(
    "transform.loop.outline",
    format = "$target attr-dict `:` functional-type($target, $function $call)",
    results(
        function,
        call
    )
)]
pub struct LoopOutlineOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub func_name: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub function: Type<'a>,
    pub call: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept loop_outline_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["arith.addi"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {op_name = "scf.for"} : (!transform.any_op) -> !transform.op<"scf.for">
    transform.loop.outline %1 {func_name = "foo"} : (!transform.op<"scf.for">) -> (!transform.any_op, !transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["arith.addi"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {op_name = "scf.for"} : (!transform.any_op) -> !transform.op<"scf.for">
    %function, %call = transform.loop.outline %1 {func_name = "foo"} : (!transform.op<"scf.for">) -> (!transform.any_op, !transform.any_op)
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["arith.addi"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_parent_op"(%0) <{nth_parent = 1 : i64, op_name = "scf.for"}> : (!transform.any_op) -> !transform.op<"scf.for">
    %2:2 = "transform.loop.outline"(%1) <{func_name = "foo"}> : (!transform.op<"scf.for">) -> (!transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
