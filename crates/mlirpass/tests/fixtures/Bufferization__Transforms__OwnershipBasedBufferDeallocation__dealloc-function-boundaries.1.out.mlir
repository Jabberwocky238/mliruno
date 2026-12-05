// -----
// -----
// -----
// -----
module {
  func.func private @private_callee(%arg0: memref<f32>) -> (memref<f32>, i1) {
    %true = arith.constant true
    %alloc = memref.alloc() : memref<f32>
    return %alloc, %true : memref<f32>, i1
  }
  func.func @caller() -> f32 {
    %true = arith.constant true
    %alloc = memref.alloc() : memref<f32>
    %0:2 = call @private_callee(%alloc) : (memref<f32>) -> (memref<f32>, i1)
    %1 = memref.load %0#0[] : memref<f32>
    %base_buffer, %offset = memref.extract_strided_metadata %0#0 : memref<f32> -> memref<f32>, index
    bufferization.dealloc (%alloc, %base_buffer : memref<f32>, memref<f32>) if (%true, %0#1)
    return %1 : f32
  }
}

