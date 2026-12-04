#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformQuadSwap`: Swap the Value of the invocation within the quad with another invocation     in the quad using Direction.
///
/// Result Type must be a scalar or vector of floating-point type, integer type,
/// or Boolean type.
///
/// Execution is a Scope, but has no effect on the behavior of this instruction.
/// It must be Subgroup.
///
/// The type of Value must be the same as Result Type.
///
/// Direction is the kind of swap to perform.
///
/// Direction must be a scalar of integer type, whose Signedness operand is 0.
///
/// Direction must come from a constant instruction.
///
/// The value returned in Result is the value provided to Value by another invocation
/// in the same quad scope instance. The invocation providing this value is
/// determined according to Direction.
///
/// A Direction of 0 indicates a horizontal swap;
/// - Invocations with quad indices of 0 and 1 swap values
/// - Invocations with quad indices of 2 and 3 swap values
/// A Direction of 1 indicates a vertical swap;
/// - Invocations with quad indices of 0 and 2 swap values
/// - Invocations with quad indices of 1 and 3 swap values
/// A Direction of 2 indicates a diagonal swap;
/// - Invocations with quad indices of 0 and 3 swap values
/// - Invocations with quad indices of 1 and 2 swap values
///
/// Direction must be one of the above values.
///
/// If a tangled invocation within the quad reads Value from an invocation not part
/// of the tangled invocation within the same quad, the resulting value is undefined.
///
/// An invocation will not execute a dynamic instance of this instruction (X') until
/// all invocations in its quad have executed all dynamic instances that are program-ordered
/// before X'.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GroupNonUniformQuadSwap <Subgroup> <Horizontal> %value : f32
/// %1 = spirv.GroupNonUniformQuadSwap <Subgroup> <Vertical> %value : vector<4xf32>
/// ```
#[mlir::op(
    "spirv.GroupNonUniformQuadSwap",
    format = "$execution_scope $direction $value attr-dict `:` type($value)",
    results(result),
    ods(
        "execution_scope" = C::DialectCases(
            "spirv.scope",
            Pick::OneOf(&["Subgroup"])
        ),
        "direction" = C::DialectCases(
            "spirv.quad_swap_direction",
            Pick::OneOf(&[
                "Horizontal",
                "Vertical",
                "Diagonal"
            ])
        )
    ),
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
pub struct GroupNonUniformQuadSwapOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[attr(dialect = "spirv.quad_swap_direction")]
    pub direction: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformquadswap_accept_0 {
            input: r#"func.func @group_non_uniform_quad_swap(%value: vector<4xf32>) -> vector<4xf32> {
  %0 = spirv.GroupNonUniformQuadSwap <Subgroup> <Horizontal> %value : vector<4xf32>
  return %0: vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_quad_swap(%arg0: vector<4xf32>) -> vector<4xf32> {
    %0 = spirv.GroupNonUniformQuadSwap <Subgroup> <Horizontal> %arg0 : vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "group_non_uniform_quad_swap"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "spirv.GroupNonUniformQuadSwap"(%arg0) <{direction = #spirv.quad_swap_direction<Horizontal>, execution_scope = #spirv.scope<Subgroup>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept groupnonuniformquadswap_accept_1 {
            input: r#"func.func @group_non_uniform_quad_swap(%value: f32) -> f32 {
  %0 = spirv.GroupNonUniformQuadSwap <Subgroup> <Horizontal> %value : f32
  %1 = spirv.GroupNonUniformQuadSwap <Subgroup> <Vertical> %0 : f32
  %2 = spirv.GroupNonUniformQuadSwap <Subgroup> <Diagonal> %1 : f32
  return %2: f32
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_quad_swap(%arg0: f32) -> f32 {
    %0 = spirv.GroupNonUniformQuadSwap <Subgroup> <Horizontal> %arg0 : f32
    %1 = spirv.GroupNonUniformQuadSwap <Subgroup> <Vertical> %0 : f32
    %2 = spirv.GroupNonUniformQuadSwap <Subgroup> <Diagonal> %1 : f32
    return %2 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "group_non_uniform_quad_swap"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.GroupNonUniformQuadSwap"(%arg0) <{direction = #spirv.quad_swap_direction<Horizontal>, execution_scope = #spirv.scope<Subgroup>}> : (f32) -> f32
    %1 = "spirv.GroupNonUniformQuadSwap"(%0) <{direction = #spirv.quad_swap_direction<Vertical>, execution_scope = #spirv.scope<Subgroup>}> : (f32) -> f32
    %2 = "spirv.GroupNonUniformQuadSwap"(%1) <{direction = #spirv.quad_swap_direction<Diagonal>, execution_scope = #spirv.scope<Subgroup>}> : (f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify groupnonuniformquadswap_reject_verify_2 {
            input: r#"func.func @group_non_uniform_quad_swap(%value: vector<4xf32>) -> vector<4xf32> {
  %0 = spirv.GroupNonUniformQuadSwap <Device> <Horizontal> %value : vector<4xf32>
  return %0: vector<4xf32>
}
"#,
            error: r#"'spirv.GroupNonUniformQuadSwap' op failed to verify that execution_scope must be 'Subgroup'"#,
        }
        reject_verify groupnonuniformquadswap_reject_verify_3 {
            input: r#"func.func @group_non_uniform_quad_swap(%value: !spirv.array<3 x i32>) -> !spirv.array<3 x i32> {
  %0 = spirv.GroupNonUniformQuadSwap <Device> <Horizontal> %value : !spirv.array<3 x i32>
  return %0: !spirv.array<3 x i32>
}
"#,
            error: r#"'spirv.GroupNonUniformQuadSwap' op operand #0 must be 8/16/32/64-bit integer or 16/32/64-bit float or bool or vector of bool or 8/16/32/64-bit integer or 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got '!spirv.array<3 x i32>'"#,
        }
    }
}
