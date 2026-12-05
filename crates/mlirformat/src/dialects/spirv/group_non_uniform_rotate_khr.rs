#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformRotateKHR`: Rotate values across invocations within a subgroup.
///
/// Return the Value of the invocation whose id within the group is calculated
/// as follows:
///
/// LocalId = SubgroupLocalInvocationId if Execution is Subgroup or
///           LocalInvocationId if Execution is Workgroup
/// RotationGroupSize = ClusterSize when ClusterSize is present, otherwise
/// RotationGroupSize = SubgroupMaxSize if the Kernel capability is declared
///                     and SubgroupSize if not.
/// Invocation ID = ( (LocalId + Delta) & (RotationGroupSize - 1) ) +
///                 (LocalId & ~(RotationGroupSize - 1))
///
/// Result Type must be a scalar or vector of floating-point type, integer
/// type, or Boolean type.
///
/// Execution is a Scope. It must be either Workgroup or Subgroup.
///
/// The type of Value must be the same as Result Type.
///
/// Delta must be a scalar of integer type, whose Signedness operand is 0.
/// Delta must be dynamically uniform within Execution.
///
/// Delta is treated as unsigned and the resulting value is undefined if the
/// selected lane is inactive.
///
/// ClusterSize is the size of cluster to use. ClusterSize must be a scalar of
/// integer type, whose Signedness operand is 0. ClusterSize must come from a
/// constant instruction. Behavior is undefined unless ClusterSize is at least
/// 1 and a power of 2. If ClusterSize is greater than the declared
/// SubGroupSize, executing this instruction results in undefined behavior.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %four = spirv.Constant 4 : i32
/// %0 = spirv.GroupNonUniformRotateKHR <Subgroup> %value, %delta : f32, i32 -> f32
/// %1 = spirv.GroupNonUniformRotateKHR <Workgroup> %value, %delta,
///      cluster_size(%four) : f32, i32, i32 -> f32
/// ```
#[mlir::op(
    "spirv.GroupNonUniformRotateKHR",
    verifier,
    format = "$execution_scope $value `,` $delta (`,` `cluster_size` `(` $cluster_size^ `)`)? attr-dict `:` type($value) `,` type($delta) (`,` type($cluster_size)^)? `->` qualified(type($result))",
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
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Unsigned)
            )
        ]),
        "cluster_size" = Tp::Or(&[
            Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Unsigned)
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
    ))
)]
pub struct GroupNonUniformRotateKHROp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(delta_ty)]
    pub delta: ValueId,
    #[slot(cluster_size_ty)]
    pub cluster_size: Vec<ValueId>,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub delta_ty: Type<'a>,
    pub cluster_size_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for GroupNonUniformRotateKHROp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some(&c) = ssa.operands(op).get(2) {
                super::Rules::cluster_size(v, c)?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformrotatekhr_accept_0 {
            input: r#"func.func @group_non_uniform_rotate_khr(%val: f32, %delta: i32) -> f32 {
  %0 = spirv.GroupNonUniformRotateKHR <Subgroup> %val, %delta : f32, i32 -> f32
  return %0: f32
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_rotate_khr(%arg0: f32, %arg1: i32) -> f32 {
    %0 = spirv.GroupNonUniformRotateKHR <Subgroup> %arg0, %arg1 : f32, i32 -> f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_rotate_khr"}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "spirv.GroupNonUniformRotateKHR"(%arg0, %arg1) <{execution_scope = #spirv.scope<Subgroup>}> : (f32, i32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept groupnonuniformrotatekhr_accept_1 {
            input: r#"func.func @group_non_uniform_rotate_khr(%val: f32, %delta: i32) -> f32 {
  %four = spirv.Constant 4 : i32
  %0 = spirv.GroupNonUniformRotateKHR <Workgroup> %val, %delta, cluster_size(%four) : f32, i32, i32 -> f32
  return %0: f32
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_rotate_khr(%arg0: f32, %arg1: i32) -> f32 {
    %cst4_i32 = spirv.Constant 4 : i32
    %0 = spirv.GroupNonUniformRotateKHR <Workgroup> %arg0, %arg1, cluster_size(%cst4_i32) : f32, i32, i32 -> f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32) -> f32, sym_name = "group_non_uniform_rotate_khr"}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
    %1 = "spirv.GroupNonUniformRotateKHR"(%arg0, %arg1, %0) <{execution_scope = #spirv.scope<Workgroup>}> : (f32, i32, i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify groupnonuniformrotatekhr_reject_verify_2 {
            input: r#"func.func @group_non_uniform_rotate_khr(%val: f32, %delta: i32, %four: i32) -> f32 {
  %0 = spirv.GroupNonUniformRotateKHR <Subgroup> %val, %delta, cluster_size(%four) : f32, i32, i32 -> f32
  return %0: f32
}
"#,
            error: r#"'spirv.GroupNonUniformRotateKHR' op cluster size operand must come from a constant op"#,
        }
        reject_verify groupnonuniformrotatekhr_reject_verify_3 {
            input: r#"func.func @group_non_uniform_rotate_khr(%val: f32, %delta: i32) -> f32 {
  %four = spirv.Constant 4 : i32
  %0 = spirv.GroupNonUniformRotateKHR <Device> %val, %delta, cluster_size(%four) : f32, i32, i32 -> f32
  return %0: f32
}
"#,
            error: r#"'spirv.GroupNonUniformRotateKHR' op failed to verify that execution_scope must be 'Workgroup' or 'Subgroup'"#,
        }
    }
}
