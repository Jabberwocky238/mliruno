#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.results`: Extract a result group from an operation
///
/// `pdl.results` operations extract a result group from an operation within a
/// pattern or rewrite region. If an index is provided, this operation extracts
/// a result group as defined by the ODS definition of the operation. In this
/// case the result of this operation may be either a single `pdl.value` or
/// a `pdl.range<value>`, depending on the constraint of the result in ODS. If
/// no index is provided, this operation extracts the full result range of the
/// operation.
///
/// Example:
///
/// ```mlir
/// // Extract all of the results of an operation:
/// %operation = pdl.operation ...
/// %results = pdl.results of %operation
///
/// // Extract the results in the first result group of an operation, which is
/// // variadic:
/// %operation = pdl.operation ...
/// %results = pdl.results 0 of %operation -> !pdl.range<value>
///
/// // Extract the results in the second result group of an operation, which is
/// // not variadic:
/// %operation = pdl.operation ...
/// %results = pdl.results 1 of %operation -> !pdl.value
/// ```
///
/// Generic form only (directive `custom<ResultsValueType>`).
#[mlir::op(
    "pdl.results",
    format = "($index^)? `of` $parent custom<ResultsValueType>(ref($index), type($val)) attr-dict",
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
        "val" = Tp::Or(&[
            Tp::Dialect("pdl.value"),
            Tp::Dialect("pdl.range")
        ])
    )
)]
pub struct ResultsOp<'a> {
    #[slot(parent_ty)]
    pub parent: ValueId,
    #[attr(int = "i32")]
    pub index: Option<Attribute<'a>>,
    #[dtype(is = "!pdl.operation")]
    pub parent_ty: Type<'a>,
    pub val: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept results_doc {
            input: r#"func.func @f(%operation: !pdl.operation) {
  %results = pdl.results of %operation
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.operation) {
    %0 = pdl.results of %arg0 
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.operation) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.operation):
    %0 = "pdl.results"(%arg0) : (!pdl.operation) -> !pdl.range<value>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept results_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.operation) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.operation):
    %0 = "pdl.results"(%arg0) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.range<value>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.operation) {
    %0 = pdl.results 0 of %arg0  -> !pdl.range<value>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.operation) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.operation):
    %0 = "pdl.results"(%arg0) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.range<value>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
