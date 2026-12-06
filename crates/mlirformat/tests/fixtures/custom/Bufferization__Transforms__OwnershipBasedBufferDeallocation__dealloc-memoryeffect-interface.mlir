module {
  func.func @alloca_ownership_indicator_is_false() {
    %alloca = memref.alloca() : memref<2xf32>
    cf.br ^bb1(%alloca : memref<2xf32>)
  ^bb1(%0: memref<2xf32>):  // pred: ^bb0
    return
  }
}

// -----
module {
  func.func @dealloc_existing_clones(%arg0: memref<?x?xf64>, %arg1: memref<?x?xf64>) -> memref<?x?xf64> {
    %0 = bufferization.clone %arg0 : memref<?x?xf64> to memref<?x?xf64>
    %1 = bufferization.clone %arg1 : memref<?x?xf64> to memref<?x?xf64>
    return %0 : memref<?x?xf64>
  }
}

// -----
module {
  memref.global "private" constant @__constant_4xf32 : memref<4xf32> = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]>
  func.func @op_without_aliasing_and_allocation() -> memref<4xf32> {
    %0 = memref.get_global @__constant_4xf32 : memref<4xf32>
    return %0 : memref<4xf32>
  }
}

// -----
module {
  func.func @manual_deallocation(%arg0: i1, %arg1: f32, %arg2: index) -> f32 {
    %alloc = memref.alloc() {bufferization.manual_deallocation} : memref<5xf32>
    linalg.fill ins(%arg1 : f32) outs(%alloc : memref<5xf32>)
    %alloc_0 = memref.alloc() : memref<5xf32>
    linalg.fill ins(%arg1 : f32) outs(%alloc_0 : memref<5xf32>)
    %0 = arith.select %arg0, %alloc, %alloc_0 : memref<5xf32>
    %1 = memref.load %0[%arg2] : memref<5xf32>
    memref.dealloc %alloc {bufferization.manual_deallocation} : memref<5xf32>
    return %1 : f32
  }
}

