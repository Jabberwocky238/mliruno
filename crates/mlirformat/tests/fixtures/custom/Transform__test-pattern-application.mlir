module {
  func.func @canonicalization(%arg0: tensor<5xf32>) -> index {
    %c0 = arith.constant 0 : index
    %dim = tensor.dim %arg0, %c0 : tensor<5xf32>
    return %dim : index
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["tensor.dim"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %1 {
        transform.apply_patterns.canonicalization
      } : !transform.any_op
      transform.yield 
    }
  }
}

// -----
module {
  func.func @canonicalization_and_cse(%arg0: memref<5xf32>) {
    %c2 = arith.constant 2 : index
    %subview = memref.subview %arg0[1] [2] [1] : memref<5xf32> to memref<2xf32, strided<[1], offset: 1>>
    %subview_0 = memref.subview %arg0[1] [%c2] [1] : memref<5xf32> to memref<?xf32, strided<[1], offset: 1>>
    memref.copy %subview, %subview_0 : memref<2xf32, strided<[1], offset: 1>> to memref<?xf32, strided<[1], offset: 1>>
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.canonicalization
      } {apply_cse} : !transform.any_op
      transform.yield 
    }
  }
}

