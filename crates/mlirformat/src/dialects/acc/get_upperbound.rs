#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.get_upperbound`: Extract upperbound from OpenACC data bounds.
///
/// This operation extracts the upperbound value from an `acc.bounds` value.
/// If the data bounds does not have an upperbound specified, this operation
/// uses the extent to compute it.
///
/// Example:
/// ```mlir
/// %ub = acc.get_upperbound %bounds : (!acc.data_bounds_ty) -> index
/// ```
#[mlir::op(
    "acc.get_upperbound",
    format = "$bounds attr-dict `:` `(` type($bounds) `)` `->` type($result)",
    results(result),
    effects(),
    kinds(results = [K::Index]),
    types(
        "bounds" = Tp::Dialect("acc.data_bounds_ty"),
        "result" = Tp::Index
    )
)]
pub struct GetUpperboundOp<'a> {
    #[slot(bounds_ty)]
    pub bounds: ValueId,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub bounds_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_upperbound_doc {
            input: r#"func.func @f(%bounds: !acc.data_bounds_ty) {
  %ub = acc.get_upperbound %bounds : (!acc.data_bounds_ty) -> index
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !acc.data_bounds_ty) {
    %0 = acc.get_upperbound %arg0 : (!acc.data_bounds_ty) -> index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!acc.data_bounds_ty) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !acc.data_bounds_ty):
    %0 = "acc.get_upperbound"(%arg0) : (!acc.data_bounds_ty) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
