#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.operand`: Define an external input operand in a pattern
///
/// `pdl.operand` operations capture external operand edges into an operation
/// node that originate from operations or block arguments not otherwise
/// specified within the pattern (i.e. via `pdl.result` or `pdl.results`). These
/// operations define individual operands of a given operation. A `pdl.operand`
/// may partially constrain an operand by specifying an expected value type
/// (via a `pdl.type` operation).
///
/// Example:
///
/// ```mlir
/// // Define an external operand:
/// %operand = pdl.operand
///
/// // Define an external operand with an expected type:
/// %type = pdl.type : i32
/// %operand = pdl.operand : %type
/// ```
#[mlir::op(
    "pdl.operand",
    format = "(`:` $valueType^)? attr-dict",
    results(value),
    traits(HasParent = [PatternOp]),
    types(
        "valueType" = Tp::Dialect("pdl.type"),
        "value" = Tp::Dialect("pdl.value")
    )
)]
pub struct OperandOp<'a> {
    #[slot(value_type_ty, name = "valueType")]
    pub value_type: Vec<ValueId>,
    #[dtype(is = "!pdl.type")]
    pub value_type_ty: Type<'a>,
    #[dtype(is = "!pdl.value")]
    pub value: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept operand_accept_0 {
            input: r#"module @range_op {
  pdl.pattern : benefit(1) {
    %operand = pdl.operand
    %root = operation "foo.op"(%operand : !pdl.value)
    rewrite %root {
      %emptyRange = pdl.range : !pdl.range<value>
      %range = pdl.range %operand, %emptyRange : !pdl.value, !pdl.range<value>
    }
  }
}
"#,
            custom: r#"module @range_op {
  pdl.pattern : benefit(1) {
    %0 = operand
    %1 = operation "foo.op"(%0 : !pdl.value) 
    rewrite %1 {
      %2 = range : !pdl.range<value>
      %3 = range %0, %2 : !pdl.value, !pdl.range<value> 
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "range_op"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.operand"() : () -> !pdl.value
    %1 = "pdl.operation"(%0) <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 1, 0, 0>}> : (!pdl.value) -> !pdl.operation
    "pdl.rewrite"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %2 = "pdl.range"() : () -> !pdl.range<value>
      %3 = "pdl.range"(%0, %2) : (!pdl.value, !pdl.range<value>) -> !pdl.range<value>
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept operand_variant_hand_cover_0 {
            input: r#"pdl.pattern @p : benefit(1) {
  %t = pdl.type : i32
  %v = pdl.operand : %t
  %root = pdl.operation "foo.op"(%v : !pdl.value)
  pdl.rewrite %root with "R"
}
"#,
            custom: r#"module {
  pdl.pattern @p : benefit(1) {
    %0 = type : i32
    %1 = operand : %0
    %2 = operation "foo.op"(%1 : !pdl.value) 
    rewrite %2 with "R"
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "p"}> ({
    %0 = "pdl.type"() <{constantType = i32}> : () -> !pdl.type
    %1 = "pdl.operand"(%0) : (!pdl.type) -> !pdl.value
    %2 = "pdl.operation"(%1) <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 1, 0, 0>}> : (!pdl.value) -> !pdl.operation
    "pdl.rewrite"(%2) <{name = "R", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
