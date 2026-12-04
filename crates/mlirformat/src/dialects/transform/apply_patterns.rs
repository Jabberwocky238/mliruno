#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.apply_patterns`: Greedily applies patterns to the body of the targeted op
///
/// This transform greedily applies the specified patterns to the body of the
/// targeted op until a fixpoint was reached. Patterns are not applied to the
/// targeted op itself.
///
/// The patterns that should be applied are specified in the graph region of
/// this op. They must implement the `PatternDescriptorOpInterface`. The order
/// in which patterns are applied is unspecified; i.e., the ordering of ops in
/// the region of this op is irrelevant.
///
/// If `apple_cse` is set, the greedy pattern rewrite is interleaved with
/// common subexpression elimination (CSE): both are repeated until a fixpoint
/// is reached.
///
/// This transform only reads the target handle and modifies the payload. If a
/// pattern erases or replaces a tracked op, the mapping is updated accordingly.
///
/// Only replacements via `RewriterBase::replaceOp` or `replaceOpWithNewOp` are
/// considered "payload op replacements". Furthermore, only if the replacement
/// values are defined by the same op and that op has the same type as the
/// original op, the mapping is updated. Otherwise, this transform produces a
/// silenceable failure. More details can be found at the documentation site of
/// `TrackingListener`.
///
/// This transform also produces a silenceable failure if the pattern
/// application did not converge within the default number of
/// iterations/rewrites of the greedy pattern rewrite driver.
#[mlir::op(
    "transform.apply_patterns",
    format = "`to` $target $patterns attr-dict `:` type($target)",
    traits(
        HasOnlyGraphRegion,
        NoTerminator,
        ReportTrackingListenerFailuresOpTrait,
        SingleBlock,
        TransformEachOpTrait
    ),
    effects(custom),
    ods(
        "apply_cse" = C::Unit,
        "max_iterations" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "max_num_rewrites" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    )
)]
pub struct ApplyPatternsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub apply_cse: bool,
    #[attr(int = "i64", default = "-1")]
    pub max_iterations: Option<Attribute<'a>>,
    #[attr(int = "i64", default = "-1")]
    pub max_num_rewrites: Option<Attribute<'a>>,
    pub patterns: RegionId,
    pub target_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @flatten(%arg1: !transform.any_op {transform.readonly}) {
    %func = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %func {
      transform.apply_patterns.vector.flatten_vector_transfer_ops
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @flatten(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.vector.flatten_vector_transfer_ops
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "flatten"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.vector.flatten_vector_transfer_ops"() <{target_vector_bitwidth = 4294967295 : ui32}> : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept apply_patterns_accept_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%module_op: !transform.any_op {transform.readonly}) {
    %func = transform.structured.match ops{["func.func"]} in %module_op : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %func {
      transform.apply_patterns.vector.sink_ops
      transform.apply_patterns.vector.sink_mem_ops
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.vector.sink_ops
      transform.apply_patterns.vector.sink_mem_ops
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.vector.sink_ops"() : () -> ()
      "transform.apply_patterns.vector.sink_mem_ops"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept apply_patterns_accept_2 {
            input: r#"module @transforms attributes { transform.with_named_sequence } {
  transform.named_sequence @drop_unit_dims(%module: !transform.any_op {transform.readonly}) {

    %func_op = transform.structured.match ops{["func.func"]} in %module : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %func_op {
      transform.apply_patterns.vector.drop_inner_most_unit_dims_from_xfer_ops
    } : !transform.op<"func.func">

    transform.yield
   }
}
"#,
            custom: r#"module @transforms attributes {transform.with_named_sequence} {
  transform.named_sequence @drop_unit_dims(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %0 {
      transform.apply_patterns.vector.drop_inner_most_unit_dims_from_xfer_ops
    } : !transform.op<"func.func">
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "transforms"}> ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "drop_unit_dims"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.op<"func.func">
    "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.vector.drop_inner_most_unit_dims_from_xfer_ops"() : () -> ()
    }) : (!transform.op<"func.func">) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept apply_patterns_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op) {
    %1 = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %1 {
      transform.apply_patterns.canonicalization
    } {apply_cse} : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.canonicalization
    } {apply_cse} : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_patterns"(%0) <{apply_cse, max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.canonicalization"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
