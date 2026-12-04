#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.attribute`: Define an input attribute in a pattern
///
/// `pdl.attribute` operations capture named attribute edges into an operation.
/// Instances of this operation define, and partially constrain, attributes of a
/// given operation. A `pdl.attribute` may partially constrain the input by
/// specifying an expected attribute value type (via a `pdl.type` operation), or
/// a constant value for the attribute (via `val`). Only one of these may be set
/// for a given input, as the type of the constant value provides the type. When
/// defined within a `pdl.rewrite` region, the constant value must be specified.
///
/// Example:
///
/// ```mlir
/// // Define an attribute:
/// %attr = pdl.attribute
///
/// // Define an attribute with an expected type:
/// %type = pdl.type : i32
/// %attr = pdl.attribute : %type
///
/// // Define an attribute with a constant value:
/// %attr = pdl.attribute = "hello"
/// ```
#[mlir::op("pdl.attribute", format = "(`:` $valueType^)? (`=` $value^)? attr-dict-with-keyword", results(attr))]
pub struct AttributeOp<'a> {
    #[slot(value_type_ty, name = "valueType")]
    pub value_type: Vec<ValueId>,
    pub value: Option<Attribute<'a>>,
    #[dtype(is = "!pdl.type")]
    pub value_type_ty: Type<'a>,
    #[dtype(is = "!pdl.attribute")]
    pub attr: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept attribute_accept_0 {
            input: r#"module @constraint_with_unused_result {
  pdl.pattern : benefit(1) {
    %root = operation
    %attr = pdl.apply_native_constraint "check_op_and_get_attr_constr"(%root : !pdl.operation) : !pdl.attribute
    rewrite %root with "rewriter"
  }
}
"#,
            custom: r#"module @constraint_with_unused_result {
  pdl.pattern : benefit(1) {
    %0 = operation 
    %1 = apply_native_constraint "check_op_and_get_attr_constr"(%0 : !pdl.operation) : !pdl.attribute
    rewrite %0 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "constraint_with_unused_result"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    %1 = "pdl.apply_native_constraint"(%0) <{isNegated = false, name = "check_op_and_get_attr_constr"}> : (!pdl.operation) -> !pdl.attribute
    "pdl.rewrite"(%0) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept attribute_accept_1 {
            input: r#"module @constraint_with_result {
  pdl.pattern : benefit(1) {
    %root = operation
    %attr = pdl.apply_native_constraint "check_op_and_get_attr_constr"(%root : !pdl.operation) : !pdl.attribute
    rewrite %root with "rewriter"(%attr : !pdl.attribute)
  }
}
"#,
            custom: r#"module @constraint_with_result {
  pdl.pattern : benefit(1) {
    %0 = operation 
    %1 = apply_native_constraint "check_op_and_get_attr_constr"(%0 : !pdl.operation) : !pdl.attribute
    rewrite %0 with "rewriter"(%1 : !pdl.attribute)
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "constraint_with_result"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    %1 = "pdl.apply_native_constraint"(%0) <{isNegated = false, name = "check_op_and_get_attr_constr"}> : (!pdl.operation) -> !pdl.attribute
    "pdl.rewrite"(%0, %1) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 1>}> ({
    }) : (!pdl.operation, !pdl.attribute) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept attribute_accept_2 {
            input: r#"pdl.pattern @apply_constraint_with_results : benefit(1) {
  %root = operation
  %attr = apply_native_constraint "NativeConstraint"(%root : !pdl.operation) : !pdl.attribute
  rewrite %root {
    apply_native_rewrite "NativeRewrite"(%attr : !pdl.attribute)
  }
}
"#,
            custom: r#"module {
  pdl.pattern @apply_constraint_with_results : benefit(1) {
    %0 = operation 
    %1 = apply_native_constraint "NativeConstraint"(%0 : !pdl.operation) : !pdl.attribute
    rewrite %0 {
      apply_native_rewrite "NativeRewrite"(%1 : !pdl.attribute)
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "apply_constraint_with_results"}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    %1 = "pdl.apply_native_constraint"(%0) <{isNegated = false, name = "NativeConstraint"}> : (!pdl.operation) -> !pdl.attribute
    "pdl.rewrite"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "pdl.apply_native_rewrite"(%1) <{name = "NativeRewrite"}> : (!pdl.attribute) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
