#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformBroadcastFirst`: Broadcast the value from the active invocation with the lowest id in     the subgroup.
///
/// Result is the Value of the invocation from the active invocations with
/// the lowest id within the Execution scope to all active invocations
/// within the Execution scope.
///
/// Result Type must be a scalar or vector of floating-point type, integer
/// type, or Boolean type.
///
/// Execution must be Subgroup Scope.
///
/// The type of Value must be the same as Result Type.
///
/// #### Example:
///
/// ```mlir
/// %scalar_value = ... : f32
/// %vector_value = ... : vector<4xf32>
/// %0 = spirv.GroupNonUniformBroadcastFirst <Subgroup> %scalar_value : f32
/// %1 = spirv.GroupNonUniformBroadcastFirst <Subgroup> %vector_value : vector<4xf32>
/// ```
#[mlir::op(
    "spirv.GroupNonUniformBroadcastFirst",
    format = "$execution_scope $value attr-dict `:` type($value)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("execution_scope" = C::DialectCases(
        "spirv.scope",
        Pick::OneOf(&["Subgroup"])
    )),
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
        "result" = Tp::Or(&[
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
        ])
    ),
    matches("all of {value, result} have same type" = Same(
        What::Type,
        &[
            "value",
            "result"
        ]
    ))
)]
pub struct GroupNonUniformBroadcastFirstOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformbroadcastfirst_accept_0 {
            input: r#"func.func @group_non_uniform_broadcast_first_scalar(%value: f32) -> f32 {
  %0 = spirv.GroupNonUniformBroadcastFirst <Subgroup> %value : f32
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_broadcast_first_scalar(%arg0: f32) -> f32 {
    %0 = spirv.GroupNonUniformBroadcastFirst <Subgroup> %arg0 : f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "group_non_uniform_broadcast_first_scalar"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.GroupNonUniformBroadcastFirst"(%arg0) <{execution_scope = #spirv.scope<Subgroup>}> : (f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept groupnonuniformbroadcastfirst_accept_1 {
            input: r#"func.func @group_non_uniform_broadcast_first_vector(%value: vector<4xf32>) -> vector<4xf32> {
  %0 = spirv.GroupNonUniformBroadcastFirst <Subgroup> %value : vector<4xf32>
  return %0: vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_broadcast_first_vector(%arg0: vector<4xf32>) -> vector<4xf32> {
    %0 = spirv.GroupNonUniformBroadcastFirst <Subgroup> %arg0 : vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "group_non_uniform_broadcast_first_vector"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "spirv.GroupNonUniformBroadcastFirst"(%arg0) <{execution_scope = #spirv.scope<Subgroup>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify groupnonuniformbroadcastfirst_reject_verify_2 {
            input: r#"func.func @group_non_uniform_broadcast_first_negative_scope(%value: f32) -> f32 {
  %0 = spirv.GroupNonUniformBroadcastFirst <Device> %value : f32
  return %0 : f32
}
"#,
            error: r#"'spirv.GroupNonUniformBroadcastFirst' op failed to verify that execution_scope must be 'Subgroup'"#,
        }
        reject_verify groupnonuniformbroadcastfirst_reject_verify_3 {
            input: r#"func.func @group_non_uniform_broadcast_first_negative_type_mismatch(%value: f32) -> i32 {
  %0 = "spirv.GroupNonUniformBroadcastFirst"(%value) {execution_scope = #spirv.scope<Subgroup>} : (f32) -> i32
  return %0 : i32
}
"#,
            error: r#"'spirv.GroupNonUniformBroadcastFirst' op failed to verify that all of {value, result} have same type"#,
        }
    }
}
