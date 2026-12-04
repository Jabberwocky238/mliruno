#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformElect`: Result is true only in the active invocation with the lowest id in the     group, otherwise result is false.
///
/// Result Type must be a Boolean type.
///
/// Execution must be Workgroup or Subgroup Scope.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GroupNonUniformElect <Workgroup> : i1
/// ```
#[mlir::op(
    "spirv.GroupNonUniformElect",
    format = "$execution_scope attr-dict `:` type($result)",
    results(result),
    ods("execution_scope" = C::DialectCases(
        "spirv.scope",
        Pick::OneOf(&[
            "Workgroup",
            "Subgroup"
        ])
    )),
    kinds(results = [K::Bool]),
    types("result" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct GroupNonUniformElectOp<'a> {
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformelect_accept_0 {
            input: r#"func.func @group_non_uniform_elect() -> i1 {
  %0 = spirv.GroupNonUniformElect <Workgroup> : i1
  return %0: i1
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_elect() -> i1 {
    %0 = spirv.GroupNonUniformElect <Workgroup> : i1
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i1, sym_name = "group_non_uniform_elect"}> ({
    %0 = "spirv.GroupNonUniformElect"() <{execution_scope = #spirv.scope<Workgroup>}> : () -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify groupnonuniformelect_reject_verify_1 {
            input: r#"func.func @group_non_uniform_elect() -> i1 {
  %0 = spirv.GroupNonUniformElect <CrossDevice> : i1
  return %0: i1
}
"#,
            error: r#"'spirv.GroupNonUniformElect' op failed to verify that execution_scope must be 'Workgroup' or 'Subgroup'"#,
        }
    }
}
