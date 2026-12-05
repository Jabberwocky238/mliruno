// -----
// -----
// -----
// -----
module {
  func.func private @private_callee(%arg0: memref<f32>) -> memref<f32> {
    %alloc = memref.alloc() : memref<f32>
    return %alloc : memref<f32>
  }
  func.func @caller() -> f32 {
    %true = arith.constant true
    %alloc = memref.alloc() : memref<f32>
    %0 = call @private_callee(%alloc) : (memref<f32>) -> memref<f32>
    %1 = memref.load %0[] : memref<f32>
    %base_buffer, %offset = memref.extract_strided_metadata %0 : memref<f32> -> memref<f32>, index
    bufferization.dealloc (%alloc, %base_buffer : memref<f32>, memref<f32>) if (%true, %true)
    return %1 : f32
  }
}

