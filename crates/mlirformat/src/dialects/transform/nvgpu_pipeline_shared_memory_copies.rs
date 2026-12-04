#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.nvgpu.pipeline_shared_memory_copies`: Applies software pipelining to a given loop with shared memory copies
///
/// Applies software pipelining to a given scf.for loop. The pipelining
/// strategy will look for a load into shared memory and pipeline it to overlap
/// it with the rest of the loop.
///
/// NOTE: It is user responsibility to ensure that there are no dependency
/// between `depth` iterations of the loop by using multi-buffering. It is
/// also user responsibility to ensure a sufficient amount of shared memory
/// is allocated to cover eventual writes by `depth-1` speculative
/// iterations.
///
/// `depth` will indicate how many stages the software pipeline should have.
/// `peel_epilogue` allows to force the epilogue to be peeled out instead of
/// potentially using predicated operations for the epilogue phase.
///
/// #### Return modes
///
/// Consumes the operand handle and produces a result handle pointing to the
/// loop, which may or may not have been pipelined. Produces a definite failure
/// if the loop pipeliner mutated the IR before failing to pipeline, in
/// particular if `peel_epilogue` is not set and the loop body doesn't support
/// predication. If failure propagation mode is set to "propagate", produces a
/// silenceable failure when pipelining preconditions, e.g., loop bound being
/// static, are not met or when the loop wasn't pipelined because due to the
/// lack of loads into shared memory. If the failure propagation mode is set
/// to "suppress" (default), succeeds in these case and associates the result
/// handle with the original loop.
///
/// TODO: the shared memory part and behavior specific to NVGPU should be
/// made orthogonal to pipelining so that `transform.loop.pipeline` becomes
/// usable here.
#[mlir::op(
    "transform.nvgpu.pipeline_shared_memory_copies",
    format = "`failures` `(` $failure_propagation_mode `)` $for_op attr-dict `:` functional-type($for_op, $result)",
    results(result)
)]
pub struct PipelineSharedMemoryCopiesOp<'a> {
    #[slot(for_op_ty)]
    pub for_op: ValueId,
    #[attr(int = "i64")]
    pub depth: Attribute<'a>,
    pub peel_epilogue: bool,
    #[attr(int = "i32", default = "2")]
    pub failure_propagation_mode: Option<FailurePropagationMode>,
    pub for_op_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept nvgpu_pipeline_shared_memory_copies_upstream {
            input: r#"!t = !transform.any_op
module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !t {transform.readonly}) {
    %loop = transform.structured.match ops{["scf.for"]} in %arg0 : (!t) -> !t
    transform.nvgpu.pipeline_shared_memory_copies failures(propagate) %loop { depth = 2 } : (!t) -> !t
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.for"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.nvgpu.pipeline_shared_memory_copies failures(propagate) %0 {depth = 2 : i64} : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["scf.for"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.nvgpu.pipeline_shared_memory_copies"(%0) <{depth = 2 : i64, failure_propagation_mode = 1 : i32}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept nvgpu_pipeline_shared_memory_copies_cover_0 {
            input: r#"!t = !transform.any_op
module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !t {transform.readonly}) {
    %loop = transform.structured.match ops{["scf.for"]} in %arg0 : (!t) -> !t
    transform.nvgpu.pipeline_shared_memory_copies failures(propagate) %loop { depth = 2, peel_epilogue } : (!t) -> !t
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.for"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.nvgpu.pipeline_shared_memory_copies failures(propagate) %0 {depth = 2 : i64, peel_epilogue} : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["scf.for"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.nvgpu.pipeline_shared_memory_copies"(%0) <{depth = 2 : i64, failure_propagation_mode = 1 : i32, peel_epilogue}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
