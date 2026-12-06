module {
  func.func @decompose_store(%arg0: f32, %arg1: memref<?x?x?xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %dim = memref.dim %arg1, %c0 : memref<?x?x?xf32>
    %dim_0 = memref.dim %arg1, %c1 : memref<?x?x?xf32>
    %dim_1 = memref.dim %arg1, %c2 : memref<?x?x?xf32>
    gpu.launch blocks(%arg2, %arg3, %arg4) in (%arg8 = %c1, %arg9 = %c1, %arg10 = %c1) threads(%arg5, %arg6, %arg7) in (%arg11 = %dim, %arg12 = %dim_0, %arg13 = %dim_1) {
      memref.store %arg0, %arg1[%arg5, %arg6, %arg7] : memref<?x?x?xf32>
      gpu.terminator
    }
    return
  }
}

// -----
module {
  func.func @decompose_store_strided(%arg0: f32, %arg1: memref<?x?x?xf32, strided<[?, ?, ?], offset: ?>>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %dim = memref.dim %arg1, %c0 : memref<?x?x?xf32, strided<[?, ?, ?], offset: ?>>
    %dim_0 = memref.dim %arg1, %c1 : memref<?x?x?xf32, strided<[?, ?, ?], offset: ?>>
    %dim_1 = memref.dim %arg1, %c2 : memref<?x?x?xf32, strided<[?, ?, ?], offset: ?>>
    gpu.launch blocks(%arg2, %arg3, %arg4) in (%arg8 = %c1, %arg9 = %c1, %arg10 = %c1) threads(%arg5, %arg6, %arg7) in (%arg11 = %dim, %arg12 = %dim_0, %arg13 = %dim_1) {
      memref.store %arg0, %arg1[%arg5, %arg6, %arg7] : memref<?x?x?xf32, strided<[?, ?, ?], offset: ?>>
      gpu.terminator
    }
    return
  }
}

