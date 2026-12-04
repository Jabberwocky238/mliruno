#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.result`: Extract a result from an operation
///
/// `pdl.result` operations extract result edges from an operation node within
/// a pattern or rewrite region. The provided index is zero-based, and
/// represents the concrete result to extract, i.e. this is not the result index
/// as defined by the ODS definition of the operation.
///
/// Example:
///
/// ```mlir
/// // Extract a result:
/// %operation = pdl.operation ...
/// %pdl_result = pdl.result 1 of %operation
///
/// // Imagine the following IR being matched:
/// %result_0, %result_1 = foo.op ...
///
/// // If the example pattern snippet above were matching against `foo.op` in
/// // the IR snippet, `%pdl_result` would correspond to `%result_1`.
/// ```
#[mlir::op(
    "pdl.result",
    format = "$index `of` $parent attr-dict",
    results(val),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("index" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    types(
        "parent" = Tp::Dialect("pdl.operation"),
        "val" = Tp::Dialect("pdl.value")
    )
)]
pub struct ResultOp<'a> {
    #[slot(parent_ty)]
    pub parent: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    #[dtype(is = "!pdl.operation")]
    pub parent_ty: Type<'a>,
    #[dtype(is = "!pdl.value")]
    pub val: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept result_accept_0 {
            input: r#"pdl.pattern @operations : benefit(1) {
  %attribute = attribute
  %type = type
  %op0 = operation {"attr" = %attribute} -> (%type : !pdl.type)
  %op0_result = pdl.result 0 of %op0

  %input = operand
  %root = operation(%op0_result, %input : !pdl.value, !pdl.value)
  rewrite %root with "rewriter"
}
"#,
            custom: r#"module {
  pdl.pattern @operations : benefit(1) {
    %0 = attribute
    %1 = type
    %2 = operation  {"attr" = %0} -> (%1 : !pdl.type)
    %3 = result 0 of %2
    %4 = operand
    %5 = operation(%3, %4 : !pdl.value, !pdl.value) 
    rewrite %5 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "operations"}> ({
    %0 = "pdl.attribute"() : () -> !pdl.attribute
    %1 = "pdl.type"() : () -> !pdl.type
    %2 = "pdl.operation"(%0, %1) <{attributeValueNames = ["attr"], operandSegmentSizes = array<i32: 0, 1, 1>}> : (!pdl.attribute, !pdl.type) -> !pdl.operation
    %3 = "pdl.result"(%2) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %4 = "pdl.operand"() : () -> !pdl.value
    %5 = "pdl.operation"(%3, %4) <{attributeValueNames = [], operandSegmentSizes = array<i32: 2, 0, 0>}> : (!pdl.value, !pdl.value) -> !pdl.operation
    "pdl.rewrite"(%5) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
