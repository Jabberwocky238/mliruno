#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.dynamic_shared_memory`: Get the memref for dynamic shared memory
///
/// This operation provides a memref pointer to the start of dynamic shared
/// memory, often referred to as workgroup memory. It's important to note that
/// this dynamic shared memory needs to be allocated at kernel launch. One can
/// conveniently utilize the `dynamic_shared_memory_size` parameter of
/// `gpu.launch` for this purpose.
///
/// Examples:
/// ```mlir
/// %0 = gpu.dynamic.shared.memory : memref<?xi8, #gpu.address_space<workgroup>>
/// %1 = memref.view %0[%c8192][] : memref<?xi8, #gpu.address_space<workgroup>>
///                         to memref<32x64xf32, #gpu.address_space<workgroup>>
/// %2 = memref.view %0[%c16384][] : memref<?xi8, #gpu.address_space<workgroup>>
///                         to memref<32x64xf32, #gpu.address_space<workgroup>>
/// ```
#[mlir::op(
    "gpu.dynamic_shared_memory",
    format = "attr-dict `:` type($resultMemref)",
    results(result_memref),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::MemRef]),
    types("resultMemref" = Tp::And(&[
        Tp::MemRef,
        Tp::Elem(&Tp::Int(
            Some(8),
            Some(Sign::Signless)
        )),
        Tp::HasRank,
        Tp::Rank(
            Cmp::Eq,
            1
        )
    ]))
)]
pub struct DynamicSharedMemoryOp<'a> {
    #[dtype(name = "resultMemref")]
    pub result_memref: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dynamic_shared_memory_accept_0 {
            input: r#"gpu.module @kernel {
  gpu.func @dynamic_shmem(%arg0: f32)  {
    %0 = arith.constant 0 : index
    %1 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
    %2 = memref.view %1[%0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<4xf32, #gpu.address_space<workgroup>>
    memref.store %arg0, %2[%0] : memref<4xf32, #gpu.address_space<workgroup>>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @kernel {
    gpu.func @dynamic_shmem(%arg0: f32) {
      %c0 = arith.constant 0 : index
      %0 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
      %view = memref.view %0[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<4xf32, #gpu.address_space<workgroup>>
      memref.store %arg0, %view[%c0] : memref<4xf32, #gpu.address_space<workgroup>>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = (f32) -> ()}> ({
    ^bb0(%arg0: f32):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "gpu.dynamic_shared_memory"() : () -> memref<?xi8, #gpu.address_space<workgroup>>
      %2 = "memref.view"(%1, %0) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<4xf32, #gpu.address_space<workgroup>>
      "memref.store"(%arg0, %2, %0) : (f32, memref<4xf32, #gpu.address_space<workgroup>>, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "dynamic_shmem"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dynamic_shared_memory_accept_1 {
            input: r#"gpu.module @kernel {
  gpu.func @dynamic_shmem_with_vector(%arg1: memref<1xf32>) {
    %0 = arith.constant 0 : index
    %1 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
    %2 = memref.view %1[%0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<1xf32, #gpu.address_space<workgroup>>
    %3 = vector.load %2[%0] : memref<1xf32, #gpu.address_space<workgroup>>, vector<1xf32>
    vector.store %3, %arg1[%0] : memref<1xf32>, vector<1xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @kernel {
    gpu.func @dynamic_shmem_with_vector(%arg0: memref<1xf32>) {
      %c0 = arith.constant 0 : index
      %0 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
      %view = memref.view %0[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<1xf32, #gpu.address_space<workgroup>>
      %1 = vector.load %view[%c0] : memref<1xf32, #gpu.address_space<workgroup>>, vector<1xf32>
      vector.store %1, %arg0[%c0] : memref<1xf32>, vector<1xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = (memref<1xf32>) -> ()}> ({
    ^bb0(%arg0: memref<1xf32>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "gpu.dynamic_shared_memory"() : () -> memref<?xi8, #gpu.address_space<workgroup>>
      %2 = "memref.view"(%1, %0) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<1xf32, #gpu.address_space<workgroup>>
      %3 = "vector.load"(%2, %0) : (memref<1xf32, #gpu.address_space<workgroup>>, index) -> vector<1xf32>
      "vector.store"(%3, %arg0, %0) : (vector<1xf32>, memref<1xf32>, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "dynamic_shmem_with_vector"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dynamic_shared_memory_accept_2 {
            input: r#"gpu.module @main_kernel {

  gpu.func @main_kernel(%arg0: !nvgpu.tensormap.descriptor<
        tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, 
        oob = zero, interleave = none>) kernel attributes 
        { gpu.known_block_size = array<i32: 128, 1, 1>, 
          gpu.known_grid_size = array<i32: 1, 1, 1>
        } 
  {
    %c0 = arith.constant 0 : index
    %0 = gpu.thread_id x
    %1 = arith.cmpi eq, %0, %c0 : index
    %2 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
    %view = memref.view %2[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x32xf32, #gpu.address_space<workgroup>>
    nvgpu.tma.async.store %view to %arg0[%c0, %c0], predicate = %1 : memref<128x32xf32, #gpu.address_space<workgroup>> -> <tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>
    nvvm.cp.async.bulk.commit.group
    nvvm.cp.async.bulk.wait_group 0
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @main_kernel {
    gpu.func @main_kernel(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>) kernel attributes {gpu.known_block_size = array<i32: 128, 1, 1>, gpu.known_grid_size = array<i32: 1, 1, 1>} {
      %c0 = arith.constant 0 : index
      %thread_id_x = gpu.thread_id x
      %0 = arith.cmpi eq, %thread_id_x, %c0 : index
      %1 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
      %view = memref.view %1[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x32xf32, #gpu.address_space<workgroup>>
      nvgpu.tma.async.store %view to %arg0[%c0, %c0], predicate = %0 : memref<128x32xf32, #gpu.address_space<workgroup>> -> <tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>
      nvvm.cp.async.bulk.commit.group
      nvvm.cp.async.bulk.wait_group 0
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "main_kernel"}> ({
    "gpu.func"() <{function_type = (!nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>) -> (), kernel}> ({
    ^bb0(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %2 = "arith.cmpi"(%1, %0) <{predicate = 0 : i64}> : (index, index) -> i1
      %3 = "gpu.dynamic_shared_memory"() : () -> memref<?xi8, #gpu.address_space<workgroup>>
      %4 = "memref.view"(%3, %0) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<128x32xf32, #gpu.address_space<workgroup>>
      "nvgpu.tma.async.store"(%4, %arg0, %0, %0, %2) <{operandSegmentSizes = array<i32: 1, 1, 2, 1>}> : (memref<128x32xf32, #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, index, index, i1) -> ()
      "nvvm.cp.async.bulk.commit.group"() : () -> ()
      "nvvm.cp.async.bulk.wait_group"() <{group = 0 : i32}> : () -> ()
      "gpu.return"() : () -> ()
    }) {gpu.known_block_size = array<i32: 128, 1, 1>, gpu.known_grid_size = array<i32: 1, 1, 1>, sym_name = "main_kernel"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
