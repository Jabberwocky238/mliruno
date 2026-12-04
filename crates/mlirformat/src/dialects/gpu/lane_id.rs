#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Returns the lane id within the subgroup (warp/wave).
///
/// Example:
/// ```mlir
/// %laneId = gpu.lane_id
/// ```
///
/// If `upper_bound` is set, executions with more than `upper_bound` lanes per
/// subgroup cause undefined behavior. In the abscence of `upper_bound`,
/// the lane id is still assumed to be non-negative and less than the
/// target-independent `kMaxSubgroupSize` (currently 128).
#[mlir::op(
    "gpu.lane_id",
    format = "(`upper_bound` $upper_bound^)? attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("upper_bound" = C::Index),
    kinds(results = [K::Index]),
    types("result" = Tp::Index)
)]
pub struct LaneIdOp<'a> {
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept lane_id_accept_0 {
            input: r#"func.func @warp_step_distribute(%buffer: memref<128xindex>)  {
  %laneid = gpu.lane_id
  %r = gpu.warp_execute_on_lane_0(%laneid)[32] -> (vector<1xindex>) {
    %seq = vector.step : vector<32xindex>
    gpu.yield %seq : vector<32xindex>
  }
  vector.transfer_write %r, %buffer[%laneid] : vector<1xindex>, memref<128xindex>
  return
}
"#,
            custom: r#"module {
  func.func @warp_step_distribute(%arg0: memref<128xindex>) {
    %0 = gpu.lane_id
    %1 = gpu.warp_execute_on_lane_0(%0)[32] -> (vector<1xindex>) {
      %2 = vector.step : vector<32xindex>
      gpu.yield %2 : vector<32xindex>
    }
    vector.transfer_write %1, %arg0[%0] : vector<1xindex>, memref<128xindex>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<128xindex>) -> (), sym_name = "warp_step_distribute"}> ({
  ^bb0(%arg0: memref<128xindex>):
    %0 = "gpu.lane_id"() : () -> index
    %1 = "gpu.warp_execute_on_lane_0"(%0) <{warp_size = 32 : i64}> ({
      %2 = "vector.step"() : () -> vector<32xindex>
      "gpu.yield"(%2) : (vector<32xindex>) -> ()
    }) : (index) -> vector<1xindex>
    "vector.transfer_write"(%1, %arg0, %0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<1xindex>, memref<128xindex>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept lane_id_accept_1 {
            input: r#"func.func @warp_scf_if_no_yield_distribute(%buffer: memref<128xindex>, %pred : i1)  {
  %laneid = gpu.lane_id
  %c0 = arith.constant 0 : index

  gpu.warp_execute_on_lane_0(%laneid)[32] {
    %seq = vector.step : vector<32xindex>
    scf.if %pred {
      vector.store %seq, %buffer[%c0] : memref<128xindex>, vector<32xindex>
    }
    gpu.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @warp_scf_if_no_yield_distribute(%arg0: memref<128xindex>, %arg1: i1) {
    %0 = gpu.lane_id
    %c0 = arith.constant 0 : index
    gpu.warp_execute_on_lane_0(%0)[32] {
      %1 = vector.step : vector<32xindex>
      scf.if %arg1 {
        vector.store %1, %arg0[%c0] : memref<128xindex>, vector<32xindex>
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128xindex>, i1) -> (), sym_name = "warp_scf_if_no_yield_distribute"}> ({
  ^bb0(%arg0: memref<128xindex>, %arg1: i1):
    %0 = "gpu.lane_id"() : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "gpu.warp_execute_on_lane_0"(%0) <{warp_size = 32 : i64}> ({
      %2 = "vector.step"() : () -> vector<32xindex>
      "scf.if"(%arg1) ({
        "vector.store"(%2, %arg0, %1) : (vector<32xindex>, memref<128xindex>, index) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "gpu.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept lane_id_accept_2 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Kernel, Int64], []>, #spirv.resource_limits<>>
} {
  gpu.module @kernels {
    gpu.func @builtin_laneid() kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.lane_id
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Kernel, Int64], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @builtin_laneid() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.lane_id
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.lane_id"() : () -> index
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "builtin_laneid"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Kernel, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept lane_id_cover_0 {
            input: r#"gpu.module @test_module_49 {
  func.func @explicit_id_bounds() -> (index, index, index) {
    %0 = gpu.thread_id x upper_bound 32
    %1 = gpu.block_dim x upper_bound 32
    %2 = gpu.lane_id upper_bound 16

    return %0, %1, %2 : index, index, index
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module_49 {
    func.func @explicit_id_bounds() -> (index, index, index) {
      %thread_id_x = gpu.thread_id x upper_bound 32
      %block_dim_x = gpu.block_dim x upper_bound 32
      %0 = gpu.lane_id upper_bound 16
      return %thread_id_x, %block_dim_x, %0 : index, index, index
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module_49"}> ({
    "func.func"() <{function_type = () -> (index, index, index), sym_name = "explicit_id_bounds"}> ({
      %0 = "gpu.thread_id"() <{dimension = #gpu<dim x>, upper_bound = 32 : index}> : () -> index
      %1 = "gpu.block_dim"() <{dimension = #gpu<dim x>, upper_bound = 32 : index}> : () -> index
      %2 = "gpu.lane_id"() <{upper_bound = 16 : index}> : () -> index
      "func.return"(%0, %1, %2) : (index, index, index) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
