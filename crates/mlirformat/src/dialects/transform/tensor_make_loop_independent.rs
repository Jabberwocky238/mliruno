#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Rewrite the targeted ops such that their index-typed operands no longer
/// depend on any loop induction variable of the `num_loop` enclosing `scf.for`
/// loops. I.e., compute an upper bound that is independent of any such loop IV
/// for every tensor dimension. The transformed op could then be hoisted from
/// the `num_loop` enclosing loops. To preserve the original semantics, place a
/// `tensor.extract_slice` inside the loop.
///
/// Currently supported operations are:
/// - tensor.empty: Replaced with a new tensor.empty with upper bound sizes,
///   followed by a tensor.extract_slice.
/// - tensor.pad: Replaced by an upper bound padding, followed by a
///   tensor.extract_slice.
///
/// #### Return modes
///
/// This operation fails if at least one induction variable could not be
/// eliminated. In case the targeted op is already independent of induction
/// variables, this transform succeeds and returns the unmodified target op.
///
/// Otherwise, the returned handle points to a subset of the produced ops:
/// - tensor.empty: The returned handle points to the tensor.extract_slice op.
/// - tensor.pad: The returned handle points to the tensor.extract_slice op.
///
/// This transform op consumes the target handle and produces a result handle.
#[mlir::op(
    "transform.tensor.make_loop_independent",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed)
)]
pub struct MakeLoopIndependentOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub num_loops: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tensor_make_loop_independent_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["tensor.pad"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.tensor.make_loop_independent %0 {num_loops = 1} : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["tensor.pad"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.tensor.make_loop_independent %0 {num_loops = 1 : i64} : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["tensor.pad"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.tensor.make_loop_independent"(%0) <{num_loops = 1 : i64}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
