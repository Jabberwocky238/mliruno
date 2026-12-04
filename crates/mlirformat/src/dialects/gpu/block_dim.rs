#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::AsmNamed;
use super::*;

///
/// Returns the number of threads in the thread block (aka the block size) along
/// the x, y, or z `dimension`.
///
/// Example:
///
/// ```mlir
/// %bDimX = gpu.block_dim x
/// ```
///
/// If `known_block_size` is set on an this operation's enclosing `gpu.func`,
/// or `gpu.known_block_size` is set on an enclosing `FunctionOpInterface`
/// implementor, or if the enclosing `gpu.launch` specifies a constant size for
/// `dimension`'s blocks, these contextual facts may be used to infer that this
/// operation has a constant value, though such a transformation will not be
/// performed by canonicalization or the default constant folder. Executions which
/// cause that constant-value assumption to be false incur undefined behavior.
///
/// If `upper_bound` is set, executions where the bblock size along `dimension`
/// exceeds `upper_bound` cause undefined behavior.
///
/// There is an implicit upper bound of `kMaxDim` (currently uint32_t::max).
#[mlir::op(
    "gpu.block_dim",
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
pub struct BlockDimOp<'a> {
    #[attr(dialect = "gpu<dim")]
    pub dimension: Attribute<'a>,
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

fn names<'a, O: crate::Registry<'a>>(op: &BlockDimOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    index_names(ssa.name(id), crate::Op::prop(op, "dimension").as_ref())
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept block_dim_accept_0 {
            input: r#"gpu.module @test_module {
  func.func @gpu_dim_int_max_upper_bound()
      -> (index) {

    %bDimX = gpu.block_dim x upper_bound 2147483647
    func.return %bDimX : index
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_dim_int_max_upper_bound() -> index {
      %block_dim_x = gpu.block_dim x upper_bound 2147483647
      return %block_dim_x : index
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = () -> index, sym_name = "gpu_dim_int_max_upper_bound"}> ({
      %0 = "gpu.block_dim"() <{dimension = #gpu<dim x>, upper_bound = 2147483647 : index}> : () -> index
      "func.return"(%0) : (index) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept block_dim_accept_1 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>
} {
  func.func @builtin() {
    %c0 = arith.constant 1 : index
    gpu.launch_func @kernels::@builtin_workgroup_size_x
        blocks in (%c0, %c0, %c0) threads in (%c0, %c0, %c0)
    return
  }

  gpu.module @kernels {
    gpu.func @builtin_workgroup_size_x() kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<>} {
      %0 = gpu.block_dim x
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} {
  func.func @builtin() {
    %c1 = arith.constant 1 : index
    gpu.launch_func  @kernels::@builtin_workgroup_size_x blocks in (%c1, %c1, %c1) threads in (%c1, %c1, %c1)  
    return
  }
  gpu.module @kernels {
    gpu.func @builtin_workgroup_size_x() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<>} {
      %block_dim_x = gpu.block_dim x
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "builtin"}> ({
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch_func"(%1, %1, %1, %1, %1, %1) <{kernel = @kernels::@builtin_workgroup_size_x, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0>}> : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.block_dim"() <{dimension = #gpu<dim x>}> : () -> index
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<>, sym_name = "builtin_workgroup_size_x"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept block_dim_accept_2 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>
} {
  func.func @builtin() {
    %c0 = arith.constant 1 : index
    gpu.launch_func @kernels::@builtin_workgroup_size_y
        blocks in (%c0, %c0, %c0) threads in (%c0, %c0, %c0)
    return
  }

  gpu.module @kernels {
    gpu.func @builtin_workgroup_size_y() kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<>} {
      %0 = gpu.block_dim y
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} {
  func.func @builtin() {
    %c1 = arith.constant 1 : index
    gpu.launch_func  @kernels::@builtin_workgroup_size_y blocks in (%c1, %c1, %c1) threads in (%c1, %c1, %c1)  
    return
  }
  gpu.module @kernels {
    gpu.func @builtin_workgroup_size_y() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<>} {
      %block_dim_y = gpu.block_dim y
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "builtin"}> ({
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch_func"(%1, %1, %1, %1, %1, %1) <{kernel = @kernels::@builtin_workgroup_size_y, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0>}> : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.block_dim"() <{dimension = #gpu<dim y>}> : () -> index
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<>, sym_name = "builtin_workgroup_size_y"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
    }
}
