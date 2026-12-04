#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.hoist_loop_invariant_subsets`: Hoist loop invariant subset ops
///
/// This transform hoists loop-invariant subset ops out of the targeted
/// loop-like op. It looks for matching subset extraction/insertion op pairs and
/// hoists them. The loop body operates on a newly introduced region iter_arg.
///
/// Subset ops are hoisted only from the targeted op. If subset ops should be
/// hoisted from an entire loop nest, this transformation must be applied to
/// each loop-like op of the loop nest, starting with the innermost loop and
/// ending with the outermost loop.
///
/// Example:
/// ```text
/// %r = scf.for ... iter_args(%t = %a) -> (tensor<?xf32>) {
///   %0 = tensor.extract_slice %t[0][5][1] : tensor<?xf32> to tensor<5xf32>
///   %1 = "test.foo"(%0) : (tensor<5xf32>) -> (tensor<5xf32>)
///   %2 = tensor.insert_slice %1 into %t[0][5][1]
///       : tensor<5xf32> into tensor<?xf32>
///   scf.yield %2 : tensor<?xf32>
/// }
/// ```
/// Is transformed to:
/// ```text
/// %0 = tensor.extract_slice %a[0][5][1] : tensor<?xf32> to tensor<5xf32>
/// %new_loop:2 = scf.for ... iter_args(%t = %a, %h = %0) -> (tensor<?xf32>) {
///   %1 = "test.foo"(%h) : (tensor<5xf32>) -> (tensor<5xf32>)
///   scf.yield %t, %2 : tensor<?xf32>, tensor<5xf32>
/// }
/// %r = tensor.insert_slice %new_loop#1 into %new_loop#0
///     : tensor<5xf32> into tensor<?xf32>
/// ```
///
/// Subset ops are hoisted only if there are no conflicting subset ops. E.g.,
/// if there were a second overlapping extraction in the above example, no ops
/// could be hoisted safely.
///
/// This transform reads the target handle and modifies the payload. This
/// transform does not invalidate any handles, but loop-like ops are replaced
/// with new loop-like ops when a subset op is hoisted. The transform rewriter
/// updates all handles accordingly.
#[mlir::op(
    "transform.loop.hoist_loop_invariant_subsets",
    format = "$target attr-dict `:` type($target)"
)]
pub struct HoistLoopInvariantSubsetsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept loop_hoist_loop_invariant_subsets_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.for"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.loop.hoist_loop_invariant_subsets %0 : !transform.any_op
    transform.loop.unroll %0 { factor = 4 } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.for"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.loop.hoist_loop_invariant_subsets %0 : !transform.any_op
    transform.loop.unroll %0 {factor = 4 : i64} : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["scf.for"]}> : (!transform.any_op) -> !transform.any_op
    "transform.loop.hoist_loop_invariant_subsets"(%0) : (!transform.any_op) -> ()
    "transform.loop.unroll"(%0) <{factor = 4 : i64}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
