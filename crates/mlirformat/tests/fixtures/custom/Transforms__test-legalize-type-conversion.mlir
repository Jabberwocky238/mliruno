module {
  llvm.func @unsupported_func_op_interface() {
    llvm.return
  }
}

// -----
module {
  gpu.module @cuda_events {
    gpu.func @func_with_workgroup_args(%arg0: memref<?xi32>, %arg1: i32) workgroup(%arg2 : memref<512xi32>) kernel {
      %c0 = arith.constant 0 : index
      %0 = memref.load %arg0[%c0] : memref<?xi32>
      memref.store %0, %arg0[%c0] : memref<?xi32>
      gpu.return
    }
  }
}

