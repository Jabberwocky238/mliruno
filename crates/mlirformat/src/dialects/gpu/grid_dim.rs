#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::AsmNamed;
use super::*;

///
/// Returns the number of thread blocks in the grid along the x, y, or z
/// `dimension`.
///
/// Example:
///
/// ```mlir
/// %gDimZ = gpu.grid_dim z
/// ```
///
///
/// If `known_grid_size` is set on an this operation's enclosing `gpu.func`,
/// or `gpu.known_grid_size` is set on an enclosing `FunctionOpInterface`
/// implementor, or if the enclosing `gpu.launch` specifies a constant size for
/// `dimension`'s grid length, these contextual facts may be used to infer that this
/// operation has a constant value, though such a transformation will not be
/// performed by canonicalization or the default constant folder. Executions which
/// cause that constant-value assumption to be false incur undefined behavior.
///
/// If `upper_bound` is set, executions where the grid size in `dimension` would
/// exceed `upper_bound` cause undefined behavior.
///
/// There is an implicit upper bound of `kMaxDim` (currently uint32_t::max).
#[mlir::op(
    "gpu.grid_dim",
    asm_names = names,
    format = "$dimension (`upper_bound` $upper_bound^)? attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "dimension" = C::DialectCases(
            "gpu.dim",
            Pick::OneOf(&[
                "x",
                "y",
                "z"
            ])
        ),
        "upper_bound" = C::Index
    ),
    kinds(results = [K::Index])
)]
pub struct GridDimOp<'a> {
    #[attr(dialect = "gpu<dim")]
    pub dimension: Attribute<'a>,
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

