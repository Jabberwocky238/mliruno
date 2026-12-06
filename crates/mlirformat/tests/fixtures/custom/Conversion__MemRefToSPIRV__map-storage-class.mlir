module {
  func.func @function_io(%arg0: memref<f64, 1>, %arg1: memref<4xi32, 3>) -> (memref<f64, 1>, memref<4xi32, 3>) {
    return %arg0, %arg1 : memref<f64, 1>, memref<4xi32, 3>
  }
}

// -----
module {
  gpu.module @kernel {
    gpu.func @function_io(%arg0: memref<8xi32>) kernel {
      gpu.return
    }
  }
}

