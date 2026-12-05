#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformSMax`: A signed integer maximum group operation of all Value operands     contributed by active invocations in the group.
///
/// Result Type  must be a scalar or vector of integer type.
///
/// Execution must be Workgroup or Subgroup Scope.
///
/// The identity I for Operation is INT_MIN. If Operation is
/// ClusteredReduce, ClusterSize must be specified.
///
///  The type of Value must be the same as Result Type.
///
/// ClusterSize is the size of cluster to use. ClusterSize must be a scalar
/// of integer type, whose Signedness operand is 0. ClusterSize must come
/// from a constant instruction. ClusterSize must be at least 1, and must be
/// a power of 2. If ClusterSize is greater than the declared SubGroupSize,
/// executing this instruction results in undefined behavior.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %four = spirv.Constant 4 : i32
/// %scalar = ... : i32
/// %vector = ... : vector<4xi32>
/// %0 = spirv.GroupNonUniformSMax <Workgroup> <Reduce> %scalar : i32
/// %1 = spirv.GroupNonUniformSMax <Subgroup> <ClusteredReduce> %vector cluster_size(%four) : vector<4xi32>, i32 -> vector<4xi32>
/// ```
#[mlir::op(
    "spirv.GroupNonUniformSMax",
    verifier,
    format = "$execution_scope $group_operation $value (`cluster_size``(` $cluster_size^ `)`)? attr-dict `:` type($value) (`,` type($cluster_size)^)? `->` qualified(type($result))",
    results(result),
    traits(SignedOp),
    ods(
        "execution_scope" = C::DialectCases(
            "spirv.scope",
            Pick::OneOf(&[
                "Workgroup",
                "Subgroup"
            ])
        ),
        "group_operation" = C::DialectCases(
            "spirv.group_operation",
            Pick::OneOf(&[
                "Reduce",
                "InclusiveScan",
                "ExclusiveScan",
                "ClusteredReduce",
                "PartitionedReduceNV",
                "PartitionedInclusiveScanNV",
                "PartitionedExclusiveScanNV"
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
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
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
        "cluster_size" = Tp::Or(&[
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
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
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
    )
)]
pub struct GroupNonUniformSMaxOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(cluster_size_ty)]
    pub cluster_size: Vec<ValueId>,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[attr(dialect = "spirv.group_operation")]
    pub group_operation: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub cluster_size_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for GroupNonUniformSMaxOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::group_arith(v, op)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformsmax_accept_0 {
            input: r#"func.func @group_non_uniform_smax_reduce(%val: i32) -> i32 {
  %0 = spirv.GroupNonUniformSMax <Workgroup> <Reduce> %val : i32 -> i32
  return %0: i32
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_smax_reduce(%arg0: i32) -> i32 {
    %0 = spirv.GroupNonUniformSMax <Workgroup> <Reduce> %arg0 : i32 -> i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "group_non_uniform_smax_reduce"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.GroupNonUniformSMax"(%arg0) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept groupnonuniformsmax_cover_0 {
            input: r#"spirv.func @non_uniform_smax_cluster(%arg0: i32) -> i32 "None" {
  %0 = spirv.Constant 16 : i32
  %1 = spirv.GroupNonUniformSMax <Subgroup> <ClusteredReduce> %arg0 cluster_size(%0) : i32, i32 -> i32
  spirv.ReturnValue %1 : i32
}
"#,
            custom: r#"module {
  spirv.func @non_uniform_smax_cluster(%arg0: i32) -> i32 "None" {
    %cst16_i32 = spirv.Constant 16 : i32
    %0 = spirv.GroupNonUniformSMax <Subgroup> <ClusteredReduce> %arg0 cluster_size(%cst16_i32) : i32, i32 -> i32
    spirv.ReturnValue %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> i32, sym_name = "non_uniform_smax_cluster"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.Constant"() <{value = 16 : i32}> : () -> i32
    %1 = "spirv.GroupNonUniformSMax"(%arg0, %0) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<ClusteredReduce>}> : (i32, i32) -> i32
    "spirv.ReturnValue"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
