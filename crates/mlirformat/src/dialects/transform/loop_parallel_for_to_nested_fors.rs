#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.parallel_for_to_nested_fors`: Converts scf.parallel into a nest of scf.for operations
///
/// Converts the `scf.parallel` operation pointed to by the given handle into a
/// set of nested `scf.for` operations. Each new operation corresponds to one
/// dimension of the original parallel loop.
///
/// The operand handle must be associated with exactly one payload operation.
///
/// Loops with shared outputs are currently not supported.
///
/// #### Return Modes
///
/// Consumes the operand handle. Produces a silenceable failure if the operand
/// is not associated with a single `scf.parallel` payload operation.
/// Returns as many handles as the given `parallel` op has dimensions that are
/// associated with the generated `scf.for` loops.
/// Produces a silenceable failure if another number of resulting handles is
/// requested.
#[mlir::op(
    "transform.loop.parallel_for_to_nested_fors",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed)
)]
pub struct ParallelForToNestedForOps<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept loop_parallel_for_to_nested_fors_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.parallel"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.loop.parallel_for_to_nested_fors %0 : (!transform.any_op) -> (!transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.parallel"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.loop.parallel_for_to_nested_fors %0 : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["scf.parallel"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.loop.parallel_for_to_nested_fors"(%0) : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept loop_parallel_for_to_nested_fors_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["scf.parallel"]}> : (!transform.any_op) -> !transform.any_op
    "transform.loop.parallel_for_to_nested_fors"(%0) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.parallel"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.loop.parallel_for_to_nested_fors %0 : (!transform.any_op) -> ()
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["scf.parallel"]}> : (!transform.any_op) -> !transform.any_op
    "transform.loop.parallel_for_to_nested_fors"(%0) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
