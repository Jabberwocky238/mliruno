module {
  func.func @inner_loop_has_iter_args(%arg0: memref<?xi64>) {
    %c17 = arith.constant 17 : index
    affine.for %arg1 = 0 to 79 {
      %0 = affine.for %arg2 = 0 to 64 iter_args(%arg3 = %arg0) -> (memref<?xi64>) {
        %1 = arith.remui %arg2, %c17 : index
        %2 = arith.index_cast %arg2 : index to i64
        memref.store %2, %arg3[%1] : memref<?xi64>
        affine.yield %arg3 : memref<?xi64>
      }
    }
    return
  }
}

