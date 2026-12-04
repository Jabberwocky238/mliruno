#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Op waits for completion of the most recent bulk async-groups.
///
/// The `$group` operand tells waiting has to be done until for $group or fewer
/// of the most recent bulk async-groups. If `$group` is 0, the op wait until
/// all the most recent bulk async-groups have completed.
///
/// The `$read` indicates that the waiting has to be done until all the bulk
/// async operations in the specified bulk async-group have completed reading
/// from their source locations.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-async-bulk-wait-group)
#[mlir::op(
    "nvvm.cp.async.bulk.wait_group",
    format = "$group attr-dict",
    traits(NVVMRequiresSM = [900]),
    ods("read" = C::Unit)
)]
pub struct CpAsyncBulkWaitGroupOp<'a> {
    #[attr(int = "i32")]
    pub group: Attribute<'a>,
    pub read: bool,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cp_async_bulk_wait_group_accept_0 {
            input: r#"func.func @cp_async_bulk_wait_group() {
  nvvm.cp.async.bulk.wait_group 1
  nvvm.cp.async.bulk.wait_group 0
  nvvm.cp.async.bulk.wait_group 5 {read}
  nvvm.cp.async.bulk.wait_group 0 {read}
  func.return
}
"#,
            custom: r#"module {
  func.func @cp_async_bulk_wait_group() {
    nvvm.cp.async.bulk.wait_group 1
    nvvm.cp.async.bulk.wait_group 0
    nvvm.cp.async.bulk.wait_group 5 {read}
    nvvm.cp.async.bulk.wait_group 0 {read}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "cp_async_bulk_wait_group"}> ({
    "nvvm.cp.async.bulk.wait_group"() <{group = 1 : i32}> : () -> ()
    "nvvm.cp.async.bulk.wait_group"() <{group = 0 : i32}> : () -> ()
    "nvvm.cp.async.bulk.wait_group"() <{group = 5 : i32, read}> : () -> ()
    "nvvm.cp.async.bulk.wait_group"() <{group = 0 : i32, read}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cp_async_bulk_wait_group_accept_1 {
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
