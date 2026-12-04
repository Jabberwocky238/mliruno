#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed, Operation};

/// `transform.foreach_match`: Applies named sequences when a named matcher succeeds
///
/// Given a pair of co-indexed lists of transform dialect symbols (such as
/// `transform.named_sequence`), walks the payload IR associated with the root
/// handle and interprets the symbols as matcher/action pairs by applying the
/// body of the corresponding symbol definition. The symbol from the first list
/// is the matcher part: if it results in a silenceable error, the error is
/// silenced and the next matcher is attempted. Definite failures from any
/// matcher stop the application immediately and are propagated unconditionally.
/// If none of the matchers succeeds, the next payload operation in walk order
/// (post-order at the moment of writing, double check `Operation::walk`) is
/// matched. If a matcher succeeds, the co-indexed action symbol is applied and
/// the following matchers are not applied to the same payload operation. If the
/// action succeeds, the next payload operation in walk order is matched. If it
/// fails, both silenceable and definite errors are propagated as the result of
/// this op; propagation of silenceable errors is postponed until the end of the
/// walk.
///
/// The matcher symbol must take at least one operand of a type that implements
/// the same transform dialect interface as the `root` operand (a check is
/// performed at application time to see if the associated payload satisfies the
/// constraints of the actual type), and may take additional operands with a
/// similar type requirement. It must not consume operands as multiple matchers
/// may be applied. The matcher may produce any number of results. The action
/// symbol paired with the matcher must take the same number of arguments as the
/// matcher has results, and these arguments must implement the same transform
/// dialect interfaces, but not necessarily have the exact same type (again, a
/// check is performed at application time to see if the associated payload
/// satisfies the constraints of actual types on both sides).
///
/// The action symbol may have results that are accumulated from all actions and
/// returned from the `foreach_match` operation on success. Unless the
/// `flatten_results` attribute is present, each action result must be
/// associated with exactly one payload entity. The actions are expected to only
/// modify payload operations nested in the `root` payload operations associated
/// with the operand of this transform operation. Furthermore, the actions may
/// not modify operations outside of the currently matched payload operation,
/// e.g., they may not modify sibling or parent operations. If such behavior is
/// desired, the parent must be matched first and the nested operations obtained
/// by traversing the IR from the parent. This is due to the matching being
/// performed as a post-order IR walk.
///
/// This operation consumes the operand and produces a new handle associated
/// with the same payload. This is necessary to trigger invalidation of handles
/// to any of the payload operations nested in the payload operations associated
/// with the operand, as those are likely to be modified by actions.
///
/// By default, the root payload operation associated with the operand is not
/// matched. This is to support the conservative case where applied actions may
/// invalidate the root payload operation. If the optional `restrict_root`
/// attribute is set, the root operand is guaranteed to not be invalidated by any
/// of the applied actions. In such cases, the root payload operation is also
/// matched. This is useful because matching the root payload operation is a
/// common idiom, when e.g. matching a func.func directly and operations nested
/// under it.
///
/// The operation succeeds if none of the matchers produced a definite failure
/// during application and if all of the applied actions produced success. Note
/// that it also succeeds if all the matchers failed on all payload operations,
/// i.e. failure to apply is not an error. The operation produces a silenceable
/// failure if any applied action produced a silenceable failure. In this case,
/// the resulting handle is associated with an empty payload. The operation
/// produces a definite failure if any of the applied matchers or actions
/// produced a definite failure.
#[mlir::op(
    "transform.foreach_match",
    asm_names = names,
    format = "oilist(`restrict_root` $restrict_root | `flatten_results` $flatten_results) `in` $root (`,` $forwarded_inputs^)? custom<ForeachMatchSymbols>($matchers, $actions) attr-dict `:` functional-type($root $forwarded_inputs, $updated $forwarded_outputs)",
    results(
        updated,
        forwarded_outputs
    ),
    effects(custom),
    ods(
        "restrict_root" = C::Unit,
        "flatten_results" = C::Unit
    )
)]
pub struct ForeachMatchOp<'a> {
    #[slot(root_ty)]
    pub root: ValueId,
    #[slot(forwarded_inputs_ty)]
    pub forwarded_inputs: Vec<ValueId>,
    pub restrict_root: bool,
    pub flatten_results: bool,
    pub matchers: Attribute<'a>,
    pub actions: Attribute<'a>,
    pub root_ty: Type<'a>,
    pub forwarded_inputs_ty: Vec<Type<'a>>,
    pub updated: Type<'a>,
    pub forwarded_outputs: Vec<Type<'a>>,
}

