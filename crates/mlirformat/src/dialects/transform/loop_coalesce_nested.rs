#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.coalesce_nested`: Coalesces nested loops including imperfectly nested ones
///
/// Given a loop, collects all nested loops (including imperfectly nested
/// loops with operations between them) and coalesces them directly using
/// coalesceLoops.
///
/// #### Return modes
///
/// The return handle points to the coalesced loop.
#[mlir::op(
    "transform.loop.coalesce_nested",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed)
)]
pub struct LoopCoalesceNestedOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept loop_coalesce_nested_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.for"]} attributes {coalesce_nested} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.cast %0 : !transform.any_op to !transform.op<"scf.for">
    %2 = transform.loop.coalesce_nested %1 : (!transform.op<"scf.for">) -> (!transform.op<"scf.for">)
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.for"]} attributes {coalesce_nested} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.cast %0 : !transform.any_op to !transform.op<"scf.for">
    %2 = transform.loop.coalesce_nested %1 : (!transform.op<"scf.for">) -> !transform.op<"scf.for">
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{op_attrs = {coalesce_nested}, ops = ["scf.for"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.cast"(%0) : (!transform.any_op) -> !transform.op<"scf.for">
    %2 = "transform.loop.coalesce_nested"(%1) : (!transform.op<"scf.for">) -> !transform.op<"scf.for">
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
