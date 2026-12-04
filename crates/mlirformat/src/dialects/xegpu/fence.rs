#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.fence`: It synchronizes memory accesses.
///
/// It synchronizes the memory access between
/// write and following read or write.
/// 1. `Memory_kind` describes the memory kind. "global" means the global memory,
///     "slm" means the share local memory.
/// 2. `Fence_scope` describes the scope of fence. "Workgroup" means that the scope would be
///     within each workgroup. "GPU" means the scope would be across workgroups within the GPU.
#[mlir::op(
    "xegpu.fence",
    format = "`memory_kind` `=` $memory_kind `,` `fence_scope` `=` $fence_scope attr-dict",
    ods(
        "memory_kind" = C::DialectCases(
            "xegpu.memory_space",
            Pick::OneOf(&[
                "global",
                "slm"
            ])
        ),
        "fence_scope" = C::DialectCases(
            "xegpu.fence_scope",
            Pick::OneOf(&[
                "workgroup",
                "gpu"
            ])
        )
    )
)]
pub struct FenceOp<'a> {
    #[attr(dialect = "xegpu<memory_space")]
    pub memory_kind: Attribute<'a>,
    #[attr(dialect = "xegpu<fence_scope")]
    pub fence_scope: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fence_accept_0 {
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
    }
}
