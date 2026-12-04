#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformAll`: Evaluates a predicate for all tangled invocations within the Execution     scope, resulting in true if predicate evaluates to true for all tangled     invocations within the Execution scope, otherwise the result is false.
///
/// Result Type must be a Boolean type.
///
/// Execution is the scope defining the scope restricted tangle affected by
/// this command. It must be Subgroup.
///
/// Predicate must be a Boolean type.
///
/// An invocation will not execute a dynamic instance of this instruction
/// (X') until all invocations in its scope restricted tangle have executed
/// all dynamic instances that are program-ordered before X'.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %predicate = ... : i1
/// %0 = spirv.GroupNonUniformAll <Subgroup> %predicate : i1
/// ```
#[mlir::op(
    "spirv.GroupNonUniformAll",
    format = "$execution_scope $predicate attr-dict `:` type($result)",
    results(result),
    ods("execution_scope" = C::DialectCases(
        "spirv.scope",
        Pick::OneOf(&["Subgroup"])
    )),
    kinds(
        operands = [K::Bool],
        results = [K::Bool]
    ),
    types(
        "predicate" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "result" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct GroupNonUniformAllOp<'a> {
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformall_accept_0 {
            input: r#"func.func @group_non_uniform_all(%predicate: i1) -> i1 {
  %0 = spirv.GroupNonUniformAll <Subgroup> %predicate : i1
  return %0: i1
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_all(%arg0: i1) -> i1 {
    %0 = spirv.GroupNonUniformAll <Subgroup> %arg0 : i1
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> i1, sym_name = "group_non_uniform_all"}> ({
  ^bb0(%arg0: i1):
    %0 = "spirv.GroupNonUniformAll"(%arg0) <{execution_scope = #spirv.scope<Subgroup>}> : (i1) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify groupnonuniformall_reject_verify_1 {
            input: r#"func.func @group_non_uniform_all(%predicate: i1) -> i1 {
  %0 = spirv.GroupNonUniformAll <Device> %predicate : i1
  return %0: i1
}
"#,
            error: r#"'spirv.GroupNonUniformAll' op failed to verify that execution_scope must be 'Subgroup'"#,
        }
    }
}
