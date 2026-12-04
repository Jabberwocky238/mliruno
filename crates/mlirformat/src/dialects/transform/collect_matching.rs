#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.collect_matching`: Collects all payload ops that match the given named matcher
///
/// Collects operations or other payload IR objects nested under `root`
/// (inclusive) that match the given matcher expressed as a named sequence. The
/// matcher sequence must accept exactly one argument that it is not allowed to
/// modify. It must yield as many values as this op has results. Each of the
/// yielded values must be associated with exactly one payload object. If any
/// operation in the matcher sequence produces a silenceable failure, the
/// matcher advances to the next payload operation in the walk order without
/// finishing the sequence.
///
/// The i-th result of this operation is constructed by concatenating the i-th
/// yielded payload IR objects of all successful matcher sequence applications.
/// All results are guaranteed to be mapped to the same number of payload IR
/// objects.
///
/// The operation succeeds unless the matcher sequence produced a definite
/// failure for any invocation.
#[mlir::op(
    "transform.collect_matching",
    format = "$matcher `in` $root attr-dict `:` functional-type($root, $results)",
    results(results),
    effects(custom),
    ods("matcher" = C::SymbolRef)
)]
pub struct CollectMatchingOp<'a> {
    #[slot(root_ty)]
    pub root: ValueId,
    pub matcher: Attribute<'a>,
    pub root_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept collect_matching_upstream {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.collect_matching @matcher in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.debug.emit_remark_at %0, "matched" : !transform.any_op
    transform.yield
  }

  transform.named_sequence @matcher(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    transform.match.operation_name %arg0 ["transform.debug.emit_remark_at", "transform.collect_matching"] : !transform.any_op
    transform.yield %arg0 : !transform.any_op
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.collect_matching @matcher in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.debug.emit_remark_at %0, "matched" : !transform.any_op
    transform.yield 
  }
  transform.named_sequence @matcher(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    transform.match.operation_name %arg0 ["transform.debug.emit_remark_at", "transform.collect_matching"] : !transform.any_op
    transform.yield %arg0 : !transform.any_op
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg1: !transform.any_op):
    %0 = "transform.collect_matching"(%arg1) <{matcher = @matcher}> : (!transform.any_op) -> !transform.any_op
    "transform.debug.emit_remark_at"(%0) <{message = "matched"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> !transform.any_op, sym_name = "matcher"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.match.operation_name"(%arg0) <{op_names = ["transform.debug.emit_remark_at", "transform.collect_matching"]}> : (!transform.any_op) -> ()
    "transform.yield"(%arg0) : (!transform.any_op) -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept collect_matching_variant5_hand_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @m(%a: !transform.any_op {transform.readonly}) {
    transform.yield
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    "transform.collect_matching"(%arg0) <{matcher = @m}> : (!transform.any_op) -> ()
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @m(%arg0: !transform.any_op {transform.readonly}) {
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.collect_matching @m in %arg0 : (!transform.any_op) -> ()
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "m"}> ({
  ^bb0(%arg1: !transform.any_op):
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.collect_matching"(%arg0) <{matcher = @m}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