fn names<'a, O: crate::Registry<'a>>(op: &GridDimOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    index_names(ssa.name(id), crate::Op::prop(op, "dimension").as_ref())
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept grid_dim_accept_0 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>
} {
  func.func @builtin() {
    %c0 = arith.constant 1 : index
    gpu.launch_func @kernels::@builtin_num_workgroups_x
        blocks in (%c0, %c0, %c0) threads in (%c0, %c0, %c0)
    return
  }

  gpu.module @kernels {
    gpu.func @builtin_num_workgroups_x() kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.grid_dim x
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} {
  func.func @builtin() {
    %c1 = arith.constant 1 : index
    gpu.launch_func  @kernels::@builtin_num_workgroups_x blocks in (%c1, %c1, %c1) threads in (%c1, %c1, %c1)  
    return
  }
  gpu.module @kernels {
    gpu.func @builtin_num_workgroups_x() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %grid_dim_x = gpu.grid_dim x
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "builtin"}> ({
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch_func"(%1, %1, %1, %1, %1, %1) <{kernel = @kernels::@builtin_num_workgroups_x, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0>}> : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.grid_dim"() <{dimension = #gpu<dim x>}> : () -> index
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "builtin_num_workgroups_x"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept grid_dim_accept_1 {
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
        accept grid_dim_accept_2 {
            input: r#"gpu.module @test_module {
  gpu.func @gpu_index_ops_range(%place: memref<i32>)  kernel attributes
      {known_block_size = array<i32: 8, 12, 16>,
       known_grid_size = array<i32: 20, 24, 28>} {

    %tIdX = gpu.thread_id x
    %tIdY = gpu.thread_id y
    %tIdZ = gpu.thread_id z

    %bIdX = gpu.block_id x
    %bIdY = gpu.block_id y
    %bIdZ = gpu.block_id z

    %bDimX = gpu.block_dim x
    %bDimY = gpu.block_dim y
    %bDimZ = gpu.block_dim z

    %gDimX = gpu.grid_dim x
    %gDimY = gpu.grid_dim y
    %gDimZ = gpu.grid_dim z

    %0 = arith.addi %tIdX, %tIdY : index
    %1 = arith.addi %0, %tIdZ : index
    %2 = arith.addi %1, %bIdX : index
    %3 = arith.addi %2, %bIdY : index
    %4 = arith.addi %3, %bIdZ : index
    %r0 = arith.addi %4, %bDimX : index
    %r1 = arith.addi %r0, %bDimY : index
    %r2 = arith.addi %r1, %bDimZ : index
    %r3 = arith.addi %r2, %gDimX : index
    %r4 = arith.addi %r3, %gDimY : index
    %r5 = arith.addi %r4, %gDimZ : index
    %5 = arith.index_cast %r5 : index to i32
    memref.store %5, %place[] : memref<i32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    gpu.func @gpu_index_ops_range(%arg0: memref<i32>) kernel attributes {known_block_size = array<i32: 8, 12, 16>, known_grid_size = array<i32: 20, 24, 28>} {
      %thread_id_x = gpu.thread_id x
      %thread_id_y = gpu.thread_id y
      %thread_id_z = gpu.thread_id z
      %block_id_x = gpu.block_id x
      %block_id_y = gpu.block_id y
      %block_id_z = gpu.block_id z
      %block_dim_x = gpu.block_dim x
      %block_dim_y = gpu.block_dim y
      %block_dim_z = gpu.block_dim z
      %grid_dim_x = gpu.grid_dim x
      %grid_dim_y = gpu.grid_dim y
      %grid_dim_z = gpu.grid_dim z
      %0 = arith.addi %thread_id_x, %thread_id_y : index
      %1 = arith.addi %0, %thread_id_z : index
      %2 = arith.addi %1, %block_id_x : index
      %3 = arith.addi %2, %block_id_y : index
      %4 = arith.addi %3, %block_id_z : index
      %5 = arith.addi %4, %block_dim_x : index
      %6 = arith.addi %5, %block_dim_y : index
      %7 = arith.addi %6, %block_dim_z : index
      %8 = arith.addi %7, %grid_dim_x : index
      %9 = arith.addi %8, %grid_dim_y : index
      %10 = arith.addi %9, %grid_dim_z : index
      %11 = arith.index_cast %10 : index to i32
      memref.store %11, %arg0[] : memref<i32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "gpu.func"() <{function_type = (memref<i32>) -> (), kernel, known_block_size = array<i32: 8, 12, 16>, known_grid_size = array<i32: 20, 24, 28>}> ({
    ^bb0(%arg0: memref<i32>):
      %0 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.thread_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim z>}> : () -> index
      %3 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %4 = "gpu.block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %5 = "gpu.block_id"() <{dimension = #gpu<dim z>}> : () -> index
      %6 = "gpu.block_dim"() <{dimension = #gpu<dim x>}> : () -> index
      %7 = "gpu.block_dim"() <{dimension = #gpu<dim y>}> : () -> index
      %8 = "gpu.block_dim"() <{dimension = #gpu<dim z>}> : () -> index
      %9 = "gpu.grid_dim"() <{dimension = #gpu<dim x>}> : () -> index
      %10 = "gpu.grid_dim"() <{dimension = #gpu<dim y>}> : () -> index
      %11 = "gpu.grid_dim"() <{dimension = #gpu<dim z>}> : () -> index
      %12 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %13 = "arith.addi"(%12, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %14 = "arith.addi"(%13, %3) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %15 = "arith.addi"(%14, %4) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %16 = "arith.addi"(%15, %5) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %17 = "arith.addi"(%16, %6) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %18 = "arith.addi"(%17, %7) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %19 = "arith.addi"(%18, %8) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %20 = "arith.addi"(%19, %9) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %21 = "arith.addi"(%20, %10) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %22 = "arith.addi"(%21, %11) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %23 = "arith.index_cast"(%22) : (index) -> i32
      "memref.store"(%23, %arg0) : (i32, memref<i32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "gpu_index_ops_range"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept grid_dim_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "builtin"}> ({
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch_func"(%1, %1, %1, %1, %1, %1) <{kernel = @kernels::@builtin_num_workgroups_x, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0>}> : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.grid_dim"() <{dimension = #gpu<dim x>, upper_bound = 0 : index}> : () -> index
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "builtin_num_workgroups_x"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} {
  func.func @builtin() {
    %c1 = arith.constant 1 : index
    gpu.launch_func  @kernels::@builtin_num_workgroups_x blocks in (%c1, %c1, %c1) threads in (%c1, %c1, %c1)  
    return
  }
  gpu.module @kernels {
    gpu.func @builtin_num_workgroups_x() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %grid_dim_x = gpu.grid_dim x upper_bound 0
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "builtin"}> ({
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch_func"(%1, %1, %1, %1, %1, %1) <{kernel = @kernels::@builtin_num_workgroups_x, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0>}> : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.grid_dim"() <{dimension = #gpu<dim x>, upper_bound = 0 : index}> : () -> index
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "builtin_num_workgroups_x"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
    }
}
