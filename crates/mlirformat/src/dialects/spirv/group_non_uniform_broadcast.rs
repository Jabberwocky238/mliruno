#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::string::ToString;

/// `spirv.GroupNonUniformBroadcast`: Result is the Value of the invocation identified by the id Id to all     active invocations in the group.
///
/// Result Type  must be a scalar or vector of floating-point type, integer
/// type, or Boolean type.
///
/// Execution must be Workgroup or Subgroup Scope.
///
/// The type of Value must be the same as Result Type.
///
/// Id  must be a scalar of integer type, whose Signedness operand is 0.
///
/// Before version 1.5, Id must come from a constant instruction. Starting
/// with version 1.5, Id must be dynamically uniform.
///
/// The resulting value is undefined if Id is an inactive invocation, or is
/// greater than or equal to the size of the group.
///
/// #### Example:
///
/// ```mlir
/// %scalar_value = ... : f32
/// %vector_value = ... : vector<4xf32>
/// %id = ... : i32
/// %0 = spirv.GroupNonUniformBroadcast <Subgroup> %scalar_value, %id : f32, i32
/// %1 = spirv.GroupNonUniformBroadcast <Workgroup> %vector_value, %id :
///   vector<4xf32>, i32
/// ```
#[mlir::op(
    "spirv.GroupNonUniformBroadcast",
    format = "$execution_scope $value `,` $id attr-dict `:` type($value) `,` type($id)",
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
        "id" = Tp::Or(&[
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
    )),
    verifier
)]
pub struct GroupNonUniformBroadcastOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(id_ty)]
    pub id: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub id_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for GroupNonUniformBroadcastOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            // before SPIR-V 1.5 (the default target), a constant id
            let newer = v.parents().iter().any(|p| p.attributes.iter().any(|a| a.name == "spirv.target_env" && a.value.as_ref().is_some_and(|val| ["v1.5", "v1.6"].iter().any(|x| val.to_string().contains(x)))));
            if !newer
                && let Some(id) = v.ssa().operands(op).get(1)
                && matches!(v.producer(*id), Some(p) if !p.is_some_and(|p| matches!(&*p.name, "spirv.Constant" | "spirv.mlir.referenceof")))
            {
                return Err("id must be the result of a constant op".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformbroadcast_accept_0 {
            input: r#"func.func @group_non_uniform_broadcast_scalar(%value: f32) -> f32 {
  %one = spirv.Constant 1 : i32
  %0 = spirv.GroupNonUniformBroadcast <Workgroup> %value, %one : f32, i32
  return %0: f32
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_broadcast_scalar(%arg0: f32) -> f32 {
    %cst1_i32 = spirv.Constant 1 : i32
    %0 = spirv.GroupNonUniformBroadcast <Workgroup> %arg0, %cst1_i32 : f32, i32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "group_non_uniform_broadcast_scalar"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %1 = "spirv.GroupNonUniformBroadcast"(%arg0, %0) <{execution_scope = #spirv.scope<Workgroup>}> : (f32, i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept groupnonuniformbroadcast_accept_1 {
            input: r#"func.func @group_non_uniform_broadcast_vector(%value: vector<4xf32>) -> vector<4xf32> {
  %one = spirv.Constant 1 : i32
  %0 = spirv.GroupNonUniformBroadcast <Subgroup> %value, %one : vector<4xf32>, i32
  return %0: vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_broadcast_vector(%arg0: vector<4xf32>) -> vector<4xf32> {
    %cst1_i32 = spirv.Constant 1 : i32
    %0 = spirv.GroupNonUniformBroadcast <Subgroup> %arg0, %cst1_i32 : vector<4xf32>, i32
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "group_non_uniform_broadcast_vector"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %1 = "spirv.GroupNonUniformBroadcast"(%arg0, %0) <{execution_scope = #spirv.scope<Subgroup>}> : (vector<4xf32>, i32) -> vector<4xf32>
    "func.return"(%1) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify groupnonuniformbroadcast_reject_verify_2 {
            input: r#"func.func @group_non_uniform_broadcast_negative_non_const(%value: f32, %localid: i32) -> f32 {
  %0 = spirv.GroupNonUniformBroadcast <Subgroup> %value, %localid : f32, i32
  return %0: f32
}
"#,
            error: r#"'spirv.GroupNonUniformBroadcast' op id must be the result of a constant op"#,
        }
        reject_verify groupnonuniformbroadcast_reject_verify_3 {
            input: r#"func.func @group_non_uniform_broadcast_bf16(%value: bf16) -> bf16 {
  %one = spirv.Constant 1 : i32
  %0 = spirv.GroupNonUniformBroadcast <Workgroup> %value, %one : bf16, i32
  return %0: bf16
}
"#,
            error: r#"'spirv.GroupNonUniformBroadcast' op operand #0 must be 8/16/32/64-bit integer or 16/32/64-bit float or bool or vector of bool or 8/16/32/64-bit integer or 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got 'bf16'"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for GroupNonUniformBroadcastOp<'a> {}
