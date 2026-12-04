#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.operands`: Define a range of input operands in a pattern
///
/// `pdl.operands` operations capture external operand range edges into an
/// operation node that originate from operations or block arguments not
/// otherwise specified within the pattern (i.e. via `pdl.result` or
/// `pdl.results`). These operations define groups of input operands into a
/// given operation. A `pdl.operands` may partially constrain a set of input
/// operands by specifying expected value types (via `pdl.types` operations).
///
/// Example:
///
/// ```mlir
/// // Define a range of input operands:
/// %operands = pdl.operands
///
/// // Define a range of input operands with expected types:
/// %types = pdl.types : [i32, i64, i32]
/// %typed_operands = pdl.operands : %types
/// ```
#[mlir::op(
    "pdl.operands",
    format = "(`:` $valueType^)? attr-dict",
    results(value),
    traits(HasParent = [PatternOp]),
    types(
        "valueType" = Tp::Dialect("pdl.range"),
        "value" = Tp::Dialect("pdl.range")
    )
)]
pub struct OperandsOp<'a> {
    #[slot(value_type_ty, name = "valueType")]
    pub value_type: Vec<ValueId>,
    #[dtype(is = "!pdl.range<type>")]
    pub value_type_ty: Type<'a>,
    #[dtype(is = "!pdl.range<value>", strip = "pdl.range")]
    pub value: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept operands_upstream {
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
        reject_verify operands_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.with_pdl_patterns"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "pdl.pattern"() <{benefit = 1 : i16, sym_name = "match_const"}> ({
        %2 = "pdl.operands"(%arg1) : (!transform.any_op) -> !pdl.range<value>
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
            error: r#"'pdl.operands' op operand #0 must be range of PDL handle to an `mlir::Type` values, but got '!transform.any_op'"#,
        }
    }
}
