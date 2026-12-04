#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.pdl_match`: Finds ops that match the named PDL pattern
///
/// Find Payload IR ops nested within the Payload IR op associated with the
/// operand that match the PDL pattern identified by its name. The pattern is
/// expected to be defined in the closest surrounding `WithPDLPatternsOp`.
///
/// Produces a Transform IR value associated with the list of Payload IR ops
/// that matched the pattern. The order of results in the list is that of the
/// Operation::walk, clients are advised not to rely on a specific order though.
/// If the operand is associated with multiple Payload IR ops, finds matching
/// ops nested within each of those and produces a single list containing all
/// of the matched ops.
///
/// The transformation is considered successful regardless of whether some
/// Payload IR ops actually matched the pattern and only fails if the pattern
/// could not be looked up or compiled.
#[mlir::op(
    "transform.pdl_match",
    format = "$pattern_name `in` $root attr-dict `:` functional-type($root, $matched)",
    results(matched)
)]
pub struct PDLMatchOp<'a> {
    #[slot(root_ty)]
    pub root: ValueId,
    pub pattern_name: Attribute<'a>,
    pub root_ty: Type<'a>,
    pub matched: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept pdl_match_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%root: !transform.any_op) {
    transform.with_pdl_patterns %root : !transform.any_op {
    ^bb0(%arg0: !transform.any_op):
      pdl.pattern @match_const : benefit(1) {
        %0 = pdl.operands
        %1 = pdl.types
        %2 = pdl.operation "arith.constant"(%0 : !pdl.range<value>) -> (%1 : !pdl.range<type>)
        pdl.rewrite %2 with "transform.dialect"
      }
      sequence %arg0 : !transform.any_op failures(propagate) {
      ^bb1(%arg1: !transform.any_op):
        %0 = transform.pdl_match @match_const in %arg1 : (!transform.any_op) -> !transform.any_op
        %1 = transform.get_parent_op %0 {op_name = "scf.for"} : (!transform.any_op) -> !transform.any_op
        alternatives %1 : !transform.any_op {
        ^bb2(%arg2: !transform.any_op):
        }
      }
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.with_pdl_patterns %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      pdl.pattern @match_const : benefit(1) {
        %0 = operands
        %1 = types
        %2 = operation "arith.constant"(%0 : !pdl.range<value>)  -> (%1 : !pdl.range<type>)
        rewrite %2 with "transform.dialect"
      }
      sequence %arg1 : !transform.any_op failures(propagate) {
      ^bb0(%arg2: !transform.any_op):
        %0 = pdl_match @match_const in %arg2 : (!transform.any_op) -> !transform.any_op
        %1 = get_parent_op %0 {op_name = "scf.for"} : (!transform.any_op) -> !transform.any_op
        alternatives %1 : !transform.any_op {
        ^bb0(%arg3: !transform.any_op):
        }
      }
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.with_pdl_patterns"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "pdl.pattern"() <{benefit = 1 : i16, sym_name = "match_const"}> ({
        %2 = "pdl.operands"() : () -> !pdl.range<value>
        %3 = "pdl.types"() : () -> !pdl.range<type>
        %4 = "pdl.operation"(%2, %3) <{attributeValueNames = [], opName = "arith.constant", operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.range<value>, !pdl.range<type>) -> !pdl.operation
        "pdl.rewrite"(%4) <{name = "transform.dialect", operandSegmentSizes = array<i32: 1, 0>}> ({
        }) : (!pdl.operation) -> ()
      }) : () -> ()
      "transform.sequence"(%arg1) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
      ^bb0(%arg2: !transform.any_op):
        %0 = "transform.pdl_match"(%arg2) <{pattern_name = @match_const}> : (!transform.any_op) -> !transform.any_op
        %1 = "transform.get_parent_op"(%0) <{nth_parent = 1 : i64, op_name = "scf.for"}> : (!transform.any_op) -> !transform.any_op
        "transform.alternatives"(%1) ({
        ^bb0(%arg3: !transform.any_op):
          "transform.yield"() : () -> ()
        }) : (!transform.any_op) -> ()
        "transform.yield"() : () -> ()
      }) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
