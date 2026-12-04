#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.pipeline`: Applies software pipelining to the loop
///
/// Transforms the given loops one by one to achieve software pipelining for
/// each of them. That is, performs some amount of reads from memory before the
/// loop rather than inside the loop, the same amount of writes into memory
/// after the loop, and updates each iteration to read the data for a following
/// iteration rather than the current one.
///
/// The amount is specified by the attributes.
///
/// The values read and about to be stored are transferred as loop iteration
/// arguments. Currently supports memref and vector transfer operations as
/// memory reads/writes.
///
/// #### Return modes
///
/// This operation ignores non-scf::For ops and drops them in the return.
/// If all the operations referred to by the `target` PDLOperation pipeline
/// properly, the transform succeeds. Otherwise the transform produces a
/// silenceable failure.  The return handle points to only the subset of
/// successfully produced pipelined loops, which can be empty.
#[mlir::op(
    "transform.loop.pipeline",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed),
    types("target" = Tp::Dialect("transform.op"))
)]
pub struct LoopPipelineOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64", default = "1")]
    pub iteration_interval: Option<Attribute<'a>>,
    #[attr(int = "i64", default = "10")]
    pub read_latency: Option<Attribute<'a>>,
    #[dtype(strip = "transform.op")]
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept loop_pipeline_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.for"]} in %arg1 : (!transform.any_op) -> !transform.op<"scf.for">
    %1 = transform.loop.pipeline %0 {iteration_interval = 1 : i64, read_latency = 5 : i64,  scheduling_type = "full-loops"} : (!transform.op<"scf.for">) -> !transform.any_op
     transform.yield
 }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.for"]} in %arg0 : (!transform.any_op) -> !transform.op<"scf.for">
    %1 = transform.loop.pipeline %0 {read_latency = 5 : i64, scheduling_type = "full-loops"} : (!transform.op<"scf.for">) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["scf.for"]}> : (!transform.any_op) -> !transform.op<"scf.for">
    %1 = "transform.loop.pipeline"(%0) <{iteration_interval = 1 : i64, read_latency = 5 : i64}> {scheduling_type = "full-loops"} : (!transform.op<"scf.for">) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