/// MLIR's `ForeachMatchOp::getAsmResultNames`: `%updated_root`, then each forwarded output `%yielded`
fn names<'a, O: crate::Registry<'a>>(op: &ForeachMatchOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    (0..ssa.results(id).len()).map(|k| Some(String::from(if k == 0 { "updated_root" } else { "yielded" }))).collect()
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept foreach_match_upstream {
            input: r#"module @named_inclusion attributes { transform.with_named_sequence } {
// Match `arith.constant`s that are not nested under a `scf.for` and ensure
// there are none in the program

  transform.named_sequence @print(%root: !transform.any_op {transform.readonly}) {
    transform.debug.emit_remark_at %root, "matched func" : !transform.any_op
    transform.yield
  }

  transform.named_sequence @match_constant_not_under_scf_for(%root: !transform.any_op {transform.readonly})
    -> !transform.any_op {
    transform.match.operation_name %root ["arith.constant"] : !transform.any_op
    %for = transform.get_parent_op %root { op_name = "scf.for", allow_empty_results }
      : (!transform.any_op) -> (!transform.any_op)
    transform.match.operation_empty %for : !transform.any_op
    transform.yield %root : !transform.any_op
  }

  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.foreach_match in %arg0
        @match_constant_not_under_scf_for -> @print
      : (!transform.any_op) -> (!transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module @named_inclusion attributes {transform.with_named_sequence} {
  transform.named_sequence @print(%arg0: !transform.any_op {transform.readonly}) {
    transform.debug.emit_remark_at %arg0, "matched func" : !transform.any_op
    transform.yield 
  }
  transform.named_sequence @match_constant_not_under_scf_for(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    transform.match.operation_name %arg0 ["arith.constant"] : !transform.any_op
    %0 = transform.get_parent_op %arg0 {allow_empty_results, op_name = "scf.for"} : (!transform.any_op) -> !transform.any_op
    transform.match.operation_empty %0 : !transform.any_op
    transform.yield %arg0 : !transform.any_op
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %updated_root = transform.foreach_match in %arg0 
        @match_constant_not_under_scf_for -> @print : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "named_inclusion"}> ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "print"}> ({
  ^bb0(%arg2: !transform.any_op):
    "transform.debug.emit_remark_at"(%arg2) <{message = "matched func"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> !transform.any_op, sym_name = "match_constant_not_under_scf_for"}> ({
  ^bb0(%arg1: !transform.any_op):
    "transform.match.operation_name"(%arg1) <{op_names = ["arith.constant"]}> : (!transform.any_op) -> ()
    %1 = "transform.get_parent_op"(%arg1) <{allow_empty_results, nth_parent = 1 : i64, op_name = "scf.for"}> : (!transform.any_op) -> !transform.any_op
    "transform.match.operation_empty"(%1) : (!transform.any_op) -> ()
    "transform.yield"(%arg1) : (!transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.foreach_match"(%arg0) <{actions = [@print], matchers = [@match_constant_not_under_scf_for]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept foreach_match_cover_0 {
            input: r#"module attributes { transform.with_named_sequence } {
  func.func private @foo()
  func.func private @bar()

  transform.named_sequence @match(
      %op: !transform.any_op {transform.readonly},
      %func: !transform.any_op {transform.readonly}) -> (!transform.any_op) {
    transform.yield %func : !transform.any_op
  }

  transform.named_sequence @return(
      %func: !transform.any_op {transform.readonly}) -> (!transform.any_op) {
    transform.yield %func : !transform.any_op
  }

  transform.named_sequence @__transform_main(%root: !transform.any_op) {
    %func = transform.structured.match ops{["func.func"]} in %root : (!transform.any_op) -> !transform.any_op
    %func2, %yielded = transform.foreach_match flatten_results restrict_root in %func, %func
      @match -> @return
      : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
    %num = transform.num_associations %yielded : (!transform.any_op) -> !transform.param<i64>
    // 2 funcs are yielded for each of the 2 funcs = 4:
    transform.debug.emit_param_as_remark %num : !transform.param<i64>
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  func.func private @foo()
  func.func private @bar()
  transform.named_sequence @match(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.any_op {transform.readonly}) -> !transform.any_op {
    transform.yield %arg1 : !transform.any_op
  }
  transform.named_sequence @return(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    transform.yield %arg0 : !transform.any_op
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %updated_root, %yielded = transform.foreach_match restrict_root flatten_results in %0, %0 
        @match -> @return : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
    %1 = transform.num_associations %yielded : (!transform.any_op) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %1 : !transform.param<i64>
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "foo", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "bar", sym_visibility = "private"}> ({
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.any_op) -> !transform.any_op, sym_name = "match"}> ({
  ^bb0(%arg2: !transform.any_op, %arg3: !transform.any_op):
    "transform.yield"(%arg3) : (!transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> !transform.any_op, sym_name = "return"}> ({
  ^bb0(%arg1: !transform.any_op):
    "transform.yield"(%arg1) : (!transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.foreach_match"(%0, %0) <{actions = [@return], flatten_results, matchers = [@match], restrict_root}> : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
    %2 = "transform.num_associations"(%1#1) : (!transform.any_op) -> !transform.param<i64>
    "transform.debug.emit_param_as_remark"(%2) : (!transform.param<i64>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
