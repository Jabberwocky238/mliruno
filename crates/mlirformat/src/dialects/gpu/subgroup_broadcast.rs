#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_broadcast`: Broadcasts a value from the specific lane across subgroup
///
/// Broadcasts a value from one lane to all active lanes in a subgroup. The
/// result is guaranteed to be uniform across the active lanes in subgroup.
///
/// The possible broadcast types are:
///
/// * `first_active_lane` - broadcasts the value from the first active lane
/// in the subgroup.
/// * `specific_lane` - broadcasts from the specified lane. The lane index
/// must be uniform and within the subgroup size. The result is poison if the
/// lane index is invalid, non subgroup-uniform, or if the source lane is not
/// active.
#[mlir::op(
    "gpu.subgroup_broadcast",
    format = "$src `,` $broadcast_type ($lane^)? attr-dict `:` type($result)",
    results(result),
    traits(
        ConditionallySpeculatable,
        Elementwise,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    ods("broadcast_type" = C::DialectCases(
        "gpu.broadcast",
        Pick::OneOf(&[
            "first_active_lane",
            "specific_lane"
        ])
    )),
    types(
        "src" = Tp::Not(&Tp::Token),
        "lane" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "result" = Tp::Not(&Tp::Token)
    ),
    matches("all of {result, src} have same type" = Same(
        What::Type,
        &[
            "result",
            "src"
        ]
    ))
)]
pub struct SubgroupBroadcastOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    #[slot(lane_ty)]
    pub lane: Vec<ValueId>,
    #[attr(dialect = "gpu<broadcast")]
    pub broadcast_type: Attribute<'a>,
    #[dtype(is = i32)]
    pub lane_ty: Type<'a>,
    pub result: Type<'a>,
}


impl<'a> crate::ConditionallySpeculatable<'a> for SubgroupBroadcastOp<'a> {
    /// `SubgroupBroadcastOp::getSpeculatability` (GPUDialect.cpp): a broadcast of a specific lane, not of the first active one (the active lanes change across control flow)
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        if alloc::format!("{}", self.broadcast_type).contains("specific_lane") { crate::Speculatability::Speculatable } else { crate::Speculatability::NotSpeculatable }
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_broadcast_accept_0 {
            input: r#"func.func @broadcast_of_broadcast1(%value : f32, %lane : i32) -> f32 {
  %0 = gpu.subgroup_broadcast %value, first_active_lane : f32
  %1 = gpu.subgroup_broadcast %0, specific_lane %lane : f32
  return %1 : f32
}

func.func @broadcast_of_broadcast2(%value : f32, %lane : i32) -> f32 {
  %0 = gpu.subgroup_broadcast %value, specific_lane %lane : f32
  %1 = gpu.subgroup_broadcast %0, first_active_lane : f32
  return %1 : f32
}
"#,
            custom: r#"module {
  func.func @broadcast_of_broadcast1(%arg0: f32, %arg1: i32) -> f32 {
    %0 = gpu.subgroup_broadcast %arg0, first_active_lane : f32
    %1 = gpu.subgroup_broadcast %0, specific_lane %arg1 : f32
    return %1 : f32
  }
  func.func @broadcast_of_broadcast2(%arg0: f32, %arg1: i32) -> f32 {
    %0 = gpu.subgroup_broadcast %arg0, specific_lane %arg1 : f32
    %1 = gpu.subgroup_broadcast %0, first_active_lane : f32
    return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32) -> f32, sym_name = "broadcast_of_broadcast1"}> ({
  ^bb0(%arg2: f32, %arg3: i32):
    %2 = "gpu.subgroup_broadcast"(%arg2) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (f32) -> f32
    %3 = "gpu.subgroup_broadcast"(%2, %arg3) <{broadcast_type = #gpu<broadcast specific_lane>}> : (f32, i32) -> f32
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, i32) -> f32, sym_name = "broadcast_of_broadcast2"}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "gpu.subgroup_broadcast"(%arg0, %arg1) <{broadcast_type = #gpu<broadcast specific_lane>}> : (f32, i32) -> f32
    %1 = "gpu.subgroup_broadcast"(%0) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_broadcast_accept_1 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>
} {

gpu.module @kernels {
  gpu.func @broadcast_first_active_lane() kernel
    attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
    %val = arith.constant 42.0 : f32

    %result = gpu.subgroup_broadcast %val, first_active_lane : f32
    gpu.return
  }
}

}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @broadcast_first_active_lane() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %cst = arith.constant 4.200000e+01 : f32
      %0 = gpu.subgroup_broadcast %cst, first_active_lane : f32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "arith.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      %1 = "gpu.subgroup_broadcast"(%0) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (f32) -> f32
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "broadcast_first_active_lane"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept subgroup_broadcast_accept_2 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>
} {

gpu.module @kernels {
  gpu.func @broadcast_specific_lane() kernel
    attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
    %lane = arith.constant 0 : i32
    %val = arith.constant 42.0 : f32

    %result = gpu.subgroup_broadcast %val, specific_lane %lane : f32
    gpu.return
  }
}

}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @broadcast_specific_lane() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %c0_i32 = arith.constant 0 : i32
      %cst = arith.constant 4.200000e+01 : f32
      %0 = gpu.subgroup_broadcast %cst, specific_lane %c0_i32 : f32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %1 = "arith.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      %2 = "gpu.subgroup_broadcast"(%1, %0) <{broadcast_type = #gpu<broadcast specific_lane>}> : (f32, i32) -> f32
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "broadcast_specific_lane"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
    }
}
