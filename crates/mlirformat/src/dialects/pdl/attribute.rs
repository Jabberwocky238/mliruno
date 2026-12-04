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
#[mlir::op(
    "pdl.attribute",
    format = "(`:` $valueType^)? (`=` $value^)? attr-dict-with-keyword",
    results(attr),
    types(
        "valueType" = Tp::Dialect("pdl.type"),
        "attr" = Tp::Dialect("pdl.attribute")
    )
)]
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
        accept attribute_cover_0 {
            input: r#"pdl.pattern : benefit(1) {
    %attr = attribute = 10
    %type = pdl.apply_native_constraint "return_type_constr"(%attr: !pdl.attribute) : !pdl.type
    %root = operation -> (%type : !pdl.type)
    rewrite %root with "rewriter"
}
"#,
            custom: r#"module {
  pdl.pattern : benefit(1) {
    %0 = attribute = 10 : i64
    %1 = apply_native_constraint "return_type_constr"(%0 : !pdl.attribute) : !pdl.type
    %2 = operation  -> (%1 : !pdl.type)
    rewrite %2 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.attribute"() <{value = 10 : i64}> : () -> !pdl.attribute
    %1 = "pdl.apply_native_constraint"(%0) <{isNegated = false, name = "return_type_constr"}> : (!pdl.attribute) -> !pdl.type
    %2 = "pdl.operation"(%1) <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    "pdl.rewrite"(%2) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept attribute_cover_1 {
            input: r#"// Check that we don't treat the trailing location of a pdl.attribute as the
// attribute value.

pdl.pattern @attribute_with_loc : benefit(1) {
  %attr = attribute loc("bar")

  %root = operation {"attribute" = %attr}
  rewrite %root with "rewriter"
}
"#,
            custom: r#"module {
  pdl.pattern @attribute_with_loc : benefit(1) {
    %0 = attribute
    %1 = operation  {"attribute" = %0}
    rewrite %1 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "attribute_with_loc"}> ({
    %0 = "pdl.attribute"() : () -> !pdl.attribute
    %1 = "pdl.operation"(%0) <{attributeValueNames = ["attribute"], operandSegmentSizes = array<i32: 0, 1, 0>}> : (!pdl.attribute) -> !pdl.operation
    "pdl.rewrite"(%1) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept attribute_cover_2 {
            input: r#"module @attributes {
  // Check the value of "attr".

  // Check the type of "attr1".
  pdl.pattern : benefit(1) {
    %type = type : i64
    %attr = attribute = 10 : i64
    %attr1 = attribute : %type
    %root = operation {"attr" = %attr, "attr1" = %attr1}
    rewrite %root with "rewriter"
  }
}
"#,
            custom: r#"module @attributes {
  pdl.pattern : benefit(1) {
    %0 = type : i64
    %1 = attribute = 10 : i64
    %2 = attribute : %0
    %3 = operation  {"attr" = %1, "attr1" = %2}
    rewrite %3 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "attributes"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.type"() <{constantType = i64}> : () -> !pdl.type
    %1 = "pdl.attribute"() <{value = 10 : i64}> : () -> !pdl.attribute
    %2 = "pdl.attribute"(%0) : (!pdl.type) -> !pdl.attribute
    %3 = "pdl.operation"(%1, %2) <{attributeValueNames = ["attr", "attr1"], operandSegmentSizes = array<i32: 0, 2, 0>}> : (!pdl.attribute, !pdl.attribute) -> !pdl.operation
    "pdl.rewrite"(%3) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
