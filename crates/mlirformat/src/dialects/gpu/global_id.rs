#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::AsmNamed;
use super::*;

///
/// Returns the unique global workitem/thread id, i.e., the unique index of the
/// current workitem/thread within all workgroups / grid along the x, y, or z
/// `dimension`.
///
/// Example:
///
/// ```mlir
/// %gidX = gpu.global_id x
/// %gidX = gpu.global_id x upper_bound 65536
/// ```
///
/// The `upper_bound` attribute defines an upper bound analogously to the ones on
/// `thread_id` and `block_id`. If one is not set, the bound may be inferred from
/// a combination of `known_block_size` and `known_grid_size`-type annotations.
#[mlir::op(
    "gpu.global_id",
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
pub struct GlobalIdOp<'a> {
    #[attr(dialect = "gpu<dim")]
    pub dimension: Attribute<'a>,
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

fn names<'a, O: crate::Registry<'a>>(op: &GlobalIdOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    index_names(ssa.name(id), crate::Op::prop(op, "dimension").as_ref())
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_id_accept_0 {
            input: r#"gpu.module @kernel {
  gpu.func @gpu_global_id() -> (index) {
    %global_id_x = gpu.global_id x
    gpu.return %global_id_x : index
  }
}
"#,
            custom: r#"module {
  gpu.module @kernel {
    gpu.func @gpu_global_id() -> index {
      %global_id_x = gpu.global_id x
      gpu.return %global_id_x : index
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = () -> index}> ({
      %0 = "gpu.global_id"() <{dimension = #gpu<dim x>}> : () -> index
      "gpu.return"(%0) : (index) -> ()
    }) {sym_name = "gpu_global_id"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_id_accept_1 {
            input: r#"module {
  func.func @globalId(%sz : index, %mem: memref<index, 1>) {
    gpu.launch blocks(%bx, %by, %bz) in (%grid_x = %sz, %grid_y = %sz, %grid_z = %sz)
               threads(%tx, %ty, %tz) in (%block_x = %sz, %block_y = %sz, %block_z = %sz) {
      %idx = gpu.global_id x
      memref.store %idx, %mem[] : memref<index, 1>
  
      %idy = gpu.global_id y
      memref.store %idy, %mem[] : memref<index, 1>
  
      %idz = gpu.global_id z
      memref.store %idz, %mem[] : memref<index, 1>
      gpu.terminator
    }
    return
  }
}
"#,
            custom: r#"module {
  func.func @globalId(%arg0: index, %arg1: memref<index, 1>) {
    gpu.launch blocks(%arg2, %arg3, %arg4) in (%arg8 = %arg0, %arg9 = %arg0, %arg10 = %arg0) threads(%arg5, %arg6, %arg7) in (%arg11 = %arg0, %arg12 = %arg0, %arg13 = %arg0) {
      %global_id_x = gpu.global_id x
      memref.store %global_id_x, %arg1[] : memref<index, 1>
      %global_id_y = gpu.global_id y
      memref.store %global_id_y, %arg1[] : memref<index, 1>
      %global_id_z = gpu.global_id z
      memref.store %global_id_z, %arg1[] : memref<index, 1>
      gpu.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<index, 1>) -> (), sym_name = "globalId"}> ({
  ^bb0(%arg0: index, %arg1: memref<index, 1>):
    "gpu.launch"(%arg0, %arg0, %arg0, %arg0, %arg0, %arg0) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index):
      %0 = "gpu.global_id"() <{dimension = #gpu<dim x>}> : () -> index
      "memref.store"(%0, %arg1) : (index, memref<index, 1>) -> ()
      %1 = "gpu.global_id"() <{dimension = #gpu<dim y>}> : () -> index
      "memref.store"(%1, %arg1) : (index, memref<index, 1>) -> ()
      %2 = "gpu.global_id"() <{dimension = #gpu<dim z>}> : () -> index
      "memref.store"(%2, %arg1) : (index, memref<index, 1>) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_id_accept_2 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>
} {
  func.func @builtin() {
    %c0 = arith.constant 1 : index
    gpu.launch_func @kernels::@builtin_global_id_x
        blocks in (%c0, %c0, %c0) threads in (%c0, %c0, %c0)
    return
  }

  gpu.module @kernels {
    gpu.func @builtin_global_id_x() kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.global_id x
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} {
  func.func @builtin() {
    %c1 = arith.constant 1 : index
    gpu.launch_func  @kernels::@builtin_global_id_x blocks in (%c1, %c1, %c1) threads in (%c1, %c1, %c1)  
    return
  }
  gpu.module @kernels {
    gpu.func @builtin_global_id_x() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %global_id_x = gpu.global_id x
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "builtin"}> ({
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch_func"(%1, %1, %1, %1, %1, %1) <{kernel = @kernels::@builtin_global_id_x, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0>}> : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.global_id"() <{dimension = #gpu<dim x>}> : () -> index
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "builtin_global_id_x"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept global_id_cover_0 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = () -> index}> ({
      %0 = "gpu.global_id"() <{dimension = #gpu<dim x>, upper_bound = 0 : index}> : () -> index
      "gpu.return"(%0) : (index) -> ()
    }) {sym_name = "gpu_global_id"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @kernel {
    gpu.func @gpu_global_id() -> index {
      %global_id_x = gpu.global_id x upper_bound 0
      gpu.return %global_id_x : index
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = () -> index}> ({
      %0 = "gpu.global_id"() <{dimension = #gpu<dim x>, upper_bound = 0 : index}> : () -> index
      "gpu.return"(%0) : (index) -> ()
    }) {sym_name = "gpu_global_id"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
