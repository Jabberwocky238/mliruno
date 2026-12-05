// UNSUPPORTED: mlir-opt reads it with its test dialect only
// -----
// UNSUPPORTED: mlir-opt reads it with its test dialect only
// -----
// UNSUPPORTED: mlir-opt reads it with its test dialect only
// -----
module {
  func.func @alloca_ownership_indicator_is_false() {
    %false = arith.constant false
    %alloca = memref.alloca() : memref<2xf32>
    cf.br ^bb1(%alloca, %false : memref<2xf32>, i1)
  ^bb1(%0: memref<2xf32>, %1: i1):  // pred: ^bb0
    %base_buffer, %offset, %sizes, %strides = memref.extract_strided_metadata %0 : memref<2xf32> -> memref<f32>, index, index, index
    bufferization.dealloc (%base_buffer : memref<f32>) if (%1)
    return
  }
}

// -----
module {
  func.func @dealloc_existing_clones(%arg0: memref<?x?xf64>, %arg1: memref<?x?xf64>) -> memref<?x?xf64> {
    %true = arith.constant true
    %0 = bufferization.clone %arg0 : memref<?x?xf64> to memref<?x?xf64>
    %1 = bufferization.clone %arg1 : memref<?x?xf64> to memref<?x?xf64>
    bufferization.dealloc (%1 : memref<?x?xf64>) if (%true)
    return %0 : memref<?x?xf64>
  }
}

// -----
module {
  memref.global "private" constant @__constant_4xf32 : memref<4xf32> = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]>
  func.func @op_without_aliasing_and_allocation() -> memref<4xf32> {
    %false = arith.constant false
    %0 = memref.get_global @__constant_4xf32 : memref<4xf32>
    %1 = scf.if %false -> (memref<4xf32>) {
      scf.yield %0 : memref<4xf32>
    } else {
      %2 = bufferization.clone %0 : memref<4xf32> to memref<4xf32>
      scf.yield %2 : memref<4xf32>
    }
    return %1 : memref<4xf32>
  }
}

// -----
module {
  func.func @manual_deallocation(%arg0: i1, %arg1: f32, %arg2: index) -> f32 {
    %true = arith.constant true
    %alloc = memref.alloc() {bufferization.manual_deallocation} : memref<5xf32>
    linalg.fill ins(%arg1 : f32) outs(%alloc : memref<5xf32>)
    %alloc_0 = memref.alloc() : memref<5xf32>
    linalg.fill ins(%arg1 : f32) outs(%alloc_0 : memref<5xf32>)
    %0 = arith.select %arg0, %alloc, %alloc_0 : memref<5xf32>
    %1 = memref.load %0[%arg2] : memref<5xf32>
    cf.assert %true, "expected that the block does not have ownership"
    memref.dealloc %alloc {bufferization.manual_deallocation} : memref<5xf32>
    bufferization.dealloc (%alloc_0 : memref<5xf32>) if (%true)
    return %1 : f32
  }
}

// -----
// UNSUPPORTED: mlir-opt reads it with its test dialect only
