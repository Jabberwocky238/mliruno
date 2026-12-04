#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Returns the number of threads within a subgroup.
///
/// Example:
///
/// ```mlir
/// %sgSz = gpu.subgroup_size : index
/// ```
///
/// Executions where the number of threads per subgroup exceed `upper_bound` cause
/// undefined behavior. When no `upper_bound` is specified, range analyses and
/// similar machinery assume the default bound of `kMaxSubgroupSize`, currently
/// 128.
#[mlir::op(
    "gpu.subgroup_size",
    format = "(`upper_bound` $upper_bound^)? attr-dict `:` type($result)",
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
pub struct SubgroupSizeOp<'a> {
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_size_accept_0 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>
} {
  gpu.module @kernels {
    gpu.func @builtin_subgroup_size() kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.subgroup_size : index
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @builtin_subgroup_size() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.subgroup_size : index
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.subgroup_size"() : () -> index
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "builtin_subgroup_size"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept subgroup_size_accept_1 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Kernel, Int64], []>, #spirv.resource_limits<>>
} {
  gpu.module @kernels {
    gpu.func @builtin_subgroup_size() kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.subgroup_size : index
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Kernel, Int64], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @builtin_subgroup_size() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.subgroup_size : index
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.subgroup_size"() : () -> index
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "builtin_subgroup_size"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Kernel, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept subgroup_size_accept_2 {
            input: r#"gpu.module @test_module {
  func.func @gpu_index_ops()
      -> (index, index, index, index, index, index,
          index, index, index, index, index, index,
          index, index, index) {

    %tIdX = gpu.thread_id x
    %tIdY = gpu.thread_id y
    %tIdZ = gpu.thread_id z

    %bDimX = gpu.block_dim x
    %bDimY = gpu.block_dim y
    %bDimZ = gpu.block_dim z

    %bIdX = gpu.block_id x
    %bIdY = gpu.block_id y
    %bIdZ = gpu.block_id z

    %gDimX = gpu.grid_dim x
    %gDimY = gpu.grid_dim y
    %gDimZ = gpu.grid_dim z

    %laneId = gpu.lane_id

    %subgroupSize = gpu.subgroup_size : index

    %subgroupSize2 = gpu.subgroup_size upper_bound 64 : index

    func.return %tIdX, %tIdY, %tIdZ, %bDimX, %bDimY, %bDimZ,
               %bIdX, %bIdY, %bIdZ, %gDimX, %gDimY, %gDimZ,
               %laneId, %subgroupSize, %subgroupSize2
        : index, index, index, index, index, index,
          index, index, index, index, index, index,
          index, index, index
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_index_ops() -> (index, index, index, index, index, index, index, index, index, index, index, index, index, index, index) {
      %thread_id_x = gpu.thread_id x
      %thread_id_y = gpu.thread_id y
      %thread_id_z = gpu.thread_id z
      %block_dim_x = gpu.block_dim x
      %block_dim_y = gpu.block_dim y
      %block_dim_z = gpu.block_dim z
      %block_id_x = gpu.block_id x
      %block_id_y = gpu.block_id y
      %block_id_z = gpu.block_id z
      %grid_dim_x = gpu.grid_dim x
      %grid_dim_y = gpu.grid_dim y
      %grid_dim_z = gpu.grid_dim z
      %0 = gpu.lane_id
      %1 = gpu.subgroup_size : index
      %2 = gpu.subgroup_size upper_bound 64 : index
      return %thread_id_x, %thread_id_y, %thread_id_z, %block_dim_x, %block_dim_y, %block_dim_z, %block_id_x, %block_id_y, %block_id_z, %grid_dim_x, %grid_dim_y, %grid_dim_z, %0, %1, %2 : index, index, index, index, index, index, index, index, index, index, index, index, index, index, index
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = () -> (index, index, index, index, index, index, index, index, index, index, index, index, index, index, index), sym_name = "gpu_index_ops"}> ({
      %0 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.thread_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim z>}> : () -> index
      %3 = "gpu.block_dim"() <{dimension = #gpu<dim x>}> : () -> index
      %4 = "gpu.block_dim"() <{dimension = #gpu<dim y>}> : () -> index
      %5 = "gpu.block_dim"() <{dimension = #gpu<dim z>}> : () -> index
      %6 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %7 = "gpu.block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %8 = "gpu.block_id"() <{dimension = #gpu<dim z>}> : () -> index
      %9 = "gpu.grid_dim"() <{dimension = #gpu<dim x>}> : () -> index
      %10 = "gpu.grid_dim"() <{dimension = #gpu<dim y>}> : () -> index
      %11 = "gpu.grid_dim"() <{dimension = #gpu<dim z>}> : () -> index
      %12 = "gpu.lane_id"() : () -> index
      %13 = "gpu.subgroup_size"() : () -> index
      %14 = "gpu.subgroup_size"() <{upper_bound = 64 : index}> : () -> index
      "func.return"(%0, %1, %2, %3, %4, %5, %6, %7, %8, %9, %10, %11, %12, %13, %14) : (index, index, index, index, index, index, index, index, index, index, index, index, index, index, index) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
