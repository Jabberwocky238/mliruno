#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::AsmNamed;
use super::*;

///
/// Returns the thread id, i.e. the index of the current thread within the block
/// along the x, y, or z `dimension`.
///
/// Example:
///
/// ```mlir
/// %tIdX = gpu.thread_id x
/// ```
///
/// If `upper_bound` is set, or if one can be inferred from `known_block_size`-type
/// annotations in context, executions where the thread index would be greater
/// than or equal to that bound cause undefined behavior.
///
/// There is an implicit upper bound of `kMaxDim` (currently uint32_t::max).
#[mlir::op(
    "gpu.thread_id",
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
pub struct ThreadIdOp<'a> {
    #[attr(dialect = "gpu<dim")]
    pub dimension: Attribute<'a>,
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

fn names<'a, O: crate::Registry<'a>>(op: &ThreadIdOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    index_names(ssa.name(id), crate::Op::prop(op, "dimension").as_ref())
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept thread_id_accept_0 {
            input: r#"gpu.module @fence_check {
    gpu.func @fence(%dst: memref<8x16xf32, 1>) kernel {
        %tid_x = gpu.thread_id x
        %tid_x_i32 = arith.index_cast %tid_x : index to i32
        %tid_x_f32 = arith.sitofp %tid_x_i32 : i32 to f32

        xegpu.fence memory_kind = global, fence_scope = workgroup
        %c0 = arith.constant 0 : index
        memref.store %tid_x_f32, %dst[%c0, %c0] : memref<8x16xf32, 1>
        gpu.return
    }
}
"#,
            custom: r#"module {
  gpu.module @fence_check {
    gpu.func @fence(%arg0: memref<8x16xf32, 1>) kernel {
      %thread_id_x = gpu.thread_id x
      %0 = arith.index_cast %thread_id_x : index to i32
      %1 = arith.sitofp %0 : i32 to f32
      xegpu.fence memory_kind = global, fence_scope = workgroup
      %c0 = arith.constant 0 : index
      memref.store %1, %arg0[%c0, %c0] : memref<8x16xf32, 1>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "fence_check"}> ({
    "gpu.func"() <{function_type = (memref<8x16xf32, 1>) -> (), kernel}> ({
    ^bb0(%arg0: memref<8x16xf32, 1>):
      %0 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "arith.index_cast"(%0) : (index) -> i32
      %2 = "arith.sitofp"(%1) : (i32) -> f32
      "xegpu.fence"() <{fence_scope = #xegpu<fence_scope workgroup>, memory_kind = #xegpu<memory_space global>}> : () -> ()
      %3 = "arith.constant"() <{value = 0 : index}> : () -> index
      "memref.store"(%2, %arg0, %3, %3) : (f32, memref<8x16xf32, 1>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "fence"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept thread_id_accept_1 {
            input: r#"gpu.module @kernels {
    func.func @hello(%arg0 : f32) {
        %tid_x = gpu.thread_id x
        %csti8 = arith.constant 2 : i8
        gpu.printf "Hello from %lld, %d, %f\n", %tid_x, %csti8, %arg0  : index, i8, f32
        return
    }
    gpu.func @hello_indirect() kernel { 
        %cstf32 = arith.constant 3.0 : f32
        %func_ref = func.constant @hello : (f32) -> ()
        func.call_indirect %func_ref(%cstf32) : (f32) -> ()
        gpu.return
    }
}
"#,
            custom: r#"module {
  gpu.module @kernels {
    func.func @hello(%arg0: f32) {
      %thread_id_x = gpu.thread_id x
      %c2_i8 = arith.constant 2 : i8
      gpu.printf "Hello from %lld, %d, %f\0A", %thread_id_x, %c2_i8, %arg0 : index, i8, f32
      return
    }
    gpu.func @hello_indirect() kernel {
      %cst = arith.constant 3.000000e+00 : f32
      %f = func.constant @hello : (f32) -> ()
      func.call_indirect %f(%cst) : (f32) -> ()
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "func.func"() <{function_type = (f32) -> (), sym_name = "hello"}> ({
    ^bb0(%arg0: f32):
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %3 = "arith.constant"() <{value = 2 : i8}> : () -> i8
      "gpu.printf"(%2, %3, %arg0) <{format = "Hello from %lld, %d, %f\0A"}> : (index, i8, f32) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "arith.constant"() <{value = 3.000000e+00 : f32}> : () -> f32
      %1 = "func.constant"() <{value = @hello}> : () -> ((f32) -> ())
      "func.call_indirect"(%1, %0) : ((f32) -> (), f32) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "hello_indirect"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept thread_id_accept_2 {
            input: r#"module attributes {gpu.container_module} {
    gpu.module @kernels {
        gpu.func @hello() kernel {
            %0 = gpu.thread_id x
            gpu.printf "Hello from %d\n", %0 : index
            gpu.return
        }
    }

    func.func @main() {
        %c2 = arith.constant 2 : index
        %c1 = arith.constant 1 : index
        gpu.launch_func @kernels::@hello
            blocks in (%c1, %c1, %c1)
            threads in (%c2, %c1, %c1)
        return
    }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  gpu.module @kernels {
    gpu.func @hello() kernel {
      %thread_id_x = gpu.thread_id x
      gpu.printf "Hello from %d\0A", %thread_id_x : index
      gpu.return
    }
  }
  func.func @main() {
    %c2 = arith.constant 2 : index
    %c1 = arith.constant 1 : index
    gpu.launch_func  @kernels::@hello blocks in (%c1, %c1, %c1) threads in (%c2, %c1, %c1)  
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      "gpu.printf"(%2) <{format = "Hello from %d\0A"}> : (index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "hello"} : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch_func"(%1, %1, %1, %0, %1, %1) <{kernel = @kernels::@hello, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0>}> : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept thread_id_cover_0 {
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
