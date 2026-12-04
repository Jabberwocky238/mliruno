#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformAllEqual`: Evaluates a value for all tangled invocations within the Execution     scope. The result is true if Value is equal for all tangled invocations     within the Execution scope. Otherwise, the result is false.
///
/// Result Type must be a Boolean type.
///
/// Execution is the scope defining the scope restricted tangle affected by
/// this command. It must be Subgroup.
///
/// Value must be a scalar or vector of floating-point type, integer type,
/// or Boolean type. The compare operation is based on this type, and if it
/// is a floating-point type, an ordered-and-equal compare is used.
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
/// %scalar_value = ... : f32
/// %vector_value = ... : vector<4xf32>
/// %0 = spirv.GroupNonUniformAllEqual <Subgroup> %scalar_value : f32, i1
/// %1 = spirv.GroupNonUniformAllEqual <Subgroup> %vector_value : vector<4xf32>, i1
/// ```
#[mlir::op(
    "spirv.GroupNonUniformAllEqual",
    format = "$execution_scope $value attr-dict `:` type($value) `,` type($result)",
    results(result),
    ods("execution_scope" = C::DialectCases(
        "spirv.scope",
        Pick::OneOf(&["Subgroup"])
    )),
    kinds(results = [K::Bool]),
    types(
        "value" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "result" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct GroupNonUniformAllEqualOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub value_ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformallequal_accept_0 {
            input: r#"func.func @group_non_uniform_all_equal(%value: f32) -> i1 {
  %0 = spirv.GroupNonUniformAllEqual <Subgroup> %value : f32, i1
  return %0: i1
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_all_equal(%arg0: f32) -> i1 {
    %0 = spirv.GroupNonUniformAllEqual <Subgroup> %arg0 : f32, i1
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> i1, sym_name = "group_non_uniform_all_equal"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.GroupNonUniformAllEqual"(%arg0) <{execution_scope = #spirv.scope<Subgroup>}> : (f32) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept groupnonuniformallequal_accept_1 {
            input: r#"func.func @group_non_uniform_all_equal(%value: vector<4xi32>) -> i1 {
  %0 = spirv.GroupNonUniformAllEqual <Subgroup> %value : vector<4xi32>, i1
  return %0: i1
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_all_equal(%arg0: vector<4xi32>) -> i1 {
    %0 = spirv.GroupNonUniformAllEqual <Subgroup> %arg0 : vector<4xi32>, i1
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>) -> i1, sym_name = "group_non_uniform_all_equal"}> ({
  ^bb0(%arg0: vector<4xi32>):
    %0 = "spirv.GroupNonUniformAllEqual"(%arg0) <{execution_scope = #spirv.scope<Subgroup>}> : (vector<4xi32>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify groupnonuniformallequal_reject_verify_2 {
            input: r#"func.func @group_non_uniform_all_equal(%value: f32) -> i1 {
  %0 = spirv.GroupNonUniformAllEqual <Device> %value : f32, i1
  return %0: i1
}
"#,
            error: r#"'spirv.GroupNonUniformAllEqual' op failed to verify that execution_scope must be 'Subgroup'"#,
        }
    }
}
