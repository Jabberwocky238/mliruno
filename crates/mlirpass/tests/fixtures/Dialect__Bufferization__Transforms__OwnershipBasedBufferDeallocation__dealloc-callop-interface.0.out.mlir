// UNSUPPORTED: mlir-opt reads it with its test dialect only
// -----
// UNSUPPORTED: mlir-opt reads it with its test dialect only
// -----
// UNSUPPORTED: mlir-opt reads it with its test dialect only
// -----
module {
  func.func private @f(memref<f32>) -> memref<f32>
  func.func @g(%arg0: memref<f32>) -> memref<f32> {
    %0 = call @f(%arg0) : (memref<f32>) -> memref<f32>
    return %0 : memref<f32>
  }
}

// -----
module {
  func.func @func_call_indirect(%arg0: memref<?xf32>, %arg1: (memref<?xf32>) -> memref<?xf32>) {
    %true = arith.constant true
    %0 = call_indirect %arg1(%arg0) : (memref<?xf32>) -> memref<?xf32>
    %base_buffer, %offset, %sizes, %strides = memref.extract_strided_metadata %0 : memref<?xf32> -> memref<f32>, index, index, index
    bufferization.dealloc (%base_buffer : memref<f32>) if (%true)
    return
  }
}

