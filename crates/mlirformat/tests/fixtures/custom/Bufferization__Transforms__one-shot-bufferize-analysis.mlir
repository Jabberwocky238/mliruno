module {
  func.func @read_of_undef_is_not_a_conflict(%arg0: f32, %arg1: index) -> f32 {
    %0 = tensor.empty() : tensor<10xf32>
    %inserted = tensor.insert %arg0 into %0[%arg1] : tensor<10xf32>
    %extracted = tensor.extract %0[%arg1] : tensor<10xf32>
    return %extracted : f32
  }
}

// -----
module {
  func.func @read_of_alloc_tensor_is_not_a_conflict(%arg0: f32, %arg1: index) -> f32 {
    %0 = bufferization.alloc_tensor() : tensor<10xf32>
    %inserted = tensor.insert %arg0 into %0[%arg1] : tensor<10xf32>
    %extracted = tensor.extract %0[%arg1] : tensor<10xf32>
    return %extracted : f32
  }
}

// -----
module {
  func.func @to_buffer_not_read_only(%arg0: index, %arg1: f32) -> f32 {
    %generated = tensor.generate  {
    ^bb0(%arg2: index):
      tensor.yield %arg1 : f32
    } : tensor<5xf32>
    %0 = bufferization.to_buffer %generated : tensor<5xf32> to memref<5xf32>
    %extracted = tensor.extract %generated[%arg0] : tensor<5xf32>
    return %extracted : f32
  }
}

// -----
module {
  func.func @to_buffer_read_only(%arg0: index, %arg1: f32) -> f32 {
    %generated = tensor.generate  {
    ^bb0(%arg2: index):
      tensor.yield %arg1 : f32
    } : tensor<5xf32>
    %0 = bufferization.to_buffer %generated read_only : tensor<5xf32> to memref<5xf32>
    %extracted = tensor.extract %generated[%arg0] : tensor<5xf32>
    return %extracted : f32
  }
}

// -----
module {
  func.func @materialize_in_destination_aliasing(%arg0: tensor<?xf32>, %arg1: index, %arg2: index, %arg3: index) -> tensor<5xf32> {
    %0 = tensor.empty(%arg3) : tensor<?xf32>
    %extracted_slice = tensor.extract_slice %arg0[%arg1] [5] [1] : tensor<?xf32> to tensor<5xf32>
    %extracted_slice_0 = tensor.extract_slice %arg0[%arg2] [5] [1] : tensor<?xf32> to tensor<5xf32>
    %1 = bufferization.materialize_in_destination %extracted_slice in %extracted_slice_0 : (tensor<5xf32>, tensor<5xf32>) -> tensor<5xf32>
    return %1 : tensor<5xf32>
  }
}

// -----
module {
  func.func @materialize_in_destination(%arg0: tensor<?xf32>, %arg1: index) -> tensor<?xf32> {
    %0 = tensor.empty(%arg1) : tensor<?xf32>
    %1 = bufferization.materialize_in_destination %0 in %0 : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    return %1 : tensor<?xf32>
  }
}

// -----
module {
  func.func @shorter_inplace_attr(%arg0: tensor<4xi32>) -> (tensor<4xi32>, tensor<4xi32>) {
    return {__inplace_operands_attr__ = ["false"]} %arg0, %arg0 : tensor<4xi32>, tensor<4xi32>
  }
}

