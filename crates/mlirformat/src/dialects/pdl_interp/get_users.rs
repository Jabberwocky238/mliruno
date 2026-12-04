#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_users`: Get the users of a `Value`
///
/// `pdl_interp.get_users` extracts the users that accept this value. In the
/// case of a range, the union of users of the all the values are returned,
/// similarly to ResultRange::getUsers.
///
/// Example:
///
/// ```mlir
/// // Get all the users of a single value.
/// %ops = pdl_interp.get_users of %value : !pdl.value
///
/// // Get all the users of the first value in a range.
/// %ops = pdl_interp.get_users of %values : !pdl.range<value>
/// ```
#[mlir::op(
    "pdl_interp.get_users",
    format = "`of` $value `:` type($value) attr-dict",
    results(operations),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "value" = Tp::Or(&[
            Tp::Dialect("pdl.value"),
            Tp::Dialect("pdl.range")
        ]),
        "operations" = Tp::Dialect("pdl.range")
    )
)]
pub struct GetUsersOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
    #[dtype(is = "!pdl.range<operation>", strip = "pdl.range")]
    pub operations: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_users_accept_0 {
            input: r#"func.func @users(%value: !pdl.value, %values: !pdl.range<value>) {
  %ops1 = pdl_interp.get_users of %value : !pdl.value

  %ops2 = pdl_interp.get_users of %values : !pdl.range<value>

  pdl_interp.finalize
}
"#,
            custom: r#"module {
  func.func @users(%arg0: !pdl.value, %arg1: !pdl.range<value>) {
    %0 = pdl_interp.get_users of %arg0 : !pdl.value
    %1 = pdl_interp.get_users of %arg1 : !pdl.range<value>
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.value, !pdl.range<value>) -> (), sym_name = "users"}> ({
  ^bb0(%arg0: !pdl.value, %arg1: !pdl.range<value>):
    %0 = "pdl_interp.get_users"(%arg0) : (!pdl.value) -> !pdl.range<operation>
    %1 = "pdl_interp.get_users"(%arg1) : (!pdl.range<value>) -> !pdl.range<operation>
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
