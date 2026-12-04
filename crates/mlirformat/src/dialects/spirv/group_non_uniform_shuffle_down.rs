#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformShuffleDown`: Result is the Value of the invocation identified by the current     invocation’s id within the group + Delta.
///
/// Result Type  must be a scalar or vector of floating-point type, integer
/// type, or Boolean type.
///
/// Execution is a Scope. It must be either Workgroup or Subgroup.
///
///  The type of Value must be the same as Result Type.
///
/// Delta  must be a scalar of integer type, whose Signedness operand is 0.
///
/// Delta is treated as unsigned and the resulting value is undefined if
/// Delta is greater than or equal to the size of the group, or if the
/// current invocation’s id within the group + Delta is either an inactive
/// invocation or greater than or equal to the size of the group.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GroupNonUniformShuffleDown <Subgroup> %val, %delta : f32, i32
/// ```
#[mlir::op(
    "spirv.GroupNonUniformShuffleDown",
    format = "$execution_scope $value `,` $delta attr-dict `:` type($value) `,` type($delta)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("execution_scope" = C::DialectCases(
        "spirv.scope",
        Pick::OneOf(&[
            "Workgroup",
            "Subgroup"
        ])
    )),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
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
        "delta" = Tp::Or(&[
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
            )
        ]),
        "result" = Tp::Or(&[
            Tp::NoneType,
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
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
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
            ]),
            Tp::Dialect("spirv.ptr"),
            Tp::Dialect("spirv.array"),
            Tp::Dialect("spirv.rtarray"),
            Tp::Dialect("spirv.struct"),
            Tp::Dialect("spirv.coopmatrix"),
            Tp::Dialect("spirv.matrix"),
            Tp::Dialect("spirv.sampled_image"),
            Tp::Dialect("spirv.sampler"),
            Tp::Dialect("spirv.image"),
            Tp::Dialect("spirv.arm.tensor"),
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
            ]),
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
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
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
pub struct GroupNonUniformShuffleDownOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(delta_ty)]
    pub delta: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub delta_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformshuffledown_accept_0 {
            input: r#"func.func @group_non_uniform_shuffle1(%val: f32, %id: i32) -> f32 {
  %0 = spirv.GroupNonUniformShuffleDown <Subgroup> %val, %id : f32, i32
  return %0: f32
}

func.func @group_non_uniform_shuffle2(%val: vector<2xf32>, %id: i32) -> vector<2xf32> {
  %0 = spirv.GroupNonUniformShuffleDown <Subgroup> %val, %id : vector<2xf32>, i32
  return %0: vector<2xf32>
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_shuffle1(%arg0: f32, %arg1: i32) -> f32 {
    %0 = spirv.GroupNonUniformShuffleDown <Subgroup> %arg0, %arg1 : f32, i32
    return %0 : f32
  }
  func.func @group_non_uniform_shuffle2(%arg0: vector<2xf32>, %arg1: i32) -> vector<2xf32> {
    %0 = spirv.GroupNonUniformShuffleDown <Subgroup> %arg0, %arg1 : vector<2xf32>, i32
    return %0 : vector<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_shuffle1"}> ({
  ^bb0(%arg2: f32, %arg3: i32):
    %1 = "spirv.GroupNonUniformShuffleDown"(%arg2, %arg3) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf32>, i32) -> vector<2xf32>, sym_name = "group_non_uniform_shuffle2"}> ({
  ^bb0(%arg0: vector<2xf32>, %arg1: i32):
    %0 = "spirv.GroupNonUniformShuffleDown"(%arg0, %arg1) <{execution_scope = #spirv.scope<Subgroup>}> : (vector<2xf32>, i32) -> vector<2xf32>
    "func.return"(%0) : (vector<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify groupnonuniformshuffledown_reject_verify_1 {
            input: r#"func.func @group_non_uniform_shuffle_down_bf16(%val: bf16, %id: i32) -> bf16 {
  %0 = spirv.GroupNonUniformShuffleDown <Subgroup> %val, %id : bf16, i32
  return %0: bf16
}
"#,
            error: r#"'spirv.GroupNonUniformShuffleDown' op operand #0 must be 8/16/32/64-bit integer or 16/32/64-bit float or bool or vector of bool or 8/16/32/64-bit integer or 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got 'bf16'"#,
        }
        reject_verify groupnonuniformshuffledown_reject_verify_2 {
            input: r#"func.func @group_non_uniform_shuffle_down_float8(%val: f8E4M3FN, %id: i32) -> f8E4M3FN {
  %0 = spirv.GroupNonUniformShuffleDown <Subgroup> %val, %id : f8E4M3FN, i32
  return %0: f8E4M3FN
}
"#,
            error: r#"'spirv.GroupNonUniformShuffleDown' op operand #0 must be 8/16/32/64-bit integer or 16/32/64-bit float or bool or vector of bool or 8/16/32/64-bit integer or 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got 'f8E4M3FN'"#,
        }
    }
}
