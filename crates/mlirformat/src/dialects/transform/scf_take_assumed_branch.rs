#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Given an scf.if conditional, inject user-defined information that it is
/// always safe to execute only the if or else branch.
///
/// This is achieved by just replacing the scf.if by the content of one of its
/// branches.
///
/// This is particularly useful for user-controlled rewriting of conditionals
/// that exist solely to guard against out-of-bounds behavior.
///
/// At the moment, no assume or assert operation is emitted as it is not always
/// desirable. In the future, this may be controlled by a dedicated attribute.
///
/// #### Return modes
///
/// The transform only consumes its operand and does not produce any result.
/// The transform definitely fails if `take_else_branch` is specified and the
/// `else` region is empty.
#[mlir::op(
    "transform.scf.take_assumed_branch",
    format = "$target (`take_else_branch` $take_else_branch^)? attr-dict `:` functional-type($target,)"
)]
pub struct TakeAssumedBranchOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub take_else_branch: bool,
    pub target_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scf_take_assumed_branch_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %if = transform.structured.match ops{["scf.if"]} in %arg1
      : (!transform.any_op) -> !transform.any_op
    %some_op = transform.structured.match ops{["some_op"]} in %arg1
      : (!transform.any_op) -> !transform.any_op

    transform.scf.take_assumed_branch %if : (!transform.any_op) -> ()

    // Handle to formerly nested `some_op` is still valid after the transform.
    transform.print %some_op: !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.if"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.match ops{["some_op"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.scf.take_assumed_branch %0 : (!transform.any_op) -> ()
    transform.print %1 : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["scf.if"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.match"(%arg0) <{ops = ["some_op"]}> : (!transform.any_op) -> !transform.any_op
    "transform.scf.take_assumed_branch"(%0) : (!transform.any_op) -> ()
    "transform.print"(%1) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept scf_take_assumed_branch_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["tensor.pad"]} in %arg1
      : (!transform.any_op) -> !transform.any_op
    transform.structured.tile_using_forall %0 tile_sizes[1, 1]
      : (!transform.any_op) -> (!transform.any_op, !transform.any_op)

    %if = transform.structured.match ops{["scf.if"]} in %arg1
      : (!transform.any_op) -> !transform.any_op
    transform.scf.take_assumed_branch %if take_else_branch
      : (!transform.any_op) -> ()
      transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["tensor.pad"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %tiled_op, %forall_op = transform.structured.tile_using_forall %0 tile_sizes [1, 1] : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %1 = transform.structured.match ops{["scf.if"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.scf.take_assumed_branch %1 take_else_branch : (!transform.any_op) -> ()
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["tensor.pad"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.structured.tile_using_forall"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 0>, static_tile_sizes = array<i64: 1, 1>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %2 = "transform.structured.match"(%arg0) <{ops = ["scf.if"]}> : (!transform.any_op) -> !transform.any_op
    "transform.scf.take_assumed_branch"(%2) <{take_else_branch}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
