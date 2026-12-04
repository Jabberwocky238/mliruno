#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.types`: Define a range of type handles within a pattern
///
/// `pdl.types` operations capture result type constraints of `Value`s, and
/// `Operation`s. Instances of this operation define results types of a given
/// entity. A `pdl.types` may partially constrain the results by specifying
/// an array of `Type`s.
///
/// Example:
///
/// ```mlir
/// // Define a range of types:
/// %types = pdl.types
///
/// // Define a range of types with a range of constant values:
/// %types = pdl.types : [i32, i64, i32]
/// ```
#[mlir::op(
    "pdl.types",
    format = "attr-dict (`:` $constantTypes^)?",
    results(result),
    ods("constantTypes" = C::TypeArray),
    types("result" = Tp::Dialect("pdl.range"))
)]
pub struct TypesOp<'a> {
    #[attr(name = "constantTypes")]
    pub constant_types: Option<Attribute<'a>>,
    #[dtype(is = "!pdl.range<type>", strip = "pdl.range")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept types_doc {
            input: r#"%types = pdl.types : [i32, i64, i32]
"#,
            custom: r#"module {
  %0 = pdl.types : [i32, i64, i32]
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "pdl.types"() <{constantTypes = [i32, i64, i32]}> : () -> !pdl.range<type>
}) : () -> ()

"#,
        }
        accept types_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%root: !transform.any_op) {
    transform.with_pdl_patterns %root : !transform.any_op {
    ^bb0(%arg0: !transform.any_op):
      pdl.pattern @const : benefit(1) {
        %r = pdl.types
        %0 = pdl.operation "arith.constant" -> (%r : !pdl.range<type>)
        pdl.rewrite %0 with "transform.dialect"
      }

      transform.sequence %arg0 : !transform.any_op failures(propagate) {
      ^bb1(%arg1: !transform.any_op):
        %f = pdl_match @const in %arg1 : (!transform.any_op) -> !transform.any_op
        %m = get_parent_op %f {isolated_from_above} : (!transform.any_op) -> !transform.any_op
        transform.debug.emit_remark_at %m, "parent function" : !transform.any_op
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
      pdl.pattern @const : benefit(1) {
        %0 = types
        %1 = operation "arith.constant"  -> (%0 : !pdl.range<type>)
        rewrite %1 with "transform.dialect"
      }
      sequence %arg1 : !transform.any_op failures(propagate) {
      ^bb0(%arg2: !transform.any_op):
        %0 = pdl_match @const in %arg2 : (!transform.any_op) -> !transform.any_op
        %1 = get_parent_op %0 {isolated_from_above} : (!transform.any_op) -> !transform.any_op
        transform.debug.emit_remark_at %1, "parent function" : !transform.any_op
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
      "pdl.pattern"() <{benefit = 1 : i16, sym_name = "const"}> ({
        %2 = "pdl.types"() : () -> !pdl.range<type>
        %3 = "pdl.operation"(%2) <{attributeValueNames = [], opName = "arith.constant", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.range<type>) -> !pdl.operation
        "pdl.rewrite"(%3) <{name = "transform.dialect", operandSegmentSizes = array<i32: 1, 0>}> ({
        }) : (!pdl.operation) -> ()
      }) : () -> ()
      "transform.sequence"(%arg1) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
      ^bb0(%arg2: !transform.any_op):
        %0 = "transform.pdl_match"(%arg2) <{pattern_name = @const}> : (!transform.any_op) -> !transform.any_op
        %1 = "transform.get_parent_op"(%0) <{isolated_from_above, nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.any_op
        "transform.debug.emit_remark_at"(%1) <{message = "parent function"}> : (!transform.any_op) -> ()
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
