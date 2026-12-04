#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_reduce`: Reduce values among subgroup.
///
/// The `subgroup_reduce` op reduces the values of lanes (work items) across a
/// subgroup.
///
/// The subgroup is divided into clusters starting at lane index 0. Within each
/// cluster, there are `size` lanes, and the lane index advances by `stride`.
/// A reduction is done for each cluster in parallel: every lane in the cluster
/// is reduced, and the result is equal for all lanes in the cluster. If `size`
/// is omitted, there is a single cluster covering the entire subgroup. If
/// `stride` is omitted, the stride is 1 (the cluster's lanes are contiguous).
///
/// When the reduced value is of a vector type, each vector element is reduced
/// independently. Only 1-d vector types are allowed.
///
/// Example:
///
/// ```mlir
/// %1 = gpu.subgroup_reduce add %a : (f32) -> f32
/// %2 = gpu.subgroup_reduce add %b : (vector<4xf16>) -> vector<4xf16>
/// %3 = gpu.subgroup_reduce add %c cluster(size = 4) : (f32) -> f32
/// %3 = gpu.subgroup_reduce add %c cluster(size = 4, stride = 2) : (f32) -> f32
/// ```
///
/// If `uniform` flag is set either none or all lanes of a subgroup need to execute
/// this op in convergence.
///
/// The reduction operation must be one of:
/// *  Integer types: `add`, `mul`, `minui`, `minsi`, `maxui`, `maxsi`, `and`,
///    `or`, `xor`
/// *  Floating point types: `add`, `mul`, `minnumf`, `maxnumf`, `minimumf`,
///    `maximumf`
#[mlir::op(
    "gpu.subgroup_reduce",
    format = "custom<AllReduceOperation>($op) $value (`uniform` $uniform^)? (`cluster` `(` `size` `=` $cluster_size^ (`,` `stride` `=` $cluster_stride^)? `)`)? attr-dict `:` functional-type($value, $result)",
    results(result),
    traits(SameOperandsAndResultType),
    effects(),
    ods(
        "op" = C::DialectCases(
            "gpu.all_reduce_op",
            Pick::OneOf(&[
                "add",
                "mul",
                "minui",
                "minsi",
                "minnumf",
                "maxui",
                "maxsi",
                "maxnumf",
                "and",
                "or",
                "xor",
                "minimumf",
                "maximumf"
            ])
        ),
        "uniform" = C::Unit,
        "cluster_size" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "cluster_stride" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    types(
        "value" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat,
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat,
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ])
    )
)]
pub struct SubgroupReduceOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[attr(dialect = "gpu<all_reduce_op")]
    pub op: Attribute<'a>,
    pub uniform: bool,
    #[attr(int = "i32")]
    pub cluster_size: Option<Attribute<'a>>,
    #[attr(int = "i32", default = "1")]
    pub cluster_stride: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_reduce_accept_0 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR], []>, #spirv.resource_limits<>>
} {

gpu.module @kernels {
  gpu.func @subgroup_reduce(%arg0 : f32, %buf : memref<f32>) kernel
    attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
    %reduced = gpu.subgroup_reduce add %arg0 {} : (f32) -> (f32)
    memref.store %reduced, %buf[] : memref<f32>
    gpu.return
  }
}

}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @subgroup_reduce(%arg0: f32, %arg1: memref<f32>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.subgroup_reduce add %arg0 : (f32) -> f32
      memref.store %0, %arg1[] : memref<f32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (f32, memref<f32>) -> (), kernel}> ({
    ^bb0(%arg0: f32, %arg1: memref<f32>):
      %0 = "gpu.subgroup_reduce"(%arg0) <{cluster_stride = 1 : i32, op = #gpu<all_reduce_op add>}> : (f32) -> f32
      "memref.store"(%0, %arg1) : (f32, memref<f32>) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "subgroup_reduce"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept subgroup_reduce_cover_0 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR], []>, #spirv.resource_limits<>>
} {

gpu.module @kernels {
  gpu.func @test(%arg : f32) kernel
    attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
    %reduced = gpu.subgroup_reduce add %arg uniform : (f32) -> (f32)
    gpu.return
  }
}

}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @test(%arg0: f32) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.subgroup_reduce add %arg0 uniform : (f32) -> f32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (f32) -> (), kernel}> ({
    ^bb0(%arg0: f32):
      %0 = "gpu.subgroup_reduce"(%arg0) <{cluster_stride = 1 : i32, op = #gpu<all_reduce_op add>, uniform}> : (f32) -> f32
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "test"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept subgroup_reduce_cover_1 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupUniformArithmeticKHR, GroupNonUniformClustered], []>, #spirv.resource_limits<>>
} {

gpu.module @kernels {
  gpu.func @test_subgroup_reduce_clustered(%arg : f32) kernel
    attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
    %reduced = gpu.subgroup_reduce add %arg cluster(size = 8) : (f32) -> (f32)
    gpu.return
  }
}

}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupUniformArithmeticKHR, GroupNonUniformClustered], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @test_subgroup_reduce_clustered(%arg0: f32) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.subgroup_reduce add %arg0 cluster(size = 8) : (f32) -> f32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (f32) -> (), kernel}> ({
    ^bb0(%arg0: f32):
      %0 = "gpu.subgroup_reduce"(%arg0) <{cluster_size = 8 : i32, cluster_stride = 1 : i32, op = #gpu<all_reduce_op add>}> : (f32) -> f32
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "test_subgroup_reduce_clustered"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupUniformArithmeticKHR, GroupNonUniformClustered], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
    }
}
